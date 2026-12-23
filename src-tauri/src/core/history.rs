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
}

#[derive(Debug)]
pub struct History { folder: PathBuf, entries: Vec<Entry> }

/// Grava ao lado e troca de uma vez, para uma queda não deixar meia legenda.
fn replace(target: &Path, content: &[u8]) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let folder = target.parent().unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(content)?;
    // Arquivo temporário nasce só do dono; o Jellyfin lê como outro usuário.
    let mode = fs::metadata(target).map_or(0o644, |meta| meta.permissions().mode() & 0o777);
    file.as_file().set_permissions(fs::Permissions::from_mode(mode))?;
    file.persist(target).map_err(|error| error.error)?;
    Ok(())
}

impl History {
    pub fn open(folder: PathBuf) -> Result<Self> {
        fs::create_dir_all(&folder)?;
        let index = folder.join("historico.json");
        let entries = if index.is_file() { serde_json::from_slice(&fs::read(index)?)? } else { Vec::new() };
        Ok(Self { folder, entries })
    }

    fn before(&self, id: u64) -> PathBuf { self.folder.join(format!("{id}-antes.srt")) }
    fn after(&self, id: u64) -> PathBuf { self.folder.join(format!("{id}-depois.srt")) }
    fn store(&self) -> Result<()> { replace(&self.folder.join("historico.json"), &serde_json::to_vec_pretty(&self.entries)?) }

    pub fn save(&mut self, video: &Path, target: &Path, content: &str) -> Result<()> {
        let id = self.entries.iter().map(|entry| entry.id).max().unwrap_or(0) + 1;
        let previous = target.is_file().then(|| fs::read(target)).transpose()?;
        if let Some(previous) = &previous { fs::write(self.before(id), previous)?; }
        fs::write(self.after(id), content)?;
        self.entries.push(Entry { id, video: video.into(), target: target.into(), had_previous: previous.is_some() });
        self.store()?;
        if let Err(error) = replace(target, content.as_bytes()) {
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
        let entry = self.entries.iter().rev().find(|entry| entry.video == video).cloned().ok_or(Error::NothingToUndo)?;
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
