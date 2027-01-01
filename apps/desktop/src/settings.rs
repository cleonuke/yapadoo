//! What the user chose, kept as JSON in the app's config folder.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use yapadoo_core::languages::{code_for_locale, language};
use yapadoo_core::style::PostProcessing;
use yapadoo_store::write_json;

/// Keys that are easy to hold and that apps rarely use on their own. Linux can't listen for keys like that.
pub const DEFAULT_SHORTCUT: &str = if cfg!(target_os = "macos") {
    "AltRight"
} else if cfg!(windows) {
    "Ctrl+Super"
} else {
    "Ctrl+Shift+Space"
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Whether the user went through the setup screens.
    pub set_up: bool,
    /// Language codes, in the order they were chosen. Empty until the first download finished.
    pub languages: Vec<String>,
    /// The one language to listen for. `None` detects which of `languages` is spoken.
    pub only: Option<String>,
    pub shortcut: String,
    /// Does the same as `shortcut`.
    pub second_shortcut: Option<String>,
    /// Shortcuts that skip detection, by language code.
    pub language_shortcuts: BTreeMap<String, String>,
    /// Press once to start and again to stop, instead of holding.
    pub toggle: bool,
    /// Names and terms to listen for.
    pub words: Vec<String>,
    /// Whether to keep the text of every dictation.
    pub keep_history: bool,
    pub levels: bool,
    pub sounds: bool,
    /// Whether the icon is in the menu bar or taskbar.
    pub tray: bool,
    pub look: Look,
    /// How to tidy the text, and the style for each app.
    pub post: PostProcessing,
    /// Whether to look for a new version once a day.
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            set_up: false,
            languages: Vec::new(),
            only: None,
            shortcut: DEFAULT_SHORTCUT.into(),
            second_shortcut: None,
            language_shortcuts: BTreeMap::new(),
            toggle: false,
            words: Vec::new(),
            keep_history: true,
            levels: true,
            sounds: true,
            tray: true,
            look: Look::System,
            post: PostProcessing::default(),
            check_updates: true,
        }
    }
}

impl Settings {
    /// Falls back to the defaults if there is no readable file.
    pub fn load(path: &Path) -> Self {
        let mut settings: Self = std::fs::read(path)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        settings.languages.retain(|code| language(code).is_some());
        settings
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_json(path, self)
    }

    /// Changes the languages and forgets what was set for removed ones.
    pub fn set_languages(&mut self, codes: Vec<String>) {
        self.only = self.only.take().filter(|only| codes.contains(only));
        self.language_shortcuts.retain(|code, _| codes.contains(code));
        self.languages = codes;
    }
}

/// The languages this computer is set to, as our codes.
pub fn system_languages() -> Vec<&'static str> {
    let mut codes = Vec::new();
    for locale in sys_locale::get_locales() {
        if let Some(code) = code_for_locale(&locale).filter(|code| !codes.contains(code)) {
            codes.push(code);
        }
    }
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip_and_a_broken_file() {
        let folder = std::env::temp_dir().join(format!("yapadoo-settings-{}", std::process::id()));
        let path = folder.join("settings.json");
        let mut settings = Settings::default();
        settings.set_languages(vec!["en".into(), "bn".into()]);
        settings.language_shortcuts.insert("bn".into(), "Alt+B".into());
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
        std::fs::write(&path, "{").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn removing_a_language_forgets_what_was_set_for_it() {
        let mut settings = Settings::default();
        settings.set_languages(vec!["en".into(), "bn".into()]);
        settings.language_shortcuts.insert("bn".into(), "Alt+B".into());
        settings.only = Some("bn".into());
        settings.set_languages(vec!["en".into()]);
        assert!(settings.language_shortcuts.is_empty());
        assert_eq!(settings.only, None);
    }
}
