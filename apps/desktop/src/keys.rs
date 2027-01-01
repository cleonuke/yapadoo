//! The keys that start and stop a dictation, and Esc to cancel it.
//!
//! On Mac and Windows these can be keys such as Right Option or Ctrl + Win alone, which takes listening to the
//! keyboard. On Linux, X11 hands us the combinations we register.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::App;
use crate::dictation::Command;
use crate::settings::Settings;

#[derive(Default)]
pub struct Keys {
    /// Why the keys don't work right now, if they don't.
    pub error: Mutex<Option<String>>,
    /// Set from the press that starts a recording until the recording ends.
    recording: AtomicBool,
    system: system::Keys,
}

pub use system::start;

/// Listens for the keys in `settings` from now on.
pub fn apply(app: &App, settings: &Settings) -> Result<(), String> {
    let result = system::apply(app, settings);
    let state = app;
    *state.keys.error.lock().expect("no code panics while holding this") = result.clone().err();
    result
}

/// Stops listening while the user is choosing a new key.
pub fn pause(app: &App) {
    system::pause(app);
}

impl Keys {
    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::SeqCst)
    }
}

/// To be called when a recording starts and ends. In between, Esc cancels it instead of reaching other apps.
pub fn set_recording(app: &App, recording: bool) {
    app.keys.recording.store(recording, Ordering::SeqCst);
    system::catch_escape(app, recording);
}

/// Each main or language shortcut, with its language.
fn shortcuts(settings: &Settings) -> impl Iterator<Item = (&str, Option<&str>)> {
    let languages = settings.language_shortcuts.iter();
    std::iter::once((settings.shortcut.as_str(), None)).chain(languages.map(|(code, keys)| (keys.as_str(), Some(code.as_str()))))
}

fn press(app: &App, language: Option<String>) {
    let state = app;
    let toggle = state.settings().toggle;
    let recording = state.keys.recording.swap(true, Ordering::SeqCst);
    let _ = state.dictation.send(if toggle && recording {
        Command::Stop(Instant::now())
    } else {
        Command::Start {
            language,
            at: Instant::now(),
            hold: !toggle,
        }
    });
}

fn release(app: &App) {
    let state = app;
    if !state.settings().toggle {
        let _ = state.dictation.send(Command::Stop(Instant::now()));
    }
}

/// `quiet` if the user didn't mean to dictate at all.
fn cancel(app: &App, quiet: bool) {
    let _ = app.dictation.send(Command::Cancel { quiet });
}

const UNUSABLE: &str = "Yapadoo can’t use that key. Try another one.";
const REPEATED: &str = "You already use that key in Yapadoo. Try another one.";

#[cfg(not(target_os = "linux"))]
mod system {
    use std::collections::HashSet;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use handy_keys::{BlockingHotkeys, Hotkey, Key, KeyEvent, KeyboardListener, Modifiers};

    use super::*;
    use crate::permissions::{self, Permission};

    pub struct Keys {
        bindings: Mutex<Vec<(Hotkey, Option<String>)>>,
        /// What other apps don't get to see.
        hidden: BlockingHotkeys,
    }

    impl Default for Keys {
        fn default() -> Self {
            Self {
                bindings: Mutex::default(),
                hidden: Arc::new(Mutex::new(HashSet::new())),
            }
        }
    }

    pub fn start(app: &App) {
        let app = app.clone();
        std::thread::spawn(move || {
            loop {
                let hidden = app.keys.system.hidden.clone();
                // Without full access, macOS may let us listen and then send nothing.
                let allowed = permissions::accessibility() == Permission::Granted;
                if allowed && let Ok(listener) = KeyboardListener::new_with_blocking(hidden) {
                    let mut held = Held::Nothing;
                    while let Ok(event) = listener.recv() {
                        held = handle(&app, &event, held);
                    }
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
    }

    enum Held {
        Nothing,
        Hotkey(Hotkey),
        /// Keys that already did what they do. They start nothing until all are up.
        Spent,
    }

    fn handle(app: &App, event: &KeyEvent, held: Held) -> Held {
        let state = app;
        let recording = state.keys.recording.load(Ordering::SeqCst);
        if recording && event.is_key_down && event.key == Some(Key::Escape) {
            cancel(app, false);
            return Held::Spent;
        }
        match held {
            Held::Hotkey(hotkey) if is_other_shortcut(hotkey, event) => {
                cancel(app, true);
                Held::Spent
            }
            Held::Hotkey(hotkey) if is_release(hotkey, event) => {
                release(app);
                Held::Nothing
            }
            Held::Spent if !event.is_key_down && event.modifiers.is_empty() => Held::Nothing,
            Held::Nothing if event.is_key_down => {
                let bindings = state.keys.system.bindings.lock().expect("no code panics while holding this");
                let pressed = bindings
                    .iter()
                    .find(|(hotkey, _)| hotkey.key == event.key && hotkey.modifiers.matches(event.modifiers))
                    .cloned();
                drop(bindings);
                let Some((hotkey, language)) = pressed else {
                    return Held::Nothing;
                };
                if hotkey.key.is_none() {
                    hide_system_menu();
                }
                press(app, language);
                Held::Hotkey(hotkey)
            }
            held => held,
        }
    }

    /// Whether Ctrl + Win, say, turns out to be the beginning of Ctrl + Win + D.
    fn is_other_shortcut(hotkey: Hotkey, event: &KeyEvent) -> bool {
        hotkey.key.is_none() && event.is_key_down && (event.key.is_some() || !hotkey.modifiers.matches(event.modifiers))
    }

    fn is_release(hotkey: Hotkey, event: &KeyEvent) -> bool {
        let modifiers_changed = event.key.is_none() && !hotkey.modifiers.matches(event.modifiers);
        !event.is_key_down && (modifiers_changed || (event.key.is_some() && event.key == hotkey.key))
    }

    /// Windows opens the Start menu when Win goes up with no other key pressed since it went down. An unassigned
    /// key counts as one.
    fn hide_system_menu() {
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput};
            let key = |flags| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0xE8,
                        wScan: 0,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            let press = [key(0), key(KEYEVENTF_KEYUP)];
            // SAFETY: the pointer and count describe `press`, and the size is that of its elements.
            unsafe { SendInput(2, press.as_ptr(), size_of::<INPUT>() as i32) };
        }
    }

    pub fn apply(app: &App, settings: &Settings) -> Result<(), String> {
        let mut bindings: Vec<(Hotkey, Option<String>)> = Vec::new();
        for (keys, language) in shortcuts(settings) {
            let hotkey = parse(keys).ok_or(UNUSABLE)?;
            if bindings.iter().any(|(other, _)| *other == hotkey) {
                return Err(REPEATED.into());
            }
            bindings.push((hotkey, language.map(Into::into)));
        }
        let state = app;
        let system = &state.keys.system;
        // Modifiers alone stay visible to other apps, so that they keep working as modifiers.
        *system.hidden.lock().expect("no code panics while holding this") =
            bindings.iter().map(|(hotkey, _)| *hotkey).filter(|h| h.key.is_some()).collect();
        *system.bindings.lock().expect("no code panics while holding this") = bindings;
        Ok(())
    }

    pub fn pause(app: &App) {
        let state = app;
        state
            .keys
            .system
            .bindings
            .lock()
            .expect("no code panics while holding this")
            .clear();
        state.keys.system.hidden.lock().expect("no code panics while holding this").clear();
    }

    pub fn catch_escape(app: &App, on: bool) {
        let state = app;
        let bindings = state.keys.system.bindings.lock().expect("no code panics while holding this");
        let mut hidden = state.keys.system.hidden.lock().expect("no code panics while holding this");
        hidden.retain(|hotkey| hotkey.key != Some(Key::Escape));
        if on {
            let held = bindings.iter().map(|(hotkey, _)| hotkey.modifiers);
            hidden.extend(held.chain([Modifiers::empty()]).map(|modifiers| Hotkey {
                modifiers,
                key: Some(Key::Escape),
            }));
        }
    }

    /// Reads names such as "Ctrl+Shift+KeyB": what browsers call the keys.
    fn parse(keys: &str) -> Option<Hotkey> {
        let name = |key: &str| match key {
            "Backquote" => "Grave".into(),
            "BracketLeft" => "LeftBracket".into(),
            "BracketRight" => "RightBracket".into(),
            "Delete" => "ForwardDelete".into(),
            _ => {
                let bare = ["Key", "Digit", "Arrow"].iter().find_map(|prefix| key.strip_prefix(prefix));
                bare.unwrap_or(key)
                    .replace("Numpad", "Keypad")
                    .replace("Subtract", "Minus")
                    .replace("Add", "Plus")
            }
        };
        keys.split('+').map(name).collect::<Vec<_>>().join("+").parse().ok()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reads_browser_key_names() {
            assert_eq!(parse("AltRight"), Hotkey::new(Modifiers::OPT_RIGHT, None).ok());
            assert_eq!(parse("Ctrl+Super"), Hotkey::new(Modifiers::CTRL | Modifiers::CMD, None).ok());
            assert_eq!(parse("Alt+KeyB"), Hotkey::new(Modifiers::OPT, Key::B).ok());
            assert_eq!(parse("Ctrl+Digit1"), Hotkey::new(Modifiers::CTRL, Key::Num1).ok());
            assert_eq!(parse("ArrowLeft"), Hotkey::new(Modifiers::empty(), Key::LeftArrow).ok());
            assert_eq!(parse("NumpadAdd"), Hotkey::new(Modifiers::empty(), Key::KeypadPlus).ok());
            assert_eq!(parse("Nonsense"), None);
        }

        #[test]
        fn tells_a_longer_shortcut_from_letting_go() {
            let ctrl_win = parse("Ctrl+Super").unwrap();
            let event = |modifiers, key, is_key_down| KeyEvent {
                modifiers,
                key,
                is_key_down,
                changed_modifier: None,
            };
            let both = Modifiers::CTRL_LEFT | Modifiers::CMD_LEFT;
            assert!(is_other_shortcut(ctrl_win, &event(both, Some(Key::D), true)));
            assert!(is_other_shortcut(ctrl_win, &event(both | Modifiers::SHIFT_LEFT, None, true)));
            assert!(!is_other_shortcut(ctrl_win, &event(both, None, true)));
            assert!(is_release(ctrl_win, &event(Modifiers::CTRL_LEFT, None, false)));
            assert!(!is_release(ctrl_win, &event(both, None, false)));
        }
    }
}

#[cfg(target_os = "linux")]
mod system {
    use std::str::FromStr;

    use global_hotkey::hotkey::{Code, HotKey, Modifiers};
    use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

    use super::*;

    #[derive(Default)]
    pub struct Keys {
        /// Missing if there is no X11 to ask.
        manager: Mutex<Option<GlobalHotKeyManager>>,
        /// What is registered, besides Esc.
        registered: Mutex<Vec<(HotKey, Option<String>)>>,
        /// The shortcut being held, by id.
        held: Mutex<Option<u32>>,
        escape: Mutex<Vec<HotKey>>,
    }

    pub fn start(app: &App) {
        match GlobalHotKeyManager::new() {
            Ok(manager) => *lock(&app.keys.system.manager) = Some(manager),
            Err(error) => eprintln!("shortcuts: {error}"),
        }
        let app = app.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |event| handle(&app, event)));
    }

    fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        value.lock().expect("no code panics while holding this")
    }

    fn handle(app: &App, event: GlobalHotKeyEvent) {
        let system = &app.keys.system;
        let mut held = lock(&system.held);
        match event.state {
            HotKeyState::Pressed if lock(&system.escape).iter().any(|key| key.id() == event.id) => cancel(app, false),
            HotKeyState::Pressed if held.is_none() => {
                let pressed = lock(&system.registered).iter().find(|(key, _)| key.id() == event.id).cloned();
                if let Some((_, language)) = pressed {
                    *held = Some(event.id);
                    press(app, language);
                }
            }
            HotKeyState::Released if *held == Some(event.id) => {
                *held = None;
                release(app);
            }
            _ => {}
        }
    }

    pub fn apply(app: &App, settings: &Settings) -> Result<(), String> {
        pause(app);
        let system = &app.keys.system;
        let manager = lock(&system.manager);
        let manager = manager.as_ref().ok_or("Yapadoo can’t listen for keys on this desktop.")?;
        for (keys, language) in shortcuts(settings) {
            let key = HotKey::from_str(keys).map_err(|_| UNUSABLE)?;
            if lock(&system.registered).iter().any(|(other, _)| *other == key) {
                return Err(REPEATED.into());
            }
            manager
                .register(key)
                .map_err(|_| "Another app already uses that key. Try another one.")?;
            lock(&system.registered).push((key, language.map(Into::into)));
        }
        Ok(())
    }

    pub fn pause(app: &App) {
        let system = &app.keys.system;
        let registered = std::mem::take(&mut *lock(&system.registered));
        if let Some(manager) = &*lock(&system.manager) {
            for (key, _) in registered {
                let _ = manager.unregister(key);
            }
        }
    }

    /// Don't call this while handling a shortcut: registering one waits for that to end.
    pub fn catch_escape(app: &App, on: bool) {
        let system = &app.keys.system;
        let manager = lock(&system.manager);
        let Some(manager) = &*manager else { return };
        for key in std::mem::take(&mut *lock(&system.escape)) {
            let _ = manager.unregister(key);
        }
        if on {
            let mut held: Vec<Modifiers> = lock(&system.registered).iter().map(|(key, _)| key.mods).collect();
            held.push(Modifiers::empty());
            for modifiers in held {
                let key = HotKey::new(Some(modifiers), Code::Escape);
                if !lock(&system.escape).contains(&key) && manager.register(key).is_ok() {
                    lock(&system.escape).push(key);
                }
            }
        }
    }
}
