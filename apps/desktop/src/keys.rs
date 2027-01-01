//! The keys that start and stop a dictation, and Esc to cancel it.
//!
//! On Mac and Windows these can be keys such as Right Option or Ctrl + Win alone, which takes listening to the
//! keyboard. On Linux, X11 hands us the combinations we register.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use tauri::{AppHandle, Manager};

use crate::Yapadoo;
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
pub fn apply(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let result = system::apply(app, settings);
    let state = app.state::<Yapadoo>();
    *state.keys.error.lock().expect("no code panics while holding this") = result.clone().err();
    result
}

/// Stops listening while the user is choosing a new key.
pub fn pause(app: &AppHandle) {
    system::pause(app);
}

impl Keys {
    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::SeqCst)
    }
}

/// To be called when a recording starts and ends. In between, Esc cancels it instead of reaching other apps.
pub fn set_recording(app: &AppHandle, recording: bool) {
    app.state::<Yapadoo>().keys.recording.store(recording, Ordering::SeqCst);
    system::catch_escape(app, recording);
}

/// Each main or language shortcut, with its language.
fn shortcuts(settings: &Settings) -> impl Iterator<Item = (&str, Option<&str>)> {
    let languages = settings.language_shortcuts.iter();
    std::iter::once((settings.shortcut.as_str(), None)).chain(languages.map(|(code, keys)| (keys.as_str(), Some(code.as_str()))))
}

fn press(app: &AppHandle, language: Option<String>) {
    let state = app.state::<Yapadoo>();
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

fn release(app: &AppHandle) {
    let state = app.state::<Yapadoo>();
    if !state.settings().toggle {
        let _ = state.dictation.send(Command::Stop(Instant::now()));
    }
}

/// `quiet` if the user didn't mean to dictate at all.
fn cancel(app: &AppHandle, quiet: bool) {
    let _ = app.state::<Yapadoo>().dictation.send(Command::Cancel { quiet });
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

    pub fn start(app: &AppHandle) {
        let app = app.clone();
        std::thread::spawn(move || {
            loop {
                let hidden = app.state::<Yapadoo>().keys.system.hidden.clone();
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

    fn handle(app: &AppHandle, event: &KeyEvent, held: Held) -> Held {
        let state = app.state::<Yapadoo>();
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

    pub fn apply(app: &AppHandle, settings: &Settings) -> Result<(), String> {
        let mut bindings: Vec<(Hotkey, Option<String>)> = Vec::new();
        for (keys, language) in shortcuts(settings) {
            let hotkey = parse(keys).ok_or(UNUSABLE)?;
            if bindings.iter().any(|(other, _)| *other == hotkey) {
                return Err(REPEATED.into());
            }
            bindings.push((hotkey, language.map(Into::into)));
        }
        let state = app.state::<Yapadoo>();
        let system = &state.keys.system;
        // Modifiers alone stay visible to other apps, so that they keep working as modifiers.
        *system.hidden.lock().expect("no code panics while holding this") =
            bindings.iter().map(|(hotkey, _)| *hotkey).filter(|h| h.key.is_some()).collect();
        *system.bindings.lock().expect("no code panics while holding this") = bindings;
        Ok(())
    }

    pub fn pause(app: &AppHandle) {
        let state = app.state::<Yapadoo>();
        state
            .keys
            .system
            .bindings
            .lock()
            .expect("no code panics while holding this")
            .clear();
        state.keys.system.hidden.lock().expect("no code panics while holding this").clear();
    }

    pub fn catch_escape(app: &AppHandle, on: bool) {
        let state = app.state::<Yapadoo>();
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

    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt as _, Modifiers, Shortcut, ShortcutEvent, ShortcutState};

    use super::*;

    #[derive(Default)]
    pub struct Keys {
        /// The shortcut being held, by id.
        held: Mutex<Option<u32>>,
        escape: Mutex<Vec<Shortcut>>,
    }

    pub fn start(_: &AppHandle) {}

    pub fn handle(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
        let state = app.state::<Yapadoo>();
        let mut held = state.keys.system.held.lock().expect("no code panics while holding this");
        match event.state() {
            ShortcutState::Pressed if shortcut.key == Code::Escape => cancel(app, false),
            ShortcutState::Pressed if held.is_none() => {
                *held = Some(shortcut.id());
                let settings = state.settings().clone();
                let language = shortcuts(&settings)
                    .find(|(keys, _)| Shortcut::from_str(keys).is_ok_and(|s| s == *shortcut))
                    .and_then(|(_, language)| language.map(Into::into));
                press(app, language);
            }
            ShortcutState::Released if *held == Some(shortcut.id()) => {
                *held = None;
                release(app);
            }
            _ => {}
        }
    }

    pub fn apply(app: &AppHandle, settings: &Settings) -> Result<(), String> {
        let shortcuts = app.global_shortcut();
        shortcuts.unregister_all().map_err(|e| e.to_string())?;
        let mut seen = Vec::new();
        for (keys, _) in super::shortcuts(settings) {
            let shortcut = Shortcut::from_str(keys).map_err(|_| UNUSABLE)?;
            if seen.contains(&shortcut) {
                return Err(REPEATED.into());
            }
            seen.push(shortcut);
            shortcuts
                .register(shortcut)
                .map_err(|_| "Another app already uses that key. Try another one.")?;
        }
        Ok(())
    }

    pub fn pause(app: &AppHandle) {
        let _ = app.global_shortcut().unregister_all();
    }

    /// Don't call this while handling a shortcut: registering one waits for that to end.
    pub fn catch_escape(app: &AppHandle, on: bool) {
        let state = app.state::<Yapadoo>();
        let mut escape = state.keys.system.escape.lock().expect("no code panics while holding this");
        for shortcut in escape.drain(..) {
            let _ = app.global_shortcut().unregister(shortcut);
        }
        if on {
            let settings = state.settings().clone();
            let held = shortcuts(&settings).filter_map(|(keys, _)| Shortcut::from_str(keys).ok().map(|s| s.mods));
            for modifiers in held.chain([Modifiers::empty()]) {
                let shortcut = Shortcut::new(Some(modifiers), Code::Escape);
                if !escape.contains(&shortcut) && app.global_shortcut().register(shortcut).is_ok() {
                    escape.push(shortcut);
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub use system::handle;
