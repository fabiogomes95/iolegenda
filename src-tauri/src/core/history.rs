//! Guarda o que havia antes de cada gravação, para desfazer.

use super::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entry {
    id: u64,
    video: PathBuf,
    target: PathBuf,
    /// Falso quando não havia legenda antes: desfazer apaga a que o app criou.
    had_previous: bool,
    /// Ajuste manual acumulado depois desta gravação, em milissegundos.
    #[serde(default)]
    shift: i64,
    /// Gravação cujo "antes" é a legenda sem ajuste manual.
    #[serde(default)]
    base: Option<u64>,
}

#[derive(Debug)]
pub struct History {
    folder: PathBuf,
    entries: Vec<Entry>,
    /// Maior número já usado, contando cópias que o índice não conhece mais.
    last: u64,
    recovered: bool,
}

/// Grava ao lado e troca de uma vez, para uma queda não deixar meia legenda.
fn replace(target: &Path, content: &[u8]) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let folder = target.parent().unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(content)?;
    // Arquivo temporário nasce só do dono; o Jellyfin lê como outro usuário.
    let mode = fs::metadata(target).map_or(0o644, |meta| meta.permissions().mode() & 0o777);
    file.as_file().set_permissions(fs::Permissions::from_mode(mode))?;
    // Sem isto, uma queda de energia logo depois da troca pode deixar o arquivo vazio.
    file.as_file().sync_all()?;
    file.persist(target).map_err(|error| error.error)?;
    Ok(())
}

impl History {
    pub fn open(folder: PathBuf) -> Result<Self> {
        fs::create_dir_all(&folder)?;
        let index = folder.join("historico.json");
        let (mut entries, mut recovered) = (Vec::<Entry>::new(), false);
        if index.is_file() {
            match serde_json::from_slice(&fs::read(&index)?) {
                Ok(read) => entries = read,
                // Um índice estragado não pode impedir o app de abrir; fica guardado ao lado.
                Err(_) => {
                    let aside = (1u32..).map(|n| folder.join(format!("historico-ilegivel-{n}.json"))).find(|path| !path.exists());
                    if let Some(aside) = aside { fs::rename(&index, aside)?; }
                    recovered = true;
                }
            }
        }
        let mut last = entries.iter().map(|entry| entry.id).max().unwrap_or(0);
        for file in fs::read_dir(&folder)? {
            let name = file?.file_name();
            if let Some(id) = name.to_string_lossy().split_once('-').and_then(|(id, _)| id.parse::<u64>().ok()) { last = last.max(id); }
        }
        Ok(Self { folder, entries, last, recovered })
    }

    /// O índice estava ilegível ao abrir e foi preciso começar outro.
    pub fn recovered(&self) -> bool { self.recovered }

    fn before(&self, id: u64) -> PathBuf { self.folder.join(format!("{id}-antes.srt")) }
    fn after(&self, id: u64) -> PathBuf { self.folder.join(format!("{id}-depois.srt")) }
    fn store(&self) -> Result<()> { replace(&self.folder.join("historico.json"), &serde_json::to_vec_pretty(&self.entries)?) }

    pub fn save(&mut self, video: &Path, target: &Path, content: &str) -> Result<()> {
        self.record(video, target, content.as_bytes(), 0, None)
    }

    fn latest(&self, video: &Path) -> Option<&Entry> { self.entries.iter().rev().find(|entry| entry.video == video) }

    /// Ajuste manual em vigor. Zero se a legenda mudou fora do app: aí não há como saber.
    pub fn nudged(&self, video: &Path) -> i64 {
        self.latest(video).filter(|entry| entry.shift != 0)
            .filter(|entry| matches!((fs::read(&entry.target), fs::read(self.after(entry.id))), (Ok(now), Ok(then)) if now == then))
            .map_or(0, |entry| entry.shift)
    }

    pub fn save_nudge(&mut self, video: &Path, target: &Path, content: &str, milliseconds: i64) -> Result<()> {
        let current = self.nudged(video);
        let base = if current == 0 { None } else { self.latest(video).and_then(|entry| entry.base) };
        let base = base.unwrap_or(self.last + 1);
        self.record(video, target, content.as_bytes(), current + milliseconds, Some(base))
    }

    /// Volta à legenda de antes dos ajustes manuais, exatamente como era.
    pub fn reset_nudge(&mut self, video: &Path) -> Result<()> {
        if self.nudged(video) == 0 { return Err(Error::NothingToUndo); }
        let (target, base) = self.latest(video).and_then(|entry| Some((entry.target.clone(), entry.base?))).ok_or(Error::NothingToUndo)?;
        let content = fs::read(self.before(base))?;
        self.record(video, &target, &content, 0, None)
    }

    fn record(&mut self, video: &Path, target: &Path, content: &[u8], shift: i64, base: Option<u64>) -> Result<()> {
        self.last += 1;
        let id = self.last;
        let previous = target.is_file().then(|| fs::read(target)).transpose()?;
        if let Some(previous) = &previous { fs::write(self.before(id), previous)?; }
        fs::write(self.after(id), content)?;
        self.entries.push(Entry { id, video: video.into(), target: target.into(), had_previous: previous.is_some(), shift, base });
        self.store()?;
        if let Err(error) = replace(target, content) {
            self.drop_last(id)?;
            return Err(error);
        }
        Ok(())
    }

    fn drop_last(&mut self, id: u64) -> Result<()> {
        self.entries.retain(|entry| entry.id != id);
        self.store()?;
        for path in [self.before(id), self.after(id)] { if path.is_file() { fs::remove_file(path)?; } }
        Ok(())
    }

    pub fn can_undo(&self, video: &Path) -> bool { self.entries.iter().any(|entry| entry.video == video) }

    pub fn undo(&mut self, video: &Path) -> Result<()> {
        let entry = self.latest(video).cloned().ok_or(Error::NothingToUndo)?;
        let current = fs::read(&entry.target).unwrap_or_default();
        if current != fs::read(self.after(entry.id))? { return Err(Error::ChangedOutside); }
        if entry.had_previous { replace(&entry.target, &fs::read(self.before(entry.id))?)?; } else { fs::remove_file(&entry.target)?; }
        self.drop_last(entry.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zerar_devolve_a_legenda_exata_e_respeita_edicao_de_fora() {
        let folder = tempfile::tempdir().expect("pasta");
        let (video, target) = (folder.path().join("a.mkv"), folder.path().join("a.pt-BR.srt"));
        let read = || fs::read_to_string(&target).expect("lê");
        let mut history = History::open(folder.path().join("h")).expect("abre");
        history.save(&video, &target, "sincronizada").expect("grava");
        assert!(history.nudged(&video) == 0 && matches!(history.reset_nudge(&video), Err(Error::NothingToUndo)));
        history.save_nudge(&video, &target, "a", -500).expect("ajusta");
        history.save_nudge(&video, &target, "b", 100).expect("ajusta");
        let mut history = History::open(folder.path().join("h")).expect("reabre");
        assert_eq!(history.nudged(&video), -400);
        history.reset_nudge(&video).expect("zera");
        assert!(read() == "sincronizada" && history.nudged(&video) == 0);
        history.undo(&video).expect("desfaz o zerar");
        assert!(read() == "b" && history.nudged(&video) == -400);
        // Depois de uma edição de fora, a contagem recomeça dela.
        fs::write(&target, "editada").expect("edita");
        assert_eq!(history.nudged(&video), 0);
        history.save_nudge(&video, &target, "c", 100).expect("ajusta");
        history.reset_nudge(&video).expect("zera");
        assert_eq!(read(), "editada");
    }

    #[test]
    fn indice_estragado_nao_impede_abrir_nem_apaga_as_copias() {
        let folder = tempfile::tempdir().expect("pasta");
        let (video, target, home) = (folder.path().join("a.mkv"), folder.path().join("a.pt-BR.srt"), folder.path().join("h"));
        fs::write(&target, "original").expect("legenda");
        History::open(home.clone()).expect("abre").save(&video, &target, "um").expect("grava");
        fs::write(home.join("historico.json"), "{").expect("estraga");
        let mut history = History::open(home.clone()).expect("abre mesmo assim");
        assert!(history.recovered() && !history.can_undo(&video));
        assert_eq!(fs::read_to_string(home.join("historico-ilegivel-1.json")).expect("guardado"), "{");
        history.save(&video, &target, "dois").expect("grava");
        assert_eq!(fs::read_to_string(home.join("1-antes.srt")).expect("cópia antiga"), "original");
        history.undo(&video).expect("desfaz");
        assert_eq!(fs::read_to_string(&target).expect("lê"), "um");
        assert!(!History::open(home).expect("reabre").recovered());
    }

    #[test]
    fn desfaz_passo_a_passo_e_respeita_mudanca_de_fora() {
        let folder = tempfile::tempdir().expect("pasta");
        let (video, target) = (folder.path().join("a.mkv"), folder.path().join("a.pt-BR.srt"));
        let mut history = History::open(folder.path().join("h")).expect("abre");
        history.save(&video, &target, "um").expect("grava");
        history.save(&video, &target, "dois").expect("grava");
        // Reabrir mostra que o histórico sobrevive ao fechamento do app.
        let mut history = History::open(folder.path().join("h")).expect("reabre");
        history.undo(&video).expect("desfaz");
        assert_eq!(fs::read_to_string(&target).expect("lê"), "um");
        fs::write(&target, "editada à mão").expect("edita");
        assert!(matches!(history.undo(&video), Err(Error::ChangedOutside)));
        fs::write(&target, "um").expect("restaura");
        history.undo(&video).expect("desfaz");
        assert!(!target.exists() && !history.can_undo(&video));
        assert!(matches!(history.undo(&video), Err(Error::NothingToUndo)));
    }
}
