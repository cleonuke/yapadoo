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
    /// While we press Ctrl + V ourselves. That Ctrl starts no dictation, even if the user chose it alone.
    pub pasting: AtomicBool,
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

/// Every shortcut, with its language if it has one.
fn shortcuts(settings: &Settings) -> impl Iterator<Item = (&str, Option<&str>)> {
    let languages = settings.language_shortcuts.iter();
    let second = settings.second_shortcut.as_deref().map(|keys| (keys, None));
    std::iter::once((settings.shortcut.as_str(), None))
        .chain(second)
        .chain(languages.map(|(code, keys)| (keys.as_str(), Some(code.as_str()))))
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
        /// The keyboard layout that `hidden` is right for. 0 for none.
        #[cfg(windows)]
        layout: std::sync::atomic::AtomicUsize,
    }

    impl Default for Keys {
        fn default() -> Self {
            Self {
                bindings: Mutex::default(),
                hidden: Arc::new(Mutex::new(HashSet::new())),
                #[cfg(windows)]
                layout: Default::default(),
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
                    #[cfg(windows)]
                    alt::hide(&app);
                    while let Ok(event) = listener.recv() {
                        #[cfg(windows)]
                        alt::hide(&app);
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
                if hotkey.key.is_none() && state.keys.pasting.load(Ordering::SeqCst) {
                    return Held::Nothing;
                }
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
        // The mark is the one handy-keys puts on its own. Without it, it compares what it knows with the keyboard, which
        // may not count the key that just went down yet. That would end the dictation at once.
        #[cfg(windows)]
        tap(0xE8, 0x484B_4D4D);
    }

    #[cfg(windows)]
    fn tap(code: u16, mark: usize) {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput};
        let key = |flags| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: code,
                    wScan: 0,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: mark,
                },
            },
        };
        let press = [key(0), key(KEYEVENTF_KEYUP)];
        // SAFETY: the pointer and count describe `press`, and the size is that of its elements.
        unsafe { SendInput(2, press.as_ptr(), size_of::<INPUT>() as i32) };
    }

    /// Keeps Alt from other apps while it starts a dictation by itself. They open their menu when it goes up, and the
    /// text would end up there. Holding it repeats it, so one unassigned key in between doesn't help.
    #[cfg(windows)]
    mod alt {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, VkKeyScanExW};
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

        use super::*;

        /// Call this often: the layout can be another one in every window.
        pub fn hide(app: &App) {
            let system = &app.keys.system;
            // SAFETY: plain queries, which accept that there is no window.
            let layout = unsafe { GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), std::ptr::null_mut())) };
            if system.layout.swap(layout as usize, Ordering::SeqCst) == layout as usize {
                return;
            }
            let bindings = system.bindings.lock().expect("no code panics while holding this");
            let mut hidden = system.hidden.lock().expect("no code panics while holding this");
            for modifiers in [Modifiers::OPT_LEFT, Modifiers::OPT_RIGHT] {
                let alt = Hotkey { modifiers, key: None };
                let wanted = bindings.iter().any(|(hotkey, _)| *hotkey == alt);
                // On some layouts the right one types letters such as €, and opens no menu.
                let types = || {
                    (0x20..0x3000).any(|letter| {
                        // SAFETY: a plain query. The high byte has the modifiers: 2 is Ctrl and 4 is Alt.
                        let found = unsafe { VkKeyScanExW(letter, layout) };
                        found != -1 && (found >> 8) & 6 == 6
                    })
                };
                if wanted && (modifiers == Modifiers::OPT_LEFT || !types()) {
                    hidden.insert(alt);
                } else {
                    hidden.remove(&alt);
                }
            }
        }
    }

    /// Nobody can do that anymore once the key belongs to us.
    #[cfg(windows)]
    fn turn_off_caps_lock() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CAPITAL};
        // SAFETY: a plain query. The lowest bit means that it's on.
        if unsafe { GetKeyState(i32::from(VK_CAPITAL)) } & 1 != 0 {
            tap(VK_CAPITAL, 0);
            // Until our own listener has let it pass.
            std::thread::sleep(Duration::from_millis(50));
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
        #[cfg(windows)]
        if bindings.iter().any(|(hotkey, _)| hotkey.key == Some(Key::CapsLock)) {
            turn_off_caps_lock();
        }
        let state = app;
        let system = &state.keys.system;
        // Modifiers alone stay visible to other apps, so that they keep working as modifiers.
        *system.hidden.lock().expect("no code panics while holding this") =
            bindings.iter().map(|(hotkey, _)| *hotkey).filter(|h| h.key.is_some()).collect();
        #[cfg(windows)]
        system.layout.store(0, Ordering::SeqCst);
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
            assert_eq!(parse("MouseX1"), Hotkey::new(Modifiers::empty(), Key::MouseX1).ok());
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
    use x11rb::connection::Connection as _;
    use x11rb::protocol::Event;
    use x11rb::protocol::xproto::{ButtonIndex, ConnectionExt as _, EventMask, GrabMode, ModMask};
    use x11rb::rust_connection::RustConnection;

    use std::sync::OnceLock;

    use super::*;

    const TAKEN: &str = "Another app already uses that key. Try another one.";

    #[derive(Default)]
    pub struct Keys {
        /// Missing if there is no X11 to ask.
        manager: Mutex<Option<GlobalHotKeyManager>>,
        /// What is registered, besides Esc.
        registered: Mutex<Vec<(HotKey, Option<String>)>>,
        held: Mutex<Option<Held>>,
        escape: Mutex<Vec<HotKey>>,
        /// For the buttons of the mouse, which the manager doesn't know. With the window all others are in.
        mouse: OnceLock<(RustConnection, u32)>,
        buttons: Mutex<Vec<(Button, Option<String>)>>,
    }

    #[derive(PartialEq, Eq)]
    enum Held {
        /// By id.
        Keys(u32),
        /// By number.
        Button(u8),
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Button {
        number: u8,
        modifiers: u16,
    }

    /// Caps Lock and Num Lock count as modifiers, so a shortcut needs all of these variants.
    const LOCKS: [u16; 4] = [0, 1 << 1, 1 << 4, 1 << 1 | 1 << 4];
    const MODIFIERS: u16 = 1 | 1 << 2 | 1 << 3 | 1 << 6;

    impl Button {
        /// `None` if the shortcut has no mouse button.
        fn parse(keys: &str) -> Option<Self> {
            let mut button = Self { number: 0, modifiers: 0 };
            for part in keys.split('+') {
                match part {
                    "MouseMiddle" => button.number = 2,
                    "MouseX1" => button.number = 8,
                    "MouseX2" => button.number = 9,
                    "Shift" => button.modifiers |= 1,
                    "Ctrl" => button.modifiers |= 1 << 2,
                    "Alt" => button.modifiers |= 1 << 3,
                    "Super" => button.modifiers |= 1 << 6,
                    _ => return None,
                }
            }
            (button.number != 0).then_some(button)
        }
    }

    pub fn start(app: &App) {
        match GlobalHotKeyManager::new() {
            Ok(manager) => *lock(&app.keys.system.manager) = Some(manager),
            Err(error) => eprintln!("shortcuts: {error}"),
        }
        {
            let app = app.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |event| handle(&app, event)));
        }
        let Ok((connection, screen)) = x11rb::connect(None) else { return };
        let root = connection.setup().roots[screen].root;
        let app = app.clone();
        if app.keys.system.mouse.set((connection, root)).is_ok() {
            std::thread::spawn(move || {
                let Some((connection, _)) = app.keys.system.mouse.get() else {
                    return;
                };
                while let Ok(event) = connection.wait_for_event() {
                    handle_button(&app, &event);
                }
            });
        }
    }

    fn handle_button(app: &App, event: &Event) {
        let system = &app.keys.system;
        let mut held = lock(&system.held);
        match event {
            Event::ButtonPress(event) if held.is_none() => {
                let pressed = Button {
                    number: event.detail,
                    modifiers: u16::from(event.state) & MODIFIERS,
                };
                let found = lock(&system.buttons).iter().find(|(button, _)| *button == pressed).cloned();
                if let Some((_, language)) = found {
                    *held = Some(Held::Button(event.detail));
                    press(app, language);
                }
            }
            Event::ButtonRelease(event) if *held == Some(Held::Button(event.detail)) => {
                *held = None;
                release(app);
            }
            _ => {}
        }
    }

    fn grab(system: &Keys, button: Button) -> Result<(), String> {
        let (connection, root) = system.mouse.get().ok_or(UNUSABLE)?;
        for locks in LOCKS {
            let mask = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
            let (number, modifiers) = (ButtonIndex::from(button.number), ModMask::from(button.modifiers | locks));
            connection
                .grab_button(
                    false,
                    *root,
                    mask,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                    x11rb::NONE,
                    x11rb::NONE,
                    number,
                    modifiers,
                )
                .ok()
                .and_then(|answer| answer.check().ok())
                .ok_or(TAKEN)?;
        }
        Ok(())
    }

    fn let_go(system: &Keys, button: Button) {
        let Some((connection, root)) = system.mouse.get() else { return };
        for locks in LOCKS {
            let modifiers = ModMask::from(button.modifiers | locks);
            let _ = connection.ungrab_button(ButtonIndex::from(button.number), *root, modifiers);
        }
        let _ = connection.flush();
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
                    *held = Some(Held::Keys(event.id));
                    press(app, language);
                }
            }
            HotKeyState::Released if *held == Some(Held::Keys(event.id)) => {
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
            if let Some(button) = Button::parse(keys) {
                if lock(&system.buttons).iter().any(|(other, _)| *other == button) {
                    return Err(REPEATED.into());
                }
                // Also when it fails, for the variants that didn't.
                lock(&system.buttons).push((button, language.map(Into::into)));
                grab(system, button)?;
                continue;
            }
            let key = HotKey::from_str(keys).map_err(|_| UNUSABLE)?;
            if lock(&system.registered).iter().any(|(other, _)| *other == key) {
                return Err(REPEATED.into());
            }
            manager.register(key).map_err(|_| TAKEN)?;
            lock(&system.registered).push((key, language.map(Into::into)));
        }
        Ok(())
    }

    pub fn pause(app: &App) {
        let system = &app.keys.system;
        for (button, _) in std::mem::take(&mut *lock(&system.buttons)) {
            let_go(system, button);
        }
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
            held.extend(lock(&system.buttons).iter().map(|(button, _)| {
                let names = [
                    (1, Modifiers::SHIFT),
                    (1 << 2, Modifiers::CONTROL),
                    (1 << 3, Modifiers::ALT),
                    (1 << 6, Modifiers::SUPER),
                ];
                names
                    .iter()
                    .filter(|(bit, _)| button.modifiers & bit != 0)
                    .map(|(_, name)| *name)
                    .collect::<Modifiers>()
            }));
            held.push(Modifiers::empty());
            for modifiers in held {
                let key = HotKey::new(Some(modifiers), Code::Escape);
                if !lock(&system.escape).contains(&key) && manager.register(key).is_ok() {
                    lock(&system.escape).push(key);
                }
            }
        }
    }

    #[test]
    fn reads_mouse_buttons() {
        assert!(Button::parse("Shift+Alt+MouseX2") == Some(Button { number: 9, modifiers: 9 }));
        assert!(Button::parse("Ctrl+Space").is_none());
        assert!(Button::parse("Ctrl+Shift").is_none());
    }
}
