//! Up to 0.2.1 the app had another ID, which names its folders. This brings everything over from them.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// The browser data that Windows keeps with the app's own. It's made again when it's missing.
const BROWSER: &str = "EBWebView";

/// Needs to run before anything reads or creates files.
pub fn move_in(app: &AppHandle) -> tauri::Result<()> {
    let path = app.path();
    for folder in [path.app_config_dir()?, path.app_local_data_dir()?, path.app_data_dir()?] {
        for old in old_folders(&folder) {
            if let Err(error) = move_all(&old, &folder) {
                eprintln!("moving {}: {error}", old.display());
            }
        }
    }
    let caches = [
        path.app_cache_dir()?,
        #[cfg(target_os = "macos")]
        path.home_dir()?.join("Library/WebKit/app.yapadoo"),
    ];
    for old in caches.iter().flat_map(|folder| old_folders(folder)) {
        let _ = fs::remove_dir_all(old);
    }
    Ok(())
}

/// Folders of earlier versions next to `folder`.
fn old_folders(folder: &Path) -> Vec<PathBuf> {
    let Some(entries) = folder.parent().and_then(|parent| fs::read_dir(parent).ok()) else {
        return Vec::new();
    };
    let is_old = |name: &OsStr| {
        name.to_str()
            .is_some_and(|name| name.starts_with("io.github.") && name.ends_with(".yapadoo"))
    };
    entries
        .flatten()
        .filter(|entry| is_old(&entry.file_name()))
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

/// Never replaces anything in `new`. What can't be moved stays where it is, and is tried again at the next start.
fn move_all(old: &Path, new: &Path) -> io::Result<()> {
    fs::create_dir_all(new)?;
    for entry in fs::read_dir(old)?.flatten() {
        let to = new.join(entry.file_name());
        if entry.file_name() == BROWSER {
            fs::remove_dir_all(entry.path())?;
        } else if !to.exists() {
            fs::rename(entry.path(), to)?;
        }
    }
    // Fails if something is left.
    fs::remove_dir(old)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brings_everything_over_once() {
        let root = std::env::temp_dir().join(format!("yapadoo-moving-{}", std::process::id()));
        let (old, new) = (root.join("io.github.someone.yapadoo"), root.join("app.yapadoo"));
        fs::create_dir_all(old.join("models")).unwrap();
        fs::create_dir_all(old.join(BROWSER)).unwrap();
        fs::create_dir_all(root.join("io.github.someone.else")).unwrap();
        fs::write(old.join("models/bn.tzf"), "model").unwrap();
        fs::write(old.join("history.jsonl"), "old").unwrap();

        assert_eq!(old_folders(&new), std::slice::from_ref(&old));
        move_all(&old, &new).unwrap();
        assert_eq!(fs::read_to_string(new.join("models/bn.tzf")).unwrap(), "model");
        assert!(!old.exists() && !new.join(BROWSER).exists());

        // An old copy of the app was opened again.
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("history.jsonl"), "newer").unwrap();
        assert!(move_all(&old, &new).is_err());
        assert_eq!(fs::read_to_string(new.join("history.jsonl")).unwrap(), "old");
        assert_eq!(fs::read_to_string(old.join("history.jsonl")).unwrap(), "newer");
        fs::remove_dir_all(root).unwrap();
    }
}
