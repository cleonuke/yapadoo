//! The Keys pane: showing the keys that start a dictation, and choosing others.

use slint::winit_030::winit::event::{ElementState, KeyEvent, MouseButton};
use slint::winit_030::winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use yapadoo_core::languages::language;

use super::{Ui, at, fill};
use crate::ui::KeyRow;
use crate::{Use, cased, keys, set_shortcut};

const MAC: bool = cfg!(target_os = "macos");

/// The name of a modifier as its glyph and its word.
fn modifier(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "Ctrl" | "Control" if MAC => ("⌃", "Control"),
        "Alt" if MAC => ("⌥", "Option"),
        "Shift" if MAC => ("⇧", "Shift"),
        "Super" | "Meta" if MAC => ("⌘", "Command"),
        "Ctrl" | "Control" => ("", "Ctrl"),
        "Alt" => ("", "Alt"),
        "Shift" => ("", "Shift"),
        "Super" | "Meta" if cfg!(windows) => ("", "Win"),
        "Super" | "Meta" => ("", "Super"),
        _ => return None,
    })
}

/// "AltRight" as "⌥ Right Option", "Ctrl+Super" as "Ctrl + Win". Without `glyphs`, for use in a sentence.
pub fn readable(keys: &str, glyphs: bool) -> String {
    let part = |part: &str| {
        for side in ["Left", "Right"] {
            if let Some((glyph, name)) = part.strip_suffix(side).and_then(modifier) {
                let glyph = if glyphs && !glyph.is_empty() {
                    format!("{glyph} ")
                } else {
                    String::new()
                };
                return format!("{glyph}{side} {name}");
            }
        }
        if let Some((glyph, name)) = modifier(part) {
            return if MAC && glyphs { glyph } else { name }.into();
        }
        match part {
            "MouseMiddle" => return "Mouse Middle".into(),
            "MouseX1" => return "Mouse Back".into(),
            "MouseX2" => return "Mouse Forward".into(),
            _ => {}
        }
        let bare = ["Key", "Digit", "Arrow"].iter().find_map(|prefix| part.strip_prefix(prefix));
        let mut spaced = String::new();
        for letter in bare.unwrap_or(part).chars() {
            if letter.is_uppercase() && spaced.ends_with(char::is_lowercase) {
                spaced.push(' ');
            }
            spaced.push(letter);
        }
        spaced
    };
    let parts: Vec<String> = keys.split('+').map(part).collect();
    parts.join(if MAC && glyphs { " " } else { " + " })
}

/// Whether other apps miss something that they would do with these keys by themselves.
fn is_taken_away(keys: &str) -> bool {
    let (modifiers, key) = keys.rsplit_once('+').unwrap_or(("", keys));
    let is_function_key = key.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok());
    let is_modifier = MODIFIERS.iter().any(|(_, group, name)| *group == key || *name == key);
    // See `hide` for Alt in keys.rs.
    let is_hidden = !is_modifier || (cfg!(windows) && key == "AltLeft");
    matches!(modifiers, "" | "Shift") && !is_function_key && is_hidden
}

/// Waits for the user to press the new keys.
pub struct Recorder {
    what: Use,
    row: i32,
    /// What the system says is held.
    pub held: ModifiersState,
    /// The modifiers that are down, and all that were down together.
    down: Vec<KeyCode>,
    together: Vec<KeyCode>,
}

enum Answer {
    Wait,
    Stop,
    /// `None` goes back to the default.
    Save(Option<String>),
    Wrong(String),
}

const MODIFIERS: [(KeyCode, &str, &str); 8] = [
    (KeyCode::ControlLeft, "Ctrl", "ControlLeft"),
    (KeyCode::ControlRight, "Ctrl", "ControlRight"),
    (KeyCode::AltLeft, "Alt", "AltLeft"),
    (KeyCode::AltRight, "Alt", "AltRight"),
    (KeyCode::ShiftLeft, "Shift", "ShiftLeft"),
    (KeyCode::ShiftRight, "Shift", "ShiftRight"),
    (KeyCode::SuperLeft, "Super", "MetaLeft"),
    (KeyCode::SuperRight, "Super", "MetaRight"),
];

/// The group and the exact name of a modifier.
fn modifier_names(code: KeyCode) -> Option<(&'static str, &'static str)> {
    let found = MODIFIERS.iter().find(|(modifier, ..)| *modifier == code);
    found.map(|(_, group, name)| (*group, *name))
}

impl Recorder {
    fn press(&mut self, code: KeyCode, is_alt_graph: bool) -> Answer {
        // AltGr on Windows also reports a left Ctrl that nobody pressed.
        if is_alt_graph {
            self.down = vec![KeyCode::AltRight];
            self.together = self.down.clone();
            return Answer::Wait;
        }
        if modifier_names(code).is_some() {
            if !self.down.contains(&code) {
                self.down.push(code);
            }
            self.together = self.down.clone();
            return Answer::Wait;
        }
        if matches!(code, KeyCode::Fn | KeyCode::FnLock) {
            return Answer::Wait;
        }
        // Elsewhere it only tells apps that it was turned on or off.
        if code == KeyCode::CapsLock && !cfg!(windows) {
            let system = if MAC { "macOS" } else { "Linux" };
            return Answer::Wrong(format!("{system} doesn’t let apps use Caps Lock. Try another key."));
        }
        let held = self.modifiers();
        if held.is_empty() && code == KeyCode::Escape {
            return Answer::Stop;
        }
        if held.is_empty() && matches!(code, KeyCode::Backspace | KeyCode::Delete) {
            return Answer::Save(None);
        }
        self.together.clear();
        let name = format!("{code:?}");
        if code == KeyCode::KeyV && held == [if MAC { "Super" } else { "Ctrl" }] {
            return Answer::Wrong("Yapadoo needs that one to paste your words. Try another one.".into());
        }
        Answer::Save(Some(held.into_iter().chain([name.as_str()]).collect::<Vec<_>>().join("+")))
    }

    /// The modifiers that are held, by group.
    fn modifiers(&self) -> Vec<&'static str> {
        let down = |name: &str| {
            self.down
                .iter()
                .any(|code| modifier_names(*code).is_some_and(|(group, _)| group == name))
        };
        [
            ("Ctrl", self.held.control_key()),
            ("Alt", self.held.alt_key()),
            ("Shift", self.held.shift_key()),
            ("Super", self.held.super_key()),
        ]
        .into_iter()
        .filter(|(name, held)| *held || down(name))
        .map(|(name, _)| name)
        .collect()
    }

    fn click(&mut self, button: MouseButton) -> Answer {
        let name = match button {
            MouseButton::Middle => "MouseMiddle",
            MouseButton::Back => "MouseX1",
            MouseButton::Forward => "MouseX2",
            _ => return Answer::Wrong("Yapadoo can’t use that mouse button. Try another one.".into()),
        };
        self.together.clear();
        Answer::Save(Some(self.modifiers().into_iter().chain([name]).collect::<Vec<_>>().join("+")))
    }

    /// Modifiers alone count once they come up without another key.
    fn release(&mut self, code: KeyCode) -> Answer {
        self.down.retain(|other| *other != code);
        let names: Vec<_> = std::mem::take(&mut self.together).into_iter().filter_map(modifier_names).collect();
        match names.as_slice() {
            [] => Answer::Wait,
            _ if cfg!(target_os = "linux") => Answer::Wrong("Add a letter, Space or a function key to that.".into()),
            [(_, name)] => Answer::Save(Some((*name).into())),
            several => {
                let mut groups: Vec<&str> = several.iter().map(|(group, _)| *group).collect();
                groups.dedup();
                Answer::Save(Some(groups.join("+")))
            }
        }
    }
}

impl Ui {
    /// The languages that have a row for their own key.
    fn with_keys(&self) -> Vec<String> {
        let languages = self.app.settings().languages.clone();
        if languages.len() > 1 { languages } else { Vec::new() }
    }

    pub fn fill_keys(&self) {
        let settings = self.app.settings().clone();
        let data = self.data();
        data.set_toggle(settings.toggle);
        let row = |title: String, keys: Option<&String>| KeyRow {
            keys: keys.map_or_else(|| cased("Set Key"), |keys| readable(keys, true)).into(),
            label: format!("{title}, {}", keys.map_or("no key set".into(), |keys| readable(keys, false))).into(),
            title: title.into(),
        };
        let mut rows = vec![
            row("Talk".into(), Some(&settings.shortcut)),
            row("Another key to talk".into(), settings.second_shortcut.as_ref()),
        ];
        rows.extend(self.with_keys().iter().map(|code| {
            let name = language(code).map_or(code.as_str(), |l| l.native);
            row(format!("Talk in {name}"), settings.language_shortcuts.get(code))
        }));
        fill(&self.models.keys, rows);
        let all = [Some(&settings.shortcut), settings.second_shortcut.as_ref()];
        let all = all.into_iter().flatten().chain(settings.language_shortcuts.values());
        let taken: Vec<_> = all.filter(|keys| is_taken_away(keys)).map(|keys| readable(keys, false)).collect();
        let sentence = match taken.as_slice() {
            [] => String::new(),
            [only] => only.clone(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
        };
        data.set_taken_keys(sentence.into());
        data.set_recording(self.recorder.as_ref().map_or(-1, |recorder| recorder.row));
        let broken = self.app.keys.error.lock().expect("no code panics while holding this").clone();
        let error = Some(&self.key_error).filter(|error| !error.is_empty()).cloned().or(broken);
        data.set_key_error(error.unwrap_or_default().into());
    }

    /// Starts waiting for the keys of a row, or stops if it already does.
    pub(super) fn record_key(&mut self, row: i32) {
        if self.recorder.is_some() {
            return self.stop_recording();
        }
        let languages = self.with_keys();
        keys::pause(&self.app);
        self.key_error.clear();
        self.recorder = Some(Recorder {
            what: match row {
                0 => Use::Talk,
                1 => Use::AlsoTalk,
                row => match at(&languages, row - 2) {
                    Some(code) => Use::Language(code.clone()),
                    None => return,
                },
            },
            row,
            held: ModifiersState::empty(),
            down: Vec::new(),
            together: Vec::new(),
        });
        self.fill_keys();
    }

    pub(super) fn stop_recording(&mut self) {
        if self.recorder.take().is_some() {
            let settings = self.app.settings().clone();
            let _ = keys::apply(&self.app, &settings);
            self.fill_keys();
            self.fill_practice();
        }
    }

    /// Returns whether the event was for the new keys.
    pub(super) fn record_event(&mut self, event: &KeyEvent) -> bool {
        let Some(recorder) = &mut self.recorder else { return false };
        let PhysicalKey::Code(code) = event.physical_key else { return true };
        if event.repeat {
            return true;
        }
        let answer = match event.state {
            ElementState::Pressed => recorder.press(code, event.logical_key == Key::Named(NamedKey::AltGraph)),
            ElementState::Released => recorder.release(code),
        };
        self.take(answer);
        true
    }

    /// The same for a button of the mouse. The left and right ones keep working as they do.
    pub(super) fn record_click(&mut self, button: MouseButton, state: ElementState) -> bool {
        let Some(recorder) = &mut self.recorder else { return false };
        if matches!(button, MouseButton::Left | MouseButton::Right) {
            return false;
        }
        if state == ElementState::Pressed {
            let answer = recorder.click(button);
            self.take(answer);
        }
        true
    }

    fn take(&mut self, answer: Answer) {
        match answer {
            Answer::Wait => {}
            Answer::Stop => self.stop_recording(),
            Answer::Wrong(why) => {
                self.key_error = why;
                self.fill_keys();
            }
            Answer::Save(keys) => {
                let Some(recorder) = self.recorder.take() else { return };
                self.key_error = set_shortcut(&self.app, recorder.what, keys).err().unwrap_or_default();
                self.fill_keys();
                self.fill_practice();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(presses: &[KeyCode]) -> Option<String> {
        let mut recorder = Recorder {
            what: Use::Talk,
            row: 0,
            held: ModifiersState::empty(),
            down: Vec::new(),
            together: Vec::new(),
        };
        let pressed = presses.iter().map(|code| recorder.press(*code, false)).last();
        if let Some(Answer::Save(keys)) = pressed {
            return keys;
        }
        match recorder.release(*presses.last()?) {
            Answer::Save(keys) => keys,
            _ => None,
        }
    }

    #[test]
    fn records_combinations() {
        use KeyCode::{AltLeft, ControlLeft, F5, KeyB, ShiftLeft};
        assert_eq!(record(&[ControlLeft, ShiftLeft, KeyB]).as_deref(), Some("Ctrl+Shift+KeyB"));
        assert_eq!(record(&[F5]).as_deref(), Some("F5"));
        assert_eq!(record(&[KeyB]).as_deref(), Some("KeyB"));
        assert_eq!(record(&[ShiftLeft, KeyB]).as_deref(), Some("Shift+KeyB"));
        assert_eq!(record(&[if MAC { KeyCode::SuperLeft } else { ControlLeft }, KeyCode::KeyV]), None);
        assert_eq!(record(&[KeyCode::Escape]), None);
        assert_eq!(record(&[KeyCode::CapsLock]).is_some(), cfg!(windows));
        if cfg!(target_os = "linux") {
            assert_eq!(record(&[AltLeft]), None);
        }
    }

    #[test]
    fn knows_what_other_apps_miss() {
        for keys in ["KeyB", "Shift+KeyB", "Space", "MouseX1", "CapsLock"] {
            assert!(is_taken_away(keys), "{keys}");
        }
        for keys in [
            "AltRight",
            "ControlLeft",
            "Ctrl+Super",
            "Shift+Ctrl",
            "F5",
            "Ctrl+MouseX1",
            "Ctrl+Shift+Space",
        ] {
            assert!(!is_taken_away(keys), "{keys}");
        }
    }

    #[test]
    fn records_mouse_buttons() {
        let mut recorder = Recorder {
            what: Use::AlsoTalk,
            row: 1,
            held: ModifiersState::SHIFT,
            down: Vec::new(),
            together: Vec::new(),
        };
        assert!(matches!(recorder.click(MouseButton::Back), Answer::Save(Some(keys)) if keys == "Shift+MouseX1"));
        assert!(matches!(recorder.click(MouseButton::Other(12)), Answer::Wrong(_)));
    }

    #[test]
    #[cfg(not(target_os = "linux"))]
    fn records_modifiers_alone() {
        use KeyCode::{AltRight, ControlLeft, ShiftRight, SuperLeft};
        assert_eq!(record(&[AltRight]).as_deref(), Some("AltRight"));
        assert_eq!(record(&[ShiftRight]).as_deref(), Some("ShiftRight"));
        assert_eq!(record(&[ControlLeft]).as_deref(), Some("ControlLeft"));
        assert_eq!(record(&[ControlLeft, SuperLeft]).as_deref(), Some("Ctrl+Super"));
    }

    #[test]
    fn writes_keys_the_way_people_do() {
        if MAC {
            assert_eq!(readable("AltRight", true), "⌥ Right Option");
            assert_eq!(readable("Super+Shift+KeyD", true), "⌘ ⇧ D");
        } else {
            assert_eq!(readable("AltRight", true), "Right Alt");
            assert_eq!(readable("Ctrl+Shift+Space", true), "Ctrl + Shift + Space");
            assert_eq!(readable("Ctrl+ArrowUp", false), "Ctrl + Up");
            assert_eq!(readable("Alt+BracketLeft", false), "Alt + Bracket Left");
        }
    }
}
