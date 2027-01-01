//! Looks for new versions and installs them. Only in builds that were told where to look, see CONTRIBUTING.md.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, async_runtime::block_on};
use tauri_plugin_updater::{Error, Update, UpdaterExt as _};

use crate::overlay::{Action, Notice, notify};
use crate::{Yapadoo, cased, tray};

/// Where the newest version is described, and the key that proves an update comes from us.
const SOURCE: Option<(&str, &str)> = match (option_env!("YAPADOO_UPDATE_URL"), option_env!("YAPADOO_UPDATE_KEY")) {
    (Some(url), Some(key)) if !url.is_empty() && !key.is_empty() => Some((url, key)),
    _ => None,
};
const FIRST_CHECK: Duration = Duration::from_secs(60);
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// For the check. A download may take as long as it needs.
const PATIENCE: Duration = Duration::from_secs(20);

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

pub fn are_possible() -> bool {
    SOURCE.is_some()
}

/// Returns the new version if there is one.
pub async fn check(app: &AppHandle) -> Result<Option<String>, String> {
    let (url, key) = SOURCE.ok_or("This version of Yapadoo can’t update itself.")?;
    let look = async {
        let url = url.parse()?;
        app.updater_builder()
            .endpoints(vec![url])?
            .pubkey(key)
            .timeout(PATIENCE)
            .build()?
            .check()
            .await
    };
    let update = look.await.map_err(describe)?;
    let version = update.as_ref().map(|update| update.version.clone());
    *app.state::<Yapadoo>()
        .updates
        .found
        .lock()
        .expect("no code panics while holding this") = update;
    tray::refresh(app);
    Ok(version)
}

/// Installs the version [`check`] found and starts it.
pub async fn install(app: &AppHandle) -> Result<(), String> {
    let update = app.state::<Yapadoo>().updates.get().ok_or("There is nothing to install.")?;
    let (mut done, mut last) = (0, None);
    let progress = |bytes, total| {
        done += bytes;
        if last.is_none_or(|at: Instant| at.elapsed() > Duration::from_millis(100)) {
            last = Some(Instant::now());
            let _ = app.emit("update", (done, total));
        }
    };
    // On Windows, the installer closes the app and opens the new one.
    update
        .download_and_install(progress, || {
            let _ = app.emit("update", (1, 1));
        })
        .await
        .map_err(describe)?;
    app.restart()
}

fn describe(error: Error) -> String {
    eprintln!("update: {error}");
    match error {
        Error::Reqwest(_) | Error::Network(_) | Error::ReleaseNotFound => "Couldn’t reach the download page. Try again later.",
        Error::Minisign(_) | Error::SignatureUtf8(_) | Error::Base64(_) => "The update looked damaged, so it wasn’t installed.",
        Error::AuthenticationFailed => "The update needs your password to install.",
        _ => "The update couldn’t be installed.",
    }
    .into()
}

/// Checks once a day, if the user wants that, and tells them once about each new version.
pub fn watch(app: &AppHandle) {
    if !are_possible() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut told = None;
        let mut wait = FIRST_CHECK;
        loop {
            std::thread::sleep(wait);
            wait = CHECK_EVERY;
            if !app.state::<Yapadoo>().settings().check_updates {
                continue;
            }
            let Ok(Some(version)) = block_on(check(&app)) else { continue };
            let _ = app.emit("settings", ());
            if told.as_ref() != Some(&version) {
                while app.state::<Yapadoo>().keys.is_recording() {
                    std::thread::sleep(Duration::from_secs(5));
                }
                let notice = Notice::new(format!("Yapadoo {version} is out"));
                notify(&app, notice.with(cased("See Update"), Action::Open("General".into())));
                told = Some(version);
            }
        }
    });
}
