//! What the user chose, kept as JSON in the app's config folder.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use yapadoo_core::languages::{LANGUAGES, language};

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

/// Replaces the file in one step, so that a crash can't leave half of it.
pub fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let write = || {
        std::fs::create_dir_all(path.parent().expect("the file is in a folder"))?;
        let temporary = path.with_extension("tmp");
        let mut options = OpenOptions::new();
        options.create(true).write(true).truncate(true);
        private(&mut options);
        options.open(&temporary)?.write_all(&serde_json::to_vec_pretty(value)?)?;
        std::fs::rename(temporary, path)
    };
    write().map_err(|e| format!("Yapadoo couldn't save to {}: {e}", path.display()))
}

/// Other people who use this computer can't read it.
pub fn private(_options: &mut OpenOptions) {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(_options, 0o600);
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

fn code_for_locale(locale: &str) -> Option<&'static str> {
    let mut parts = locale.split(['-', '_']);
    let tag = parts.next()?.to_lowercase();
    let traditional = parts.any(|p| ["Hant", "TW", "HK", "MO"].contains(&p));
    let wanted = match tag.as_str() {
        "zh" if traditional => "zh-Hant",
        "zh" => "zh-Hans",
        "nb" | "no" => "no-Bokmål",
        "nn" => "no-Nynorsk",
        "ckb" => "ku-Sorani",
        tag => tag,
    };
    let prefix = format!("{wanted}-");
    LANGUAGES
        .iter()
        .map(|l| l.code)
        .find(|code| *code == wanted || code.starts_with(&prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_system_locales() {
        for (locale, code) in [
            ("en-US", Some("en")),
            ("bn_BD", Some("bn")),
            ("zh-Hant-HK", Some("zh-Hant")),
            ("zh-CN", Some("zh-Hans")),
            ("nb-NO", Some("no-Bokmål")),
            ("uz", Some("uz-Cyrl")),
            ("C", None),
        ] {
            assert_eq!(code_for_locale(locale), code, "{locale}");
        }
    }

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
