//! Looks for new versions and installs them. Only in builds that were told where to look, see CONTRIBUTING.md.

use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use cargo_packager_updater::{Config, Error, Update, UpdaterBuilder};

use crate::overlay::{Action, Notice, notify};
use crate::{App, cased, single, tray, window};

/// Where the newest version is described, and the key that proves an update comes from us.
const SOURCE: Option<(&str, &str)> = match (option_env!("YAPADOO_UPDATE_URL"), option_env!("YAPADOO_UPDATE_KEY")) {
    (Some(url), Some(key)) if !url.is_empty() && !key.is_empty() => Some((url, key)),
    _ => None,
};
const FIRST_CHECK: Duration = Duration::from_secs(60);
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// For the check. A download may take as long as it needs.
const PATIENCE: Duration = Duration::from_secs(20);
const NOT_HERE: &str = "This version of Yapadoo can’t update itself.";

#[derive(Default)]
pub struct Updates {
    found: Mutex<Option<Update>>,
}

impl Updates {
    /// The new version, if one was found.
    pub fn version(&self) -> Option<String> {
        self.get().map(|update| update.version)
    }

    fn get(&self) -> Option<Update> {
        self.found.lock().expect("no code panics while holding this").clone()
    }
}

/// Whether this build can look for new versions.
pub fn are_known() -> bool {
    SOURCE.is_some()
}

/// On Linux, only an AppImage can replace itself. Packages are replaced by downloading the new one.
pub fn can_install() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_some()
}

/// Returns the new version if there is one.
pub fn check(app: &App) -> Result<Option<String>, String> {
    let (url, key) = SOURCE.ok_or(NOT_HERE)?;
    let look = || {
        let version = env!("CARGO_PKG_VERSION").parse()?;
        let config = Config {
            endpoints: vec![url.parse()?],
            pubkey: key.into(),
            ..Config::default()
        };
        UpdaterBuilder::new(version, config).timeout(PATIENCE).build()?.check()
    };
    let mut update = look().map_err(|e| describe(&e))?;
    if let Some(update) = &mut update {
        update.timeout = None;
    }
    let version = update.as_ref().map(|update| update.version.clone());
    *app.updates.found.lock().expect("no code panics while holding this") = update;
    tray::refresh(app);
    Ok(version)
}

/// Installs the version [`check`] found and starts it.
pub fn install(app: &App) -> Result<(), String> {
    let update = app.updates.get().ok_or("There is nothing to install.")?;
    let done = AtomicUsize::new(0);
    let last = Mutex::new(None);
    let progress = |bytes, total: Option<u64>| {
        let done = done.fetch_add(bytes, Ordering::Relaxed) + bytes;
        let mut last = last.lock().expect("no code panics while holding this");
        if last.is_none_or(|at: Instant| at.elapsed() > Duration::from_millis(100)) {
            *last = Some(Instant::now());
            window::update_progress(done as u64, total);
        }
    };
    let bytes = update
        .download_extended(progress, || window::update_progress(1, Some(1)))
        .map_err(|e| describe(&e))?;
    // On Windows, the installer closes the app and opens the new one.
    update.install(bytes).map_err(|e| describe(&e))?;
    single::let_go();
    let started = match std::env::var_os("APPIMAGE") {
        Some(image) => Command::new(image).spawn(),
        None => std::env::current_exe().and_then(|app| Command::new(app).spawn()),
    };
    started.map_err(|e| format!("The update is installed. Open Yapadoo again to use it. ({e})"))?;
    crate::quit();
    Ok(())
}

fn describe(error: &Error) -> String {
    eprintln!("update: {error}");
    match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => "Couldn’t reach the download page. Try again later.",
        Error::Minisign(_) | Error::SignatureUtf8(_) | Error::Base64(_) => "The update looked damaged, so it wasn’t installed.",
        _ => "The update couldn’t be installed.",
    }
    .into()
}

/// Checks once a day, if the user wants that, and tells them once about each new version.
pub fn watch(app: &App) {
    if !are_known() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut told = None;
        let mut wait = FIRST_CHECK;
        loop {
            std::thread::sleep(wait);
            wait = CHECK_EVERY;
            if !app.settings().check_updates {
                continue;
            }
            let Ok(Some(version)) = check(&app) else { continue };
            window::refresh();
            if told.as_ref() != Some(&version) {
                while app.keys.is_recording() {
                    std::thread::sleep(Duration::from_secs(5));
                }
                let notice = Notice::new(format!("Yapadoo {version} is out"));
                notify(&app, notice.with(cased("See Update"), Action::Open("About".into())));
                told = Some(version);
            }
        }
    });
}
