//! The dictations on Home, and the History pane in Settings.

use std::time::Duration;

use chrono::Local;
use slint::{ComponentHandle as _, SharedString, Timer, TimerMode};

use super::{Ui, at, fill, now};
use crate::ui::{Dialog, Dictation};
use crate::{correct_entry, insert, local};
use yapadoo_store::history::{self, Entry};

const PAGE: usize = 50;

#[derive(Default)]
pub struct Past {
    /// How many pages more than one are shown.
    more: usize,
    shown: Vec<Entry>,
    /// The entry that was just deleted.
    deleted: Option<Entry>,
    copied: Option<Entry>,
    editing: Option<Entry>,
    /// What just happened.
    news: String,
    /// Forgets the news after a while.
    fade: Timer,
}

impl Ui {
    pub(super) fn leave_history(&mut self) {
        self.past = Past::default();
        self.data().set_search("".into());
        self.data().set_edit_error("".into());
    }

    pub(super) fn fill_history(&mut self) {
        let mut entries = self.app.history.entries().unwrap_or_default();
        let total = entries.len();
        let data = self.main.global::<crate::ui::Data>();
        let search: SharedString = data.get_search();
        entries.retain(|entry| history::matches(entry, &search));
        let found = entries.len();
        let shown: Vec<Entry> = entries.into_iter().rev().take(PAGE * (self.past.more + 1)).collect();

        let today = Local::now().date_naive();
        let mut last = None;
        let rows = shown.iter().enumerate().map(|(i, entry)| {
            let at = i64::try_from(entry.at).unwrap_or(0);
            let day = local::day(at);
            let heading = if last.replace(day) == Some(day) {
                String::new()
            } else {
                local::day_name(day, today)
            };
            Dictation {
                day: heading.into(),
                last: shown
                    .get(i + 1)
                    .is_none_or(|next| local::day(i64::try_from(next.at).unwrap_or(0)) != day),
                text: entry.text.as_str().into(),
                detail: format!("{}, {}", local::time(at), Self::entry_language(entry)).into(),
                editing: self.past.editing.as_ref() == Some(entry),
                copied: self.past.copied.as_ref() == Some(entry),
            }
        });
        fill(&self.models.dictations, rows.collect());
        let searching = !search.trim().is_empty();
        let deleted = self.past.deleted.is_some();
        // While someone searches, the box has to stay.
        data.set_any_history(total > 0 || searching);
        data.set_more_history(found > shown.len());
        data.set_deleted(deleted);
        data.set_found(match (searching, found) {
            (false, _) => "".into(),
            (true, 0) => "No dictations match your search.".into(),
            (true, _) => format!("{} found", local::number(found as u64)).into(),
        });
        data.set_news(if deleted {
            "Deleted".into()
        } else {
            self.past.news.as_str().into()
        });
        self.past.shown = shown;
    }

    /// Shows the news, for long enough to read it or to change one's mind.
    fn tell(&mut self) {
        let long = if self.past.deleted.is_some() { 8 } else { 4 };
        self.past.fade.start(TimerMode::SingleShot, Duration::from_secs(long), || {
            now(|ui| {
                ui.past.deleted = None;
                ui.past.news.clear();
                ui.fill_history();
            });
        });
        self.fill_history();
    }

    pub(super) fn search(&mut self) {
        self.past.more = 0;
        self.past.deleted = None;
        self.past.news.clear();
        self.fill_history();
    }

    pub(super) fn show_more(&mut self) {
        self.past.more += 1;
        self.fill_history();
    }

    pub(super) fn copy_entry(&mut self, i: i32) {
        let Some(entry) = at(&self.past.shown, i).cloned() else { return };
        if insert::copy_for_user(&self.app, &entry.text).is_err() {
            return;
        }
        self.past.copied = Some(entry.clone());
        self.fill_history();
        Timer::single_shot(Duration::from_millis(1500), move || {
            now(|ui| {
                if ui.past.copied.as_ref() == Some(&entry) {
                    ui.past.copied = None;
                    ui.refresh();
                }
            });
        });
    }

    pub(super) fn edit_entry(&mut self, i: i32) {
        let Some(entry) = at(&self.past.shown, i).cloned() else { return };
        self.data().set_edited_text(entry.text.as_str().into());
        self.data().set_edit_error("".into());
        self.past.editing = Some(entry);
        self.past.deleted = None;
        self.past.news.clear();
        self.fill_history();
    }

    pub(super) fn cancel_edit(&mut self) {
        self.past.editing = None;
        self.fill_history();
    }

    pub(super) fn save_edit(&mut self) {
        let text = self.data().get_edited_text().trim().to_string();
        let Some(entry) = self.past.editing.clone().filter(|_| !text.is_empty()) else {
            return;
        };
        if text != entry.text {
            match correct_entry(&self.app, &entry, text) {
                Ok(learned) if learned.is_empty() => self.past.news = "Corrected".into(),
                Ok(learned) => self.past.news = format!("Learned {}", learned.join(", ")),
                Err(error) => return self.data().set_edit_error(error.into()),
            }
        }
        self.past.editing = None;
        self.tell();
    }

    pub(super) fn delete_entry(&mut self, i: i32) {
        let Some(entry) = at(&self.past.shown, i).cloned() else { return };
        if let Err(error) = self.app.history.remove(&entry) {
            self.past.news = error;
        } else {
            self.past.deleted = Some(entry);
            self.past.news.clear();
        }
        self.tell();
    }

    pub(super) fn undo_delete(&mut self) {
        if let Some(entry) = self.past.deleted.take() {
            self.past.news = self.app.history.restore(entry).err().unwrap_or_default();
        }
        self.tell();
    }

    pub(super) fn clear_history(&mut self) {
        let result = self.app.history.delete();
        self.leave_history();
        self.past.news = result.err().unwrap_or_default();
        self.refresh();
    }

    pub(super) fn keep_history(&mut self, on: bool) {
        let empty = self.app.history.entries().is_ok_and(|entries| entries.is_empty());
        if on || empty || !self.app.settings().set_up {
            self.change(|settings| settings.keep_history = on);
        } else {
            self.data().set_dialog(Dialog::TurnOff);
        }
    }

    pub(super) fn turn_off_history(&mut self, wipe: bool) {
        if wipe {
            self.clear_history();
        }
        self.change(|settings| settings.keep_history = false);
    }
}
