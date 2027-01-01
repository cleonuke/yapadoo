//! Puts text into whatever app is active: copy, press paste, then give the clipboard back.

use std::sync::atomic::Ordering;
use std::sync::mpsc::sync_channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use arboard::{Clipboard, ImageData};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

use crate::App;
use crate::front::{self, Front};
use crate::permissions::{self, Permission};

#[derive(Debug, PartialEq, Eq)]
pub enum Inserted {
    Pasted,
    /// The text is on the clipboard, because this app isn't allowed to press keys.
    CopiedOnly,
    /// Windows doesn't let ordinary apps type into one that runs as administrator.
    #[cfg_attr(not(windows), allow(dead_code))]
    Blocked,
}

enum Previous {
    Text(String),
    Image(ImageData<'static>),
    /// Empty, or something we can't put back.
    Other,
}

/// Copies something the user asked to have copied.
pub fn copy_for_user(app: &App, text: &str) -> Result<(), String> {
    with_clipboard(app, |clipboard| {
        clipboard.set_text(text).map_err(|e| format!("The text couldn’t be copied: {e}"))
    })
}

/// Uses the one clipboard connection we keep, because on Linux what we copied disappears with it.
pub fn with_clipboard<T>(app: &App, action: impl FnOnce(&mut Clipboard) -> Result<T, String>) -> Result<T, String> {
    let mut clipboard = app.clipboard.lock().expect("no code panics while holding the clipboard");
    if clipboard.is_none() {
        *clipboard = Some(Clipboard::new().map_err(|e| format!("The clipboard isn’t available: {e}"))?);
    }
    action(clipboard.as_mut().expect("just set"))
}

/// `replacing` undoes the paste before this one.
/// Don't call this on the main thread: it waits for the main thread to press the keys.
pub fn insert(app: &App, text: &str, replacing: bool) -> Result<Inserted, String> {
    if permissions::accessibility() != Permission::Granted {
        with_clipboard(app, |clipboard| copy(clipboard, text))?;
        return Ok(Inserted::CopiedOnly);
    }
    wait_for_released_modifiers();
    if is_blocked() {
        return Ok(Inserted::Blocked);
    }
    if replacing {
        press(app, Z)?;
        sleep(Duration::from_millis(150));
    }
    with_clipboard(app, |clipboard| {
        let previous = if let Ok(text) = clipboard.get_text() {
            Previous::Text(text)
        } else {
            clipboard.get_image().map_or(Previous::Other, Previous::Image)
        };
        copy(clipboard, text)?;
        press(app, V)?;
        // The other app reads the clipboard when it gets around to it.
        sleep(Duration::from_millis(400));
        // Leave it alone if something else was copied in the meantime.
        if clipboard.get_text().is_ok_and(|now| now == text) {
            // Not getting the old contents back is no reason to fail: the text is already in place.
            let _ = match previous {
                Previous::Text(old) => clipboard.set_text(old),
                Previous::Image(old) => clipboard.set_image(old),
                Previous::Other => clipboard.clear(),
            };
        }
        Ok(Inserted::Pasted)
    })
}

/// Copies without leaving a trace in clipboard history, where the system has one.
fn copy(clipboard: &mut Clipboard, text: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    use arboard::SetExtApple;
    #[cfg(target_os = "linux")]
    use arboard::SetExtLinux;
    #[cfg(windows)]
    use arboard::SetExtWindows;
    clipboard
        .set()
        .exclude_from_history()
        .text(text)
        .map_err(|e| format!("The text couldn't be copied: {e}"))
}

// Codes rather than letters, so they also work on layouts without a V, such as Bangla.
const V: u32 = if cfg!(target_os = "macos") {
    9
} else if cfg!(windows) {
    0x56
} else {
    0x76
};
const Z: u32 = if cfg!(target_os = "macos") {
    6
} else if cfg!(windows) {
    0x5A
} else {
    0x7A
};

/// Presses `key` with Command or Ctrl.
fn press(app: &App, key: u32) -> Result<(), String> {
    app.keys.pasting.store(true, Ordering::SeqCst);
    // macOS only allows looking up keys on the main thread.
    let (tx, rx) = sync_channel(1);
    let sent = slint::invoke_from_event_loop(move || {
        let _ = tx.send(press_now(key));
    });
    let result = sent.map_err(|e| e.to_string()).and_then(|()| rx.recv().map_err(|e| e.to_string())?);
    // Until our own listener has seen them.
    sleep(Duration::from_millis(50));
    app.keys.pasting.store(false, Ordering::SeqCst);
    result
}

fn press_now(key: u32) -> Result<(), String> {
    const MODIFIER: Key = if cfg!(target_os = "macos") { Key::Meta } else { Key::Control };
    let settings = Settings {
        open_prompt_to_get_permissions: false,
        ..Settings::default()
    };
    let mut keys = Enigo::new(&settings).map_err(|e| e.to_string())?;
    keys.key(MODIFIER, Direction::Press).map_err(|e| e.to_string())?;
    let pressed = keys.key(Key::Other(key), Direction::Click);
    let released = keys.key(MODIFIER, Direction::Release);
    pressed.and(released).map_err(|e| e.to_string())
}

/// Whether Windows would drop our keys, because the active app runs as administrator and we don't.
fn is_blocked() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, GetLastError};
        use windows_sys::Win32::Security::TOKEN_QUERY;
        use windows_sys::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
        // SAFETY: plain queries. Every handle is checked before use and closed once.
        unsafe {
            let mut id = 0;
            GetWindowThreadProcessId(GetForegroundWindow(), &mut id);
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
            if process.is_null() {
                return false;
            }
            // An ordinary process may not look at an administrator's token.
            let mut token = std::ptr::null_mut();
            let denied = OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 && GetLastError() == ERROR_ACCESS_DENIED;
            if !token.is_null() {
                CloseHandle(token);
            }
            CloseHandle(process);
            denied
        }
    }
    #[cfg(not(windows))]
    false
}

/// The app that text goes to. Clicking one of our buttons on a Mac makes Yapadoo the active app, so to type after
/// that, the other one has to come back first.
#[derive(Clone)]
pub struct Target {
    pub app: Option<Front>,
    #[cfg(target_os = "macos")]
    process: Option<i32>,
}

impl Target {
    pub fn current() -> Self {
        Self {
            app: front::app(),
            #[cfg(target_os = "macos")]
            process: objc2_app_kit::NSWorkspace::sharedWorkspace()
                .frontmostApplication()
                .map(|app| app.processIdentifier()),
        }
    }

    pub fn activate(&self) {
        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};
            let app = self.process.and_then(NSRunningApplication::runningApplicationWithProcessIdentifier);
            if let Some(app) = app {
                app.activateWithOptions(NSApplicationActivationOptions::empty());
                sleep(Duration::from_millis(200));
            }
        }
    }
}

/// The shortcut ends when its first key comes up. If Shift were still down, paste would become another command.
/// The wait is long because the user may already be holding the shortcut again.
fn wait_for_released_modifiers() {
    let start = Instant::now();
    while modifiers_down() && start.elapsed() < Duration::from_secs(10) {
        sleep(Duration::from_millis(10));
    }
    sleep(Duration::from_millis(30));
}

#[cfg(target_os = "macos")]
fn modifiers_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceFlagsState(state: i32) -> u64;
    }
    const HARDWARE: i32 = 1;
    const SHIFT_CONTROL_OPTION_COMMAND: u64 = 0x1E_0000;
    // SAFETY: a plain query that accepts any state id.
    unsafe { CGEventSourceFlagsState(HARDWARE) & SHIFT_CONTROL_OPTION_COMMAND != 0 }
}

#[cfg(windows)]
fn modifiers_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT};
    // SAFETY: a plain query. The top bit, the sign, means the key is down.
    [VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT]
        .iter()
        .any(|key| unsafe { GetAsyncKeyState(i32::from(*key)) } < 0)
}

#[cfg(target_os = "linux")]
fn modifiers_down() -> bool {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, KeyButMask};
    let held = || {
        let (connection, screen) = x11rb::connect(None).ok()?;
        let root = connection.setup().roots[screen].root;
        Some(connection.query_pointer(root).ok()?.reply().ok()?.mask)
    };
    let modifiers = KeyButMask::SHIFT | KeyButMask::CONTROL | KeyButMask::MOD1 | KeyButMask::MOD4;
    held().is_some_and(|mask| mask & modifiers != KeyButMask::default())
}
