//! What the user chose, kept as JSON.

use std::path::Path;

use serde::{Deserialize, Serialize};
use yapadoo_core::languages::language;
use yapadoo_core::style::PostProcessing;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Whether the user went through the setup screens.
    pub set_up: bool,
    /// Language codes, in the order they were chosen. Empty until the first download finished.
    pub languages: Vec<String>,
    /// The one language to listen for. `None` detects which of `languages` is spoken.
    pub only: Option<String>,
    /// Names and terms to listen for.
    pub words: Vec<String>,
    /// Whether to keep the text of every dictation.
    pub keep_history: bool,
    pub levels: bool,
    /// Whether the phone vibrates when listening starts and stops.
    pub vibrate: bool,
    /// "system", "light" or "dark".
    pub look: String,
    /// Whether to look for a new version once a day, when the app is opened.
    pub check_updates: bool,
    /// How to tidy texts, and in which style for which app.
    pub post: PostProcessing,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            set_up: false,
            languages: Vec::new(),
            only: None,
            words: Vec::new(),
            keep_history: true,
            levels: true,
            vibrate: true,
            look: "system".into(),
            check_updates: true,
            post: PostProcessing::default(),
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
}
