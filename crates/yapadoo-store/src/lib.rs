//! What Yapadoo remembers, on this device only. Shared by the desktop and Android apps.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;

use serde::Serialize;

pub mod history;
pub mod lessons;

/// Replaces the file in one step, so that a crash can't leave half of it.
pub fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let write = || {
        std::fs::create_dir_all(path.parent().expect("the file is in a folder"))?;
        let temporary = path.with_extension("tmp");
        let mut options = OpenOptions::new();
        options.create(true).write(true).truncate(true);
        private(&mut options);
        options.open(&temporary)?.write_all(&serde_json::to_vec_pretty(value)?)?;
        std::fs::rename(temporary, path)
    };
    write().map_err(|e| format!("Yapadoo couldn't save to {}: {e}", path.display()))
}

/// Other people who use this computer can't read it.
pub fn private(_options: &mut OpenOptions) {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(_options, 0o600);
}
