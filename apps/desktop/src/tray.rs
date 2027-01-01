//! The icon in the menu bar or taskbar, and its menu.

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use yapadoo_core::languages::language;

use crate::{Yapadoo, cased, change_settings, copy_last, show_window};

const ID: &str = "tray";
const ONLY: &str = "only:";

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let tray = TrayIconBuilder::with_id(ID);
    // The Mac menu bar recolors a plain shape. The Windows taskbar shows the real icon.
    #[cfg(target_os = "macos")]
    let tray = tray.icon_templated(tauri::include_image!("icons/tray.png"));
    #[cfg(not(target_os = "macos"))]
    let tray = tray.icon(tauri::include_image!("icons/32x32.png"));
    tray.tooltip("Yapadoo")
        .menu(&menu(app)?)
        // On Windows, a click opens the app and a right click opens the menu. On a Mac, any click opens the menu.
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_tray_icon_event(|tray, event| {
            let clicked = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            );
            if clicked && cfg!(windows) {
                show_window(tray.app_handle(), "Progress");
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "copy" => copy_last(app),
            "open" => show_window(app, "Progress"),
            "settings" => show_window(app, "General"),
            "quit" => app.exit(0),
            id => {
                if let Some(code) = id.strip_prefix(ONLY) {
                    let only = Some(code.to_string()).filter(|code| !code.is_empty());
                    let _ = change_settings(app, |settings| settings.only = only);
                }
            }
        })
        .build(app)?;
    refresh(app);
    Ok(())
}

/// Shows the current settings.
pub fn refresh(app: &AppHandle) {
    let handle = app.clone();
    // Menus belong to the main thread.
    let _ = app.run_on_main_thread(move || {
        if let Some(tray) = handle.tray_by_id(ID) {
            let _ = tray.set_visible(handle.state::<Yapadoo>().settings().tray);
            if let Ok(menu) = menu(&handle) {
                let _ = tray.set_menu(Some(menu));
            }
        }
    });
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let state = app.state::<Yapadoo>();
    let settings = state.settings().clone();
    let has_last = state.last.lock().expect("no code panics while holding this").is_some();
    let item = |id: &str, text: &str, enabled| MenuItem::with_id(app, id, text, enabled, None::<&str>);
    let mut items: Vec<Box<dyn IsMenuItem<tauri::Wry>>> = Vec::new();
    // With one language there is nothing to choose.
    if settings.languages.len() > 1 {
        let detect = settings.only.is_none();
        let id = ONLY;
        items.push(Box::new(CheckMenuItem::with_id(
            app,
            id,
            cased("Detect Language"),
            true,
            detect,
            None::<&str>,
        )?));
        for code in &settings.languages {
            let name = language(code).map_or(code.as_str(), |l| l.native);
            let only = if cfg!(windows) { "only" } else { "Only" };
            let chosen = settings.only.as_ref() == Some(code);
            items.push(Box::new(CheckMenuItem::with_id(
                app,
                format!("{ONLY}{code}"),
                format!("{name} {only}"),
                true,
                chosen,
                None::<&str>,
            )?));
        }
        items.push(Box::new(PredefinedMenuItem::separator(app)?));
    }
    items.push(Box::new(item("copy", &cased("Copy Last Dictation"), has_last)?));
    items.push(Box::new(PredefinedMenuItem::separator(app)?));
    if let Some(version) = state.updates.version() {
        items.push(Box::new(item("settings", &cased(&format!("Update to {version}…")), true)?));
    }
    items.push(Box::new(item("open", "Open Yapadoo", true)?));
    items.push(Box::new(item(
        "settings",
        if cfg!(target_os = "macos") { "Settings…" } else { "Settings" },
        true,
    )?));
    let quit = if cfg!(target_os = "macos") {
        "Quit Yapadoo"
    } else if cfg!(windows) {
        "Exit"
    } else {
        "Quit"
    };
    items.push(Box::new(item("quit", quit, true)?));
    Menu::with_items(app, &items.iter().map(AsRef::as_ref).collect::<Vec<_>>())
}
