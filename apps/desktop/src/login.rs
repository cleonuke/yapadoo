//! Starting with the computer.

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

use crate::BACKGROUND;

fn entry() -> Result<AutoLaunch, String> {
    // An AppImage runs from a folder that is gone after it closes.
    let app = match std::env::var_os("APPIMAGE").filter(|_| cfg!(target_os = "linux")) {
        Some(image) => image.into(),
        None => std::env::current_exe()
            .and_then(|app| if cfg!(target_os = "macos") { app.canonicalize() } else { Ok(app) })
            .map_err(|e| e.to_string())?,
    };
    let mut entry = AutoLaunchBuilder::new();
    entry
        .set_app_name("Yapadoo")
        .set_app_path(&app.display().to_string())
        .set_args(&[BACKGROUND]);
    #[cfg(target_os = "macos")]
    entry.set_macos_launch_mode(auto_launch::MacOSLaunchMode::LaunchAgent);
    entry.build().map_err(|e| e.to_string())
}

pub fn is_on() -> bool {
    entry().is_ok_and(|entry| entry.is_enabled().unwrap_or(false))
}

pub fn set(on: bool) -> Result<(), String> {
    let entry = entry()?;
    let result = if on { entry.enable() } else { entry.disable() };
    match result {
        // Windows says so if it was off already.
        Err(auto_launch::Error::Io(error)) if !on && error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result.map_err(|e| e.to_string()),
    }
}
