//! The small window that shows Yapadoo is listening. It never takes the focus: that belongs to the app being dictated into.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use slint::winit_030::WinitWindowAccessor as _;
use slint::winit_030::winit::window::Window;

use crate::window::{self, Ui};
use crate::{App, sys};

/// Counts how often it was shown, so that an old timer doesn't hide a new dictation.
static SHOWN: AtomicUsize = AtomicUsize::new(0);

/// Something the user should know, in a few words.
#[derive(Debug, Clone)]
pub struct Notice {
    pub text: String,
    /// What a button next to it offers, with its label.
    pub action: Option<(String, Action)>,
    /// Whether to show the logo next to it.
    pub cheerful: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
pub fn notify(app: &App, notice: Notice) {
    let has_action = notice.action.is_some();
    show(app, has_action);
    window::with(move |ui| {
        ui.overlay.set_notice(notice.text.into());
        ui.overlay.set_cheerful(notice.cheerful);
        let (label, action) = notice.action.unzip();
        ui.overlay.set_action(label.unwrap_or_default().into());
        ui.offer = action;
    });
    hide_after(app, Duration::from_millis(if has_action { 6000 } else { 2600 }));
}

/// Shows it at the bottom of the screen the pointer is on. Unless it is `clickable`, clicks go to whatever is underneath.
pub fn show(_: &App, clickable: bool) {
    SHOWN.fetch_add(1, Ordering::SeqCst);
    window::with(move |ui| {
        ui.overlay.set_notice("".into());
        ui.overlay.set_still(sys::prefers_still());
        ui.overlay.set_active(true);
        on_window(ui, |window| {
            let _ = window.set_cursor_hittest(clickable);
            sys::show_overlay(window);
            window.request_redraw();
        });
    });
}

pub fn hide_after(_: &App, delay: Duration) {
    let shown = SHOWN.load(Ordering::SeqCst);
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        window::with(move |ui| {
            if SHOWN.load(Ordering::SeqCst) == shown {
                // Ends the animation, which would otherwise go on in the hidden window.
                ui.overlay.set_active(false);
                on_window(ui, sys::hide_overlay);
            }
        });
    });
}

fn on_window(ui: &Ui, action: impl FnOnce(&Window)) {
    use slint::ComponentHandle as _;
    ui.overlay.window().with_winit_window(action);
}
