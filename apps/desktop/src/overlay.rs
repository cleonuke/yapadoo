//! The small window that shows Yapadoo is listening. It never takes the focus: that belongs to the app being dictated into.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABEL: &str = "overlay";
const WIDTH: f64 = 520.0;
// GTK makes a web view at least this tall. Everything is at the bottom of the window.
const HEIGHT: f64 = if cfg!(target_os = "linux") { 200.0 } else { 60.0 };
const MARGIN: f64 = 24.0;

/// Counts how often it was shown, so that an old timer doesn't hide a new dictation.
static SHOWN: AtomicUsize = AtomicUsize::new(0);

/// Something the user should know, in a few words.
#[derive(Debug, Clone, Serialize)]
pub struct Notice {
    pub text: String,
    /// What a button next to it offers, with its label.
    pub action: Option<(String, Action)>,
    /// Whether to show the logo next to it.
    pub cheerful: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Copy the last dictation.
    Copy,
    /// Recognize the last dictation again in this language.
    Redo(String),
    /// Try the failed download again.
    Retry,
    /// Open the settings for something the system controls.
    Microphone,
    Sound,
    Accessibility,
    /// Open Yapadoo's window at this pane.
    Open(String),
}

impl Notice {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            action: None,
            cheerful: false,
        }
    }

    pub fn with(mut self, label: impl Into<String>, action: Action) -> Self {
        self.action = Some((label.into(), action));
        self
    }
}

impl From<String> for Notice {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

/// Shows a notice, for long enough to read it and use its button.
pub fn notify(app: &AppHandle, notice: Notice) {
    let has_action = notice.action.is_some();
    show(app, has_action);
    let _ = app.emit_to(LABEL, "notice", notice);
    hide_after(app, Duration::from_millis(if has_action { 6000 } else { 2600 }));
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("Yapadoo")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()?;
    Ok(())
}

/// Shows it at the bottom of the screen the pointer is on. Unless it is `clickable`, clicks go to whatever is underneath.
pub fn show(app: &AppHandle, clickable: bool) {
    SHOWN.fetch_add(1, Ordering::SeqCst);
    on_main_thread(app, move |window| {
        let pointer = window.cursor_position().ok();
        let monitor = pointer
            .and_then(|p| window.monitor_from_point(p.x, p.y).ok().flatten())
            .or_else(|| window.primary_monitor().ok().flatten());
        if let Some(monitor) = monitor {
            let (area, scale) = (monitor.work_area(), monitor.scale_factor());
            let x = f64::from(area.position.x) + (f64::from(area.size.width) - WIDTH * scale) / 2.0;
            let y = f64::from(area.position.y) + f64::from(area.size.height) - (HEIGHT + MARGIN) * scale;
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
        let _ = window.show();
        // Linux only accepts this for a window that has been shown.
        let _ = window.set_ignore_cursor_events(!clickable);
    });
}

pub fn hide_after(app: &AppHandle, delay: Duration) {
    let shown = SHOWN.load(Ordering::SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        on_main_thread(&app, move |window| {
            if SHOWN.load(Ordering::SeqCst) == shown {
                let _ = window.hide();
                let _ = window.emit_to(LABEL, "hidden", ());
            }
        });
    });
}

fn on_main_thread(app: &AppHandle, action: impl FnOnce(&WebviewWindow) + Send + 'static) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(LABEL) {
            action(&window);
        }
    });
}
