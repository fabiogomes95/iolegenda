//! Programas externos: o subliminal baixa; o ffsubsync só entra quando o vídeo não
//! traz nenhuma legenda para servir de referência.

use super::error::{Error, Result};
use super::srt;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::watch;

pub const LANGUAGE: &str = "pt-BR";
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(90);
/// Pelo áudio, o arquivo inteiro precisa ser lido do disco.
const AUDIO_LIMIT: Duration = Duration::from_secs(20 * 60);

const HELPER: &str = include_str!("alternativas.py");

/// Quanto o nome da legenda combina com o do vídeo. Não diz nada sobre o tempo das falas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReleaseFit { Release, Source, Other }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alternative { pub provider: String, pub id: String, pub release: String, pub fit: ReleaseFit }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alternatives {
    pub items: Vec<Alternative>,
    /// Fontes que não responderam.
    pub silent: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Tools { pub subliminal: Option<PathBuf>, pub ffsubsync: Option<PathBuf> }

impl Tools {
    /// Aberto pelo menu do sistema, o app pode não herdar o PATH do terminal.
    pub fn locate() -> Self {
        let mut folders: Vec<PathBuf> = std::env::var_os("PATH").map(|path| std::env::split_paths(&path).collect()).unwrap_or_default();
        if let Some(home) = std::env::var_os("HOME") { folders.push(Path::new(&home).join(".local/bin")); }
        let find = |name: &str| folders.iter().map(|folder| folder.join(name)).find(|path| path.is_file());
        Self { subliminal: find("subliminal"), ffsubsync: find("ffsubsync") }
    }

    pub async fn download(&self, query: &str, cancel: &mut watch::Receiver<u64>) -> Result<String> {
        let program = self.subliminal.as_ref().ok_or(Error::MissingTool("subliminal"))?;
        let folder = tempfile::tempdir()?;
        let name = format!("{}.mkv", query.replace(['/', '\0'], " "));
        let mut command = Command::new(program);
        command.args(["download", "-l", LANGUAGE, "-F", "srt", "-d"]).arg(folder.path()).arg("--").arg(name).current_dir(folder.path());
        let result = run(command, "A busca de legendas", DOWNLOAD_LIMIT, cancel).await?;
        let found = std::fs::read_dir(folder.path())?.filter_map(|entry| Some(entry.ok()?.path()))
            .find(|path| path.extension().is_some_and(|extension| extension == "srt"));
        match found {
            Some(path) => Ok(srt::decode(&std::fs::read(path)?)),
            None if !result.status.success() => Err(Error::Search(last_line(&result.stderr))),
            // Sem internet o subliminal termina como se tivesse dado certo; só o texto conta quem falhou.
            None => Err(match silent_sources(&String::from_utf8_lossy(&result.stdout)) {
                Some(sources) => Error::SourcesDown { query: query.to_owned(), sources },
                None => Error::NotFound(query.to_owned()),
            }),
        }
    }

    /// Prepara o script auxiliar com o Python em que o subliminal está instalado.
    fn helper(&self, folder: &Path, action: &str, query: &str) -> Result<Command> {
        let program = self.subliminal.as_ref().ok_or(Error::MissingTool("subliminal"))?;
        let content = std::fs::read(program)?;
        let first = String::from_utf8_lossy(content.split(|byte| *byte == b'\n').next().unwrap_or_default()).into_owned();
        let mut words = first.strip_prefix("#!").ok_or(Error::NoLibrary)?.split_whitespace();
        let interpreter = words.next().filter(|_| first.contains("python")).ok_or(Error::NoLibrary)?;
        let script = folder.join("alternativas.py");
        std::fs::write(&script, HELPER)?;
        let mut command = Command::new(interpreter);
        command.args(words).arg(script).arg(action).arg(format!("{}.mkv", query.replace(['/', '\0'], " "))).current_dir(folder);
        Ok(command)
    }

    pub async fn alternatives(&self, query: &str, cancel: &mut watch::Receiver<u64>) -> Result<Alternatives> {
        let folder = tempfile::tempdir()?;
        let result = run(self.helper(folder.path(), "listar", query)?, "A busca de legendas", DOWNLOAD_LIMIT, cancel).await?;
        if !result.status.success() { return Err(Error::Search(last_line(&result.stderr))); }
        serde_json::from_slice(&result.stdout).map_err(|_| Error::Search("a resposta veio em formato desconhecido".into()))
    }

    pub async fn download_chosen(&self, query: &str, provider: &str, id: &str, cancel: &mut watch::Receiver<u64>) -> Result<String> {
        let folder = tempfile::tempdir()?;
        let output = folder.path().join("escolhida.srt");
        let mut command = self.helper(folder.path(), "baixar", query)?;
        command.arg(provider).arg(id).arg(&output);
        let result = run(command, "O download da legenda", DOWNLOAD_LIMIT, cancel).await?;
        if !result.status.success() || !output.is_file() { return Err(Error::Search(last_line(&result.stderr))); }
        Ok(srt::decode(&std::fs::read(output)?))
    }

    pub async fn sync_by_audio(&self, video: &Path, subtitle: &str, cancel: &mut watch::Receiver<u64>) -> Result<String> {
        let program = self.ffsubsync.as_ref().ok_or(Error::MissingTool("ffsubsync"))?;
        let folder = tempfile::tempdir()?;
        let (input, output) = (folder.path().join("entrada.srt"), folder.path().join("saida.srt"));
        std::fs::write(&input, subtitle)?;
        let mut command = Command::new(program);
        command.arg(video).arg("-i").arg(&input).arg("-o").arg(&output);
        let result = run(command, "A sincronização pelo áudio", AUDIO_LIMIT, cancel).await?;
        if !result.status.success() || !output.is_file() {
            return Err(Error::AudioSync(last_line(&result.stderr)));
        }
        Ok(srt::decode(&std::fs::read(output)?))
    }
}

fn last_line(log: &[u8]) -> String {
    let log = String::from_utf8_lossy(log);
    log.lines().rev().map(str::trim).find(|line| !line.is_empty()).unwrap_or("sem detalhes").chars().take(160).collect()
}

fn silent_sources(output: &str) -> Option<String> {
    let line = output.lines().find(|line| line.contains("providers had an error"))?;
    Some(line.split_once(": ")?.1.trim().trim_end_matches('.').to_owned())
}

/// O AppImage aponta estas variáveis para dentro dele; herdadas, quebram o Python do sistema.
fn outside_bundle(command: &mut Command, bundled: bool) {
    if !bundled { return; }
    for name in ["LD_LIBRARY_PATH", "LD_PRELOAD", "PYTHONHOME", "PYTHONPATH"] { command.env_remove(name); }
}

async fn run(mut command: Command, what: &'static str, limit: Duration, cancel: &mut watch::Receiver<u64>) -> Result<Output> {
    outside_bundle(&mut command, std::env::var_os("APPDIR").is_some());
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    let child = command.spawn()?;
    tokio::select! {
        output = tokio::time::timeout(limit, child.wait_with_output()) => Ok(output.map_err(|_| Error::Timeout(what))??),
        _ = cancel.changed() => Err(Error::Cancelled),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programa_externo_nao_herda_o_ambiente_do_appimage() {
        let removed = |bundled| { let mut command = Command::new("true"); outside_bundle(&mut command, bundled); command.as_std().get_envs().filter(|(_, value)| value.is_none()).count() };
        assert_eq!((removed(true), removed(false)), (4, 0));
    }
}
