//! The Keys pane: showing the keys that start a dictation, and choosing others.

use slint::winit_030::winit::event::{ElementState, KeyEvent};
use slint::winit_030::winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use yapadoo_core::languages::language;

use super::{Ui, at, fill};
use crate::ui::KeyRow;
use crate::{cased, keys, set_shortcut};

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

/// Waits for the user to press the new keys.
pub struct Recorder {
    /// The language they are for. `None` for the main ones.
    language: Option<String>,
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
        if matches!(code, KeyCode::CapsLock | KeyCode::Fn | KeyCode::FnLock) {
            return Answer::Wait;
        }
        let down = |name: &str| {
            self.down
                .iter()
                .any(|code| modifier_names(*code).is_some_and(|(group, _)| group == name))
        };
        let held: Vec<&str> = [
            ("Ctrl", self.held.control_key()),
            ("Alt", self.held.alt_key()),
            ("Shift", self.held.shift_key()),
            ("Super", self.held.super_key()),
        ]
        .into_iter()
        .filter(|(name, held)| *held || down(name))
        .map(|(name, _)| name)
        .collect();
        if held.is_empty() && code == KeyCode::Escape {
            return Answer::Stop;
        }
        if held.is_empty() && matches!(code, KeyCode::Backspace | KeyCode::Delete) {
            return Answer::Save(None);
        }
        self.together.clear();
        let name = format!("{code:?}");
        let is_function_key = name.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok());
        // A normal key, alone or with Shift, would be taken away from every app.
        if !is_function_key && held.iter().all(|name| *name == "Shift") {
            let add = if MAC { "Command, Option or Control" } else { "Ctrl or Alt" };
            return Answer::Wrong(format!("Add {add} to that key, or use a function key."));
        }
        Answer::Save(Some(held.into_iter().chain([name.as_str()]).collect::<Vec<_>>().join("+")))
    }

    /// Modifiers alone count once they come up without another key.
    fn release(&mut self, code: KeyCode) -> Answer {
        self.down.retain(|other| *other != code);
        let names: Vec<_> = std::mem::take(&mut self.together).into_iter().filter_map(modifier_names).collect();
        match names.as_slice() {
            [] => Answer::Wait,
            _ if cfg!(target_os = "linux") => Answer::Wrong("Add a letter, Space or a function key to that.".into()),
            [(_, name)] if name.ends_with("Right") && *name != "ShiftRight" => Answer::Save(Some((*name).into())),
            [_] => Answer::Wrong("You need that key for typing. Try the one on the right, or two keys together.".into()),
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
        let mut rows = vec![row("Talk".into(), Some(&settings.shortcut))];
        rows.extend(self.with_keys().iter().map(|code| {
            let name = language(code).map_or(code.as_str(), |l| l.native);
            row(format!("Talk in {name}"), settings.language_shortcuts.get(code))
        }));
        fill(&self.models.keys, rows);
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
            language: at(&languages, row - 1).cloned(),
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
        match answer {
            Answer::Wait => {}
            Answer::Stop => self.stop_recording(),
            Answer::Wrong(why) => {
                self.key_error = why;
                self.fill_keys();
            }
            Answer::Save(keys) => {
                let language = self.recorder.take().and_then(|recorder| recorder.language);
                self.key_error = set_shortcut(&self.app, language, keys).err().unwrap_or_default();
                self.fill_keys();
                self.fill_practice();
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(presses: &[KeyCode]) -> Option<String> {
        let mut recorder = Recorder {
            language: None,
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
        assert_eq!(record(&[KeyB]), None);
        assert_eq!(record(&[ShiftLeft, KeyB]), None);
        assert_eq!(record(&[AltLeft]), None);
    }

    #[test]
    #[cfg(not(target_os = "linux"))]
    fn records_modifiers_alone() {
        use KeyCode::{AltRight, ControlLeft, ShiftRight, SuperLeft};
        assert_eq!(record(&[AltRight]).as_deref(), Some("AltRight"));
        assert_eq!(record(&[ShiftRight]), None);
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
