//! What Yapadoo learned from the user's corrections, on this computer only.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use yapadoo_core::MOST_WORDS;
use yapadoo_core::learn::{self, Lesson};

use crate::settings::write_json;

pub struct Lessons {
    path: PathBuf,
    /// Oldest first.
    all: Mutex<Vec<Lesson>>,
}

impl Lessons {
    pub fn open(path: PathBuf) -> Self {
        let all = std::fs::read(&path)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Self {
            path,
            all: Mutex::new(all),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Lesson>> {
        self.all.lock().expect("no code panics while holding the lessons")
    }

    pub fn all(&self) -> Vec<Lesson> {
        self.lock().clone()
    }

    /// Returns what was learned from the corrected text. `others` are the other dictations in the same language.
    pub fn learn(&self, before: &str, after: &str, language: &str, others: &[&str]) -> Result<Vec<Lesson>, String> {
        let left = |heard: &str| others.iter().filter(|text| learn::contains(text, heard)).count();
        self.change(|lessons| learn::learn(lessons, before, after, language, left))
    }

    pub fn forget(&self, lesson: &Lesson) -> Result<(), String> {
        self.change(|lessons| lessons.retain(|other| other != lesson))
    }

    fn change<T>(&self, change: impl FnOnce(&mut Vec<Lesson>) -> T) -> Result<T, String> {
        let mut all = self.lock();
        let mut changed = all.clone();
        let result = change(&mut changed);
        if changed != *all {
            write_json(&self.path, &changed)?;
            *all = changed;
        }
        Ok(result)
    }
}

/// What to listen for in a language: the user's own words and the learned ones, newest first. Neither can crowd out
/// the other, because the recognizer only takes so many.
pub fn listen_for(own: &[String], lessons: &[Lesson], language: &str) -> Vec<String> {
    let mut learned: Vec<&String> = Vec::new();
    for lesson in lessons.iter().rev().filter(|lesson| lesson.language == language) {
        if !own.contains(&lesson.meant) && !learned.contains(&&lesson.meant) {
            learned.push(&lesson.meant);
        }
    }
    learned.truncate(MOST_WORDS.saturating_sub(own.len()).max(MOST_WORDS / 2));
    let room = MOST_WORDS - learned.len();
    own.iter().rev().take(room).chain(learned).cloned().collect()
}

/// With more words than the recognizer takes, the ones in `text` move to the end, where the newest are.
pub fn mark_used(own: &mut Vec<String>, text: &str) {
    if own.len() > MOST_WORDS {
        let (used, rest): (Vec<_>, Vec<_>) = own.drain(..).partition(|word| learn::contains(text, &learn::normal(word)));
        own.extend(rest.into_iter().chain(used));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(prefix: &str, count: usize) -> Vec<String> {
        (0..count).map(|i| format!("{prefix}{i}")).collect()
    }

    fn lessons(count: usize) -> Vec<Lesson> {
        words("learned", count)
            .into_iter()
            .map(|meant| Lesson {
                language: "en".into(),
                heard: format!("x{meant}"),
                meant,
                at_start: false,
                corrected: 1,
                left: 0,
            })
            .collect()
    }

    #[test]
    fn listens_for_the_newest_words_of_both_kinds() {
        let heard = listen_for(&words("own", 3), &lessons(2), "en");
        assert_eq!(heard, ["own2", "own1", "own0", "learned1", "learned0"]);
        assert_eq!(listen_for(&[], &lessons(2), "bn"), [""; 0]);

        let heard = listen_for(&words("own", 100), &lessons(100), "en");
        assert_eq!(heard.len(), MOST_WORDS);
        assert_eq!((heard[0].as_str(), heard[32].as_str()), ("own99", "learned99"));
        assert_eq!(listen_for(&words("own", 3), &lessons(100), "en").len(), MOST_WORDS);
    }

    #[test]
    fn a_used_word_counts_as_new() {
        let mut own = words("own", 100);
        mark_used(&mut own, "Ask Own5, please.");
        assert_eq!(own.len(), 100);
        assert_eq!(own[99], "own5");
        let mut few = words("own", 3);
        mark_used(&mut few, "own0");
        assert_eq!(few, words("own", 3));
    }

    #[test]
    fn remembers_and_forgets() {
        let path = std::env::temp_dir().join(format!("yapadoo-lessons-{}/learned.json", std::process::id()));
        let learned = Lessons::open(path.clone())
            .learn("The ship eats.", "The sheep eats.", "en", &["A ship sank."])
            .unwrap();
        assert!(!learned[0].replaces(), "ships exist too");
        let lessons = Lessons::open(path.clone());
        assert_eq!(lessons.all(), learned);
        lessons.forget(&learned[0]).unwrap();
        assert_eq!(Lessons::open(path.clone()).all(), []);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
