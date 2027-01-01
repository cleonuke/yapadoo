//! The Languages pane, and the dialog that adds more.

use std::collections::BTreeMap;

use slint::SharedString;
use yapadoo_core::languages::{LANGUAGES, Language, downloads, language};

use super::{Ui, at, fill, meanwhile};
use crate::ui::{Chosen, Offered};
use crate::{App, cased, choose_languages, delete_unused_models, local};

#[derive(Default)]
pub struct Languages {
    /// The languages before the last removal, and the name of what was removed.
    removed: Option<(Vec<String>, &'static str)>,
    adding: Option<Adding>,
    offered: Vec<&'static Language>,
    ticked: Vec<&'static str>,
}

struct Adding {
    codes: Vec<String>,
    done: u64,
    total: u64,
    error: Option<String>,
}

impl Languages {
    pub fn downloaded(&mut self, done: u64, total: u64) {
        if let Some(adding) = &mut self.adding {
            (adding.done, adding.total) = (done, total);
        }
    }
}

/// Bytes that are still to be downloaded for these languages. Some share a file.
pub fn bytes_left<'a>(app: &App, codes: impl IntoIterator<Item = &'a str>) -> u64 {
    let packs: BTreeMap<&str, u64> = codes
        .into_iter()
        .filter_map(language)
        .map(|l| (l.pack, l.pack().gz_bytes * u64::from(!app.models.join(l.pack().file()).exists())))
        .collect();
    packs.values().sum()
}

/// The same for the files that every language needs.
pub fn shared_bytes_left(app: &App) -> u64 {
    let missing = downloads(&[]).into_iter().filter(|d| !app.models.join(&d.file).exists());
    missing.map(|d| d.gz_bytes).sum()
}

/// How far a download is.
pub fn downloading(what: &str, done: u64, total: u64) -> String {
    format!("{what}, {} of {} MB", done / 1_000_000, local::megabytes(total))
}

impl Ui {
    pub(super) fn leave_languages(&mut self) {
        if self.languages.removed.take().is_some() {
            delete_unused_models(&self.app);
        }
    }

    pub(super) fn fill_languages(&self) {
        let settings = self.app.settings().clone();
        let data = self.data();
        let rows = settings.languages.iter().filter_map(|code| language(code)).map(|l| {
            let size = format!("{} MB", local::megabytes(l.pack().gz_bytes));
            Chosen {
                name: l.native.into(),
                detail: if l.native == l.name {
                    size.into()
                } else {
                    format!("{}, {size}", l.name).into()
                },
                english: l.name.into(),
            }
        });
        fill(&self.models.languages, rows.collect());
        let adding = self.languages.adding.as_ref();
        let names = adding.map(|adding| {
            let names = adding.codes.iter().filter_map(|code| language(code)).map(|l| l.native);
            names.collect::<Vec<_>>().join(", ")
        });
        data.set_adding(names.unwrap_or_default().into());
        data.set_adding_failed(adding.is_some_and(|adding| adding.error.is_some()));
        data.set_adding_status(adding.map_or_else(SharedString::default, |adding| match &adding.error {
            Some(error) => error.as_str().into(),
            None if adding.total == 0 => "Downloading…".into(),
            None => downloading("Downloading", adding.done, adding.total).into(),
        }));
        let one = settings.languages.len() < 2;
        data.set_detect(!one && settings.only.is_none());
        data.set_detect_note(match &settings.only {
            _ if one => "Needs two or more languages".into(),
            None => "Best with two seconds of speech or more".into(),
            Some(only) => {
                let name = language(only).map_or(only.as_str(), |l| l.native);
                format!("Only listening for {name}. The Yapadoo menu can change that.").into()
            }
        });
        data.set_removed(self.languages.removed.as_ref().map_or("", |(_, name)| name).into());
    }

    fn choose(&mut self, codes: Vec<String>, then: impl FnOnce(&mut Ui, Result<(), String>) + Send + 'static) {
        let app = self.app.clone();
        meanwhile(
            move || choose_languages(&app, &codes),
            |ui, result| {
                then(ui, result);
                ui.refresh();
            },
        );
    }

    fn add(&mut self, codes: Vec<String>) {
        let mut all = self.app.settings().languages.clone();
        all.extend(codes.iter().filter(|code| !all.contains(code)).cloned().collect::<Vec<_>>());
        self.languages.adding = Some(Adding {
            codes,
            done: 0,
            total: 0,
            error: None,
        });
        self.refresh();
        self.choose(all, |ui, result| match (result, &mut ui.languages.adding) {
            (Err(error), Some(adding)) => adding.error = Some(error),
            _ => ui.languages.adding = None,
        });
    }

    pub(super) fn try_again(&mut self) {
        if let Some(adding) = self.languages.adding.take() {
            self.add(adding.codes);
        }
    }

    pub(super) fn remove_language(&mut self, i: i32) {
        let before = self.app.settings().languages.clone();
        let Some(removed) = at(&before, i).and_then(|code| language(code)) else {
            return;
        };
        let left = before.iter().filter(|code| *code != removed.code).cloned().collect();
        self.choose(left, |ui, result| {
            if result.is_ok() {
                ui.languages.removed = Some((before, removed.name));
            }
        });
    }

    pub(super) fn undo_remove(&mut self) {
        if let Some((before, _)) = self.languages.removed.take() {
            self.choose(before, |_, _| {});
        }
    }

    pub(super) fn set_detect(&mut self, on: bool) {
        self.change(|settings| settings.only = settings.languages.first().filter(|_| !on).cloned());
    }

    pub(super) fn offer_languages(&mut self) {
        self.leave_languages();
        let chosen = self.app.settings().languages.clone();
        self.languages.offered = LANGUAGES.iter().filter(|l| chosen.iter().all(|code| code != l.code)).collect();
        self.languages.ticked.clear();
        self.fill_offered();
    }

    pub(super) fn tick_offered(&mut self, i: i32, on: bool) {
        if let Some(l) = at(&self.languages.offered, i) {
            let ticked = &mut self.languages.ticked;
            ticked.retain(|code| *code != l.code);
            if on {
                ticked.push(l.code);
            }
        }
        self.fill_offered();
    }

    fn fill_offered(&self) {
        let ticked = &self.languages.ticked;
        let rows = self.languages.offered.iter().map(|l| {
            let left = bytes_left(&self.app, [l.code]);
            let name = (l.native != l.name).then(|| l.name.to_string());
            let size = (left > 0).then(|| format!("{} MB", local::megabytes(left)));
            Offered {
                name: l.native.into(),
                detail: name.into_iter().chain(size).collect::<Vec<_>>().join(", ").into(),
                ticked: ticked.contains(&l.code),
            }
        });
        fill(&self.models.offered, rows.collect());
        let left = bytes_left(&self.app, ticked.iter().copied());
        let data = self.data();
        data.set_can_add(!ticked.is_empty());
        data.set_add_label(if left > 0 {
            format!("Download {} MB", local::megabytes(left)).into()
        } else if ticked.is_empty() {
            "Download".into()
        } else {
            cased("Add").into()
        });
    }

    pub(super) fn add_languages(&mut self) {
        let codes = self.languages.ticked.iter().map(ToString::to_string).collect();
        self.add(codes);
    }
}
