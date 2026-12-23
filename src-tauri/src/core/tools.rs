//! Programas externos: o subliminal baixa; o ffsubsync só entra quando o vídeo não
//! traz nenhuma legenda para servir de referência.

use super::error::{Error, Result};
use super::srt;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::watch;

pub const LANGUAGE: &str = "pt-BR";
const DOWNLOAD_LIMIT: Duration = Duration::from_secs(90);
/// Pelo áudio, o arquivo inteiro precisa ser lido do disco.
const AUDIO_LIMIT: Duration = Duration::from_secs(20 * 60);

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
        run(command, "A busca de legendas", DOWNLOAD_LIMIT, cancel).await?;
        let found = std::fs::read_dir(folder.path())?.filter_map(|entry| Some(entry.ok()?.path()))
            .find(|path| path.extension().is_some_and(|extension| extension == "srt"));
        match found {
            Some(path) => Ok(srt::decode(&std::fs::read(path)?)),
            None => Err(Error::NotFound(query.to_owned())),
        }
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
            let log = String::from_utf8_lossy(&result.stderr);
            let reason = log.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("sem detalhes");
            return Err(Error::AudioSync(reason.trim().chars().take(160).collect()));
        }
        Ok(srt::decode(&std::fs::read(output)?))
    }
}

async fn run(mut command: Command, what: &'static str, limit: Duration, cancel: &mut watch::Receiver<u64>) -> Result<Output> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).kill_on_drop(true);
    let child = command.spawn()?;
    tokio::select! {
        output = tokio::time::timeout(limit, child.wait_with_output()) => Ok(output.map_err(|_| Error::Timeout(what))??),
        _ = cancel.changed() => Err(Error::Cancelled),
    }
}
