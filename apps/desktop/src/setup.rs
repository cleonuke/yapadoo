//! The three steps before the first dictation.

use slint::SharedString;
use yapadoo_core::languages::{LANGUAGES, Language};

use crate::ui::{Listening, Offered};
use crate::window::{Ui, at, bytes_left, downloading, fill, meanwhile, readable, shared_bytes_left};
use crate::{App, check_microphone, choose_languages, is_ready, local, request_microphone, settings};

/// Shown first in the list, after the ones this computer uses.
const COMMON: [&str; 16] = [
    "en", "bn", "ar", "zh-Hans", "fr", "de", "hi", "id", "ja", "ko", "pt", "es", "ta", "tr", "ur", "vi",
];

enum Download {
    /// Bytes, and how many there are.
    Running(u64, u64),
    Failed(String),
}

pub struct Setup {
    step: i32,
    /// Codes, in the order they were chosen.
    ticked: Vec<String>,
    /// In the order they are listed.
    languages: Vec<&'static Language>,
    /// The ones that match the search.
    shown: Vec<&'static Language>,
    search: String,
    download: Option<Download>,
    pub microphone_works: bool,
    microphone_error: String,
    pub practicing: Option<Listening>,
    pub practiced: bool,
}

impl Setup {
    pub fn new(app: &App) -> Self {
        let chosen = app.settings().languages.clone();
        let ticked = if chosen.is_empty() {
            settings::system_languages().into_iter().map(Into::into).collect()
        } else {
            chosen
        };
        let mut setup = Self {
            step: 1,
            ticked,
            languages: LANGUAGES.iter().collect(),
            shown: Vec::new(),
            search: String::new(),
            download: None,
            microphone_works: false,
            microphone_error: String::new(),
            practicing: None,
            practiced: false,
        };
        setup.sort();
        setup
    }

    /// Chosen languages first, then the common ones.
    fn sort(&mut self) {
        let ticked = &self.ticked;
        self.languages = LANGUAGES.iter().collect();
        self.languages.sort_by_key(|l| {
            let chosen = ticked.iter().position(|code| code == l.code);
            let common = COMMON.iter().position(|code| *code == l.code);
            (chosen.unwrap_or(usize::MAX), common.unwrap_or(usize::MAX))
        });
        self.find();
    }

    fn find(&mut self) {
        let wanted = self.search.trim().to_lowercase();
        let matches = |l: &&&Language| format!("{} {}", l.name, l.native).to_lowercase().contains(&wanted);
        self.shown = self.languages.iter().filter(matches).copied().collect();
    }

    pub fn downloaded(&mut self, done: u64, total: u64) {
        if let Some(Download::Running(..)) = self.download {
            self.download = Some(Download::Running(done, total));
        }
    }
}

impl Ui {
    pub fn fill_setup(&self) {
        let data = self.data();
        data.set_step(self.setup.step);
        self.fill_spoken();
        self.fill_download();
        let shortcut = self.app.settings().shortcut.clone();
        let keys = if shortcut.contains('+') { "keys" } else { "key" };
        data.set_microphone_why(format!("Hears you only while you hold the {keys}").into());
        data.set_microphone_error(self.setup.microphone_error.as_str().into());
        self.fill_keys();
        self.fill_practice();
    }

    fn fill_spoken(&self) {
        let ticked = &self.setup.ticked;
        let rows = self.setup.shown.iter().map(|l| Offered {
            name: l.native.into(),
            detail: if l.native == l.name { "".into() } else { l.name.into() },
            ticked: ticked.iter().any(|code| code == l.code),
        });
        fill(&self.models.spoken, rows.collect());
        let left = bytes_left(&self.app, ticked.iter().map(String::as_str)) + shared_bytes_left(&self.app);
        let data = self.data();
        data.set_spoken_none(self.setup.shown.is_empty());
        data.set_spoken_any(!ticked.is_empty());
        data.set_spoken_next(if left > 0 { "Download" } else { "Continue" }.into());
        let count = local::plural(ticked.len() as u64, "language");
        data.set_spoken_summary(if ticked.is_empty() {
            "Choose at least one".into()
        } else if left > 0 {
            format!("{count}, {} MB", local::megabytes(left)).into()
        } else {
            count.into()
        });
    }

    pub fn search_spoken(&mut self, text: SharedString) {
        self.setup.search = text.into();
        self.setup.find();
        self.fill_spoken();
    }

    pub fn tick_spoken(&mut self, i: i32, on: bool) {
        if let Some(l) = at(&self.setup.shown, i) {
            self.setup.ticked.retain(|code| code != l.code);
            if on {
                self.setup.ticked.push(l.code.into());
            }
        }
        self.fill_spoken();
    }

    pub fn go_to_step(&mut self, step: i32) {
        self.setup.step = step;
        if step == 1 {
            self.setup.search.clear();
            self.setup.sort();
        }
        self.refresh();
    }

    pub fn download(&mut self) {
        if self.setup.step == 1 {
            self.go_to_step(2);
        }
        // Going back and forth while it downloads changes nothing.
        if let Some(Download::Running(..)) = self.setup.download {
            return;
        }
        self.setup.download = Some(Download::Running(0, 0));
        self.fill_download();
        let (app, codes) = (self.app.clone(), self.setup.ticked.clone());
        meanwhile(
            move || (choose_languages(&app, &codes), codes),
            |ui, (result, codes)| {
                ui.setup.download = result.err().map(Download::Failed);
                // The choice changed while the last one was downloading.
                if ui.setup.download.is_none() && codes != ui.setup.ticked && !ui.setup.ticked.is_empty() {
                    ui.download();
                }
                ui.refresh();
            },
        );
    }

    pub fn fill_download(&self) {
        let (status, failed, part) = match &self.setup.download {
            None => ("Languages ready".into(), false, 1.0),
            Some(Download::Failed(error)) => (error.clone(), true, 0.0),
            Some(Download::Running(_, 0)) => ("Downloading languages".into(), false, 0.0),
            Some(Download::Running(done, total)) => {
                let status = downloading("Downloading languages", *done, *total);
                (status, false, *done as f32 / *total as f32)
            }
        };
        let data = self.data();
        data.set_download_status(status.into());
        data.set_download_failed(failed);
        data.set_download_part(part);
        self.fill_practice();
    }

    pub fn ask_microphone(&mut self) {
        if cfg!(target_os = "macos") {
            return request_microphone();
        }
        meanwhile(check_microphone, |ui, result| {
            ui.setup.microphone_works = result.is_ok();
            ui.setup.microphone_error = result.err().unwrap_or_default();
            ui.refresh();
        });
    }

    pub fn fill_practice(&self) {
        let settings = self.app.settings().clone();
        if settings.set_up {
            return;
        }
        let ready = self.setup.download.is_none() && is_ready(&self.app);
        let data = self.data();
        let (name, toggle) = (readable(&settings.shortcut, false), settings.toggle);
        data.set_practice_title(format!("{} {name} and talk", if toggle { "Press" } else { "Hold" }).into());
        data.set_practice_ready(ready);
        data.set_practiced(self.setup.practiced);
        data.set_practicing(match self.setup.practicing {
            None => -1,
            Some(Listening::Starting) => 0,
            Some(Listening::Listening) => 1,
            Some(Listening::Finishing) => 2,
        });
        data.set_practice_tip(if let Some(Download::Failed(error)) = &self.setup.download {
            error.as_str().into()
        } else if !ready {
            "Ready as soon as your languages finish downloading.".into()
        } else if !data.get_practice_text().is_empty() {
            "That works in any app. You can change the key in Settings.".into()
        } else if toggle {
            "Press again when you’re finished, and your words appear.".into()
        } else {
            "Let go when you’re finished, and your words appear.".into()
        });
    }

    pub fn finish_setup(&mut self) {
        self.change(|settings| settings.set_up = true);
    }
}
