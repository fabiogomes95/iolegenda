//! O app já se chamou Legendário. Traz para a pasta nova o que ficou na antiga.

use super::error::Result;
use std::path::{Path, PathBuf};

const OLD: &str = "br.local.legendario";
const NEW: &str = "br.local.iolegenda";

/// A mesma pasta de dados que o Tauri usa no Linux.
pub fn data_folder() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    from("XDG_DATA_HOME").or_else(|| Some(from("HOME")?.join(".local/share")))
}

/// Precisa rodar antes de a janela abrir, que já cria a pasta nova.
pub fn bring_old_data(data: &Path) -> Result<bool> {
    let (old, new) = (data.join(OLD), data.join(NEW));
    if !old.is_dir() || new.exists() { return Ok(false); }
    std::fs::rename(old, new)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn traz_os_dados_antigos_uma_vez_so() {
        let data = tempfile::tempdir().expect("pasta");
        assert!(!bring_old_data(data.path()).expect("nada a trazer"));
        let old = data.path().join(OLD);
        fs::create_dir_all(old.join("historico")).expect("pasta");
        fs::write(old.join("ultima-pasta"), "/videos").expect("grava");
        assert!(bring_old_data(data.path()).expect("traz"));
        let kept = data.path().join(NEW).join("ultima-pasta");
        assert_eq!(fs::read_to_string(&kept).expect("lê"), "/videos");
        // Uma pasta antiga que reapareça não passa por cima da nova.
        fs::create_dir_all(&old).expect("pasta");
        assert!(!bring_old_data(data.path()).expect("não mexe"));
        assert_eq!(fs::read_to_string(&kept).expect("lê"), "/videos");
    }
}
