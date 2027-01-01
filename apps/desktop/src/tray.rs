//! The icon in the menu bar or taskbar, and its menu.

use slint::{ModelRc, VecModel};
use yapadoo_core::languages::language;

use crate::ui::Tray;
use crate::window;
use crate::{App, change_settings, copy_last, quit, show_window};

pub fn create(app: &App) -> Result<Tray, slint::PlatformError> {
    let tray = Tray::new()?;
    tray.set_mac(cfg!(target_os = "macos"));
    tray.set_win(cfg!(windows));
    let handle = app.clone();
    tray.on_pick(move |i| {
        let only = usize::try_from(i).ok().and_then(|i| handle.settings().languages.get(i).cloned());
        let _ = change_settings(&handle, |settings| settings.only = only);
    });
    let handle = app.clone();
    tray.on_copy(move || copy_last(&handle));
    tray.on_open(|pane| show_window(&pane));
    tray.on_quit(quit);
    Ok(tray)
}

/// Shows the current settings.
pub fn refresh(app: &App) {
    let app = app.clone();
    window::with(move |ui| fill(&ui.tray, &app));
}

pub fn fill(tray: &Tray, app: &App) {
    let settings = app.settings().clone();
    // With one language there is nothing to choose.
    let several = settings.languages.len() > 1;
    let names = settings.languages.iter().filter(|_| several);
    let names: VecModel<_> = names
        .map(|code| language(code).map_or(code.as_str(), |l| l.native).into())
        .collect();
    tray.set_languages(ModelRc::new(names));
    tray.set_several(several);
    tray.set_detect(settings.only.is_none());
    let only = settings
        .only
        .and_then(|only| settings.languages.iter().position(|code| *code == only));
    tray.set_only(only.map_or(-1, |i| i as i32));
    tray.set_has_last(app.last.lock().expect("no code panics while holding this").is_some());
    tray.set_update(app.updates.version().unwrap_or_default().into());
    let shown = if settings.tray { tray.show() } else { tray.hide() };
    if let Err(error) = shown {
        eprintln!("tray: {error}");
    }
}
