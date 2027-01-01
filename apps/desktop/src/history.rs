//! What the user has dictated and how much, on this computer only.
//!
//! The word counts are kept apart from the texts, so that levels survive turning the history off or deleting it.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use chrono::Local;
use serde::{Deserialize, Serialize};
use yapadoo_core::languages::language;
use yapadoo_core::learn::normal;
use yapadoo_core::progress::{count_words, level};

use crate::settings::{private, write_json};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Seconds since 1970, UTC.
    pub at: u64,
    pub language: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Totals {
    pub words: u64,
    pub dictations: u64,
    /// Words on each day, by local date such as "2026-12-31". Starts with the version that added it.
    pub days: BTreeMap<String, u64>,
}

pub struct History {
    /// One JSON entry per line, oldest first.
    entries: PathBuf,
    totals_path: PathBuf,
    /// Also held while the entries change.
    totals: Mutex<Totals>,
}

impl History {
    pub fn open(folder: &Path) -> Self {
        let totals_path = folder.join("totals.json");
        let totals = fs::read(&totals_path)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Self {
            entries: folder.join("history.jsonl"),
            totals_path,
            totals: Mutex::new(totals),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Totals> {
        self.totals.lock().expect("no code panics while holding the totals")
    }

    pub fn totals(&self) -> Totals {
        self.lock().clone()
    }

    /// Counts a dictation, and keeps its text if `keep` is set. Returns the new level if it was reached just now.
    pub fn add(&self, text: &str, language: &str, keep: bool) -> Result<Option<usize>, String> {
        let now = Local::now();
        let mut totals = self.lock();
        let before = level(totals.words);
        let words = count_words(text, language);
        totals.words += words;
        totals.dictations += 1;
        *totals.days.entry(now.date_naive().to_string()).or_default() += words;
        write_json(&self.totals_path, &*totals)?;
        if keep {
            let entry = Entry {
                at: now.timestamp().try_into().unwrap_or(0),
                language: language.into(),
                text: text.into(),
            };
            self.append(&entry)
                .map_err(|e| format!("The dictation couldn't be added to your history: {e}"))?;
        }
        let after = level(totals.words);
        Ok((after > before).then_some(after))
    }

    /// Takes back the latest dictation, because it is about to be replaced.
    pub fn take_back(&self, text: &str, language: &str) -> Result<(), String> {
        {
            let mut totals = self.lock();
            let words = count_words(text, language);
            totals.words = totals.words.saturating_sub(words);
            totals.dictations = totals.dictations.saturating_sub(1);
            if let Some(mut day) = totals.days.last_entry() {
                *day.get_mut() = day.get().saturating_sub(words);
            }
            write_json(&self.totals_path, &*totals)?;
        }
        self.change(|entries| {
            if entries.last().is_some_and(|last| last.text == text && last.language == language) {
                entries.pop();
            }
        })
    }

    fn append(&self, entry: &Entry) -> std::io::Result<()> {
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        private(&mut options);
        options.open(&self.entries)?.write_all(&line(entry)?)
    }

    /// Everything kept, oldest first. Lines that can't be read are skipped.
    pub fn entries(&self) -> Result<Vec<Entry>, String> {
        let _changing = self.lock();
        self.read()
    }

    fn read(&self) -> Result<Vec<Entry>, String> {
        match fs::read_to_string(&self.entries) {
            Ok(lines) => Ok(lines.lines().filter_map(|line| serde_json::from_str(line).ok()).collect()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(format!("Your history couldn't be read: {error}")),
        }
    }

    /// Deletes one text. The word count stays.
    pub fn remove(&self, entry: &Entry) -> Result<(), String> {
        self.change(|entries| {
            if let Some(place) = entries.iter().rposition(|e| e == entry) {
                entries.remove(place);
            }
        })
    }

    /// Undoes [`Self::remove`].
    pub fn restore(&self, entry: Entry) -> Result<(), String> {
        self.change(|entries| entries.insert(entries.partition_point(|e| e.at <= entry.at), entry))
    }

    /// Changes the text of an entry. The word count stays.
    pub fn correct(&self, entry: &Entry, text: &str) -> Result<(), String> {
        self.change(|entries| {
            if let Some(place) = entries.iter().rposition(|e| e == entry) {
                entries[place].text = text.into();
            }
        })
    }

    fn change(&self, change: impl FnOnce(&mut Vec<Entry>)) -> Result<(), String> {
        let _changing = self.lock();
        let mut entries = self.read()?;
        change(&mut entries);
        let write = || {
            let temporary = self.entries.with_extension("tmp");
            let mut options = OpenOptions::new();
            options.create(true).write(true).truncate(true);
            private(&mut options);
            let mut lines = Vec::new();
            for entry in &entries {
                lines.extend(line(entry)?);
            }
            options.open(&temporary)?.write_all(&lines)?;
            fs::rename(temporary, &self.entries)
        };
        write().map_err(|e| format!("Your history couldn't be changed: {e}"))
    }

    /// Deletes the texts. The word count stays.
    pub fn delete(&self) -> Result<(), String> {
        let _changing = self.lock();
        match fs::remove_file(&self.entries) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(format!("Your history couldn't be deleted: {error}")),
            _ => Ok(()),
        }
    }
}

/// Whether an entry contains `wanted`, in its text or its language's name.
pub fn matches(entry: &Entry, wanted: &str) -> bool {
    let wanted = normal(wanted.trim());
    let named = |l: &yapadoo_core::languages::Language| normal(l.name).contains(&wanted) || normal(l.native).contains(&wanted);
    normal(&entry.text).contains(&wanted) || language(&entry.language).is_some_and(named)
}

fn line(entry: &Entry) -> std::io::Result<Vec<u8>> {
    let mut line = serde_json::to_vec(entry)?;
    line.push(b'\n');
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("yapadoo-{name}-{}", std::process::id()))
    }

    #[test]
    fn keeps_counting_without_keeping_texts() {
        let folder = folder("history");
        let history = History::open(&folder);
        assert_eq!(history.entries().unwrap(), []);
        assert_eq!(history.add("Hello there.\nYou.", "en", true), Ok(None));
        assert_eq!(history.add("Not kept.", "en", false), Ok(None));
        assert_eq!(history.add(&"word ".repeat(95), "en", true), Ok(Some(1)));

        let history = History::open(&folder);
        let entries = history.entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].text, "Hello there.\nYou.");
        let totals = history.totals();
        assert_eq!((totals.words, totals.dictations), (100, 3));
        assert_eq!(totals.days.values().sum::<u64>(), 100);

        history.delete().unwrap();
        history.delete().unwrap();
        assert_eq!(history.entries().unwrap(), []);
        assert_eq!(History::open(&folder).totals(), totals);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn skips_a_damaged_line() {
        let folder = folder("damaged");
        let history = History::open(&folder);
        history.add("One.", "en", true).unwrap();
        fs::write(
            &history.entries,
            [fs::read(&history.entries).unwrap(), b"{\"at\":\n".to_vec()].concat(),
        )
        .unwrap();
        history.add("Two.", "en", true).unwrap();
        assert_eq!(history.entries().unwrap().len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_deleted_text_comes_back_in_its_place() {
        let folder = folder("undo");
        let history = History::open(&folder);
        for (at, text) in [(1, "One."), (2, "Two."), (3, "Three.")] {
            let entry = Entry {
                at,
                language: "en".into(),
                text: text.into(),
            };
            fs::create_dir_all(&folder).unwrap();
            history.append(&entry).unwrap();
        }
        let before = history.entries().unwrap();
        history.correct(&before[0], "First.").unwrap();
        assert_eq!(history.entries().unwrap()[0].text, "First.");
        history.correct(&history.entries().unwrap()[0], "One.").unwrap();
        history.remove(&before[1]).unwrap();
        assert_eq!(history.entries().unwrap().len(), 2);
        history.restore(before[1].clone()).unwrap();
        assert_eq!(history.entries().unwrap(), before);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_replaced_dictation_counts_once() {
        let folder = folder("replace");
        let history = History::open(&folder);
        history.add("One two.", "en", true).unwrap();
        history.add("Ami kal.", "en", true).unwrap();
        history.take_back("Ami kal.", "en").unwrap();
        let totals = history.totals();
        assert_eq!((totals.words, totals.dictations), (2, 1));
        assert_eq!(totals.days.values().sum::<u64>(), 2);
        assert_eq!(history.entries().unwrap().len(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn finds_text_however_it_is_typed() {
        let entry = Entry {
            at: 0,
            language: "bn".into(),
            text: "বিষ\u{9af}\u{9bc}টি নিয়ে কথা বলি।".into(),
        };
        for wanted in ["বিষ\u{9df}টি", " bangla", "বাংলা", ""] {
            assert!(matches(&entry, wanted), "{wanted}");
        }
        assert!(!matches(&entry, "Thursday"));
    }
}
