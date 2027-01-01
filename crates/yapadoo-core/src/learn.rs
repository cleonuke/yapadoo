//! Learns from the user's corrections: what was heard, and what they meant.

use serde::{Deserialize, Serialize};

use crate::progress::{has_spaces, is_common};

/// Longest mistake to learn, in words on either side. More than that is someone rewriting their text.
const LONGEST: usize = 3;
/// Letters a word needs. Shorter ones are too easy to confuse with something else.
const SHORTEST: usize = 3;

/// A mistake the user corrected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lesson {
    pub language: String,
    /// In the form [`normal`] gives, with single spaces.
    pub heard: String,
    /// As the user wrote it.
    pub meant: String,
    /// Whether it was corrected at the start of a sentence, where a capital letter says nothing about the word.
    #[serde(default)]
    pub at_start: bool,
    /// How often it was corrected.
    pub corrected: usize,
    /// In how many other dictations `heard` was left as it was, so it may be right.
    pub left: usize,
}

impl Lesson {
    /// Whether to replace the words when they are heard again. If not, `meant` is still listened for.
    pub fn replaces(&self) -> bool {
        self.corrected > self.left
    }
}

/// Whether texts in both languages may have words of the other. English and Bangla can take turns in one dictation,
/// which is then saved under one of them.
pub fn mix(a: &str, b: &str) -> bool {
    a == b || (TAKE_TURNS.contains(&a) && TAKE_TURNS.contains(&b))
}

const TAKE_TURNS: [&str; 2] = ["en", "bn"];

/// The language of some words in a text that is saved under `language`.
fn language_of<'a>(words: &str, language: &'a str) -> &'a str {
    match TAKE_TURNS.contains(&language) {
        true if words.chars().any(is_bangla) => "bn",
        true => "en",
        false => language,
    }
}

fn is_bangla(c: char) -> bool {
    ('\u{980}'..='\u{9ff}').contains(&c)
}

/// Learns from one corrected text. Lessons are kept oldest first. `left` tells in how many other dictations the
/// words it gets were heard and not corrected. Returns what was learned.
pub fn learn(lessons: &mut Vec<Lesson>, before: &str, after: &str, language: &str, left: impl Fn(&str) -> usize) -> Vec<Lesson> {
    let mut learned = Vec::new();
    for (heard, meant, at_start) in corrections(before, after, language) {
        let same = |lesson: &Lesson, heard: &str| mix(&lesson.language, language) && lesson.heard == heard;
        // Yapadoo replaced something that was right. Don't learn the opposite as well.
        let wrong = |lesson: &Lesson| same(lesson, &normal(&meant)) && normal(&lesson.meant) == heard;
        if lessons.iter().any(wrong) {
            lessons.retain(|lesson| !wrong(lesson));
            continue;
        }
        let corrected = lessons
            .iter()
            .find(|lesson| same(lesson, &heard) && normal(&lesson.meant) == normal(&meant))
            .map_or(1, |lesson| lesson.corrected + 1);
        lessons.retain(|lesson| !same(lesson, &heard));
        let lesson = Lesson {
            language: language_of(&heard, language).into(),
            left: left(&heard),
            heard,
            meant,
            at_start,
            corrected,
        };
        lessons.push(lesson.clone());
        learned.push(lesson);
    }
    learned
}

/// Replaces known mistakes.
pub fn apply(lessons: &[Lesson], text: &str, language: &str) -> String {
    let lessons: Vec<(&Lesson, Vec<&str>)> = lessons
        .iter()
        .filter(|lesson| mix(&lesson.language, language) && lesson.replaces())
        .map(|lesson| (lesson, lesson.heard.split(' ').collect()))
        .collect();
    let words = words(text);
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut i) = (0, 0);
    while i < words.len() {
        let found = lessons
            .iter()
            .filter(|(_, heard)| matches(text, &words[i..], heard))
            .max_by_key(|(_, heard)| heard.len());
        let Some((lesson, heard)) = found else {
            i += 1;
            continue;
        };
        let last = &words[i + heard.len() - 1];
        out.push_str(&text[copied..words[i].from]);
        let original = &text[words[i].from..last.to];
        if words[i].starts_sentence || (lesson.at_start && starts_uppercase(original)) {
            out.push_str(&with_first(&lesson.meant, char::to_uppercase));
        } else if lesson.at_start {
            out.push_str(&with_first(&lesson.meant, char::to_lowercase));
        } else {
            out.push_str(&lesson.meant);
        }
        copied = last.to;
        i += heard.len();
    }
    out.push_str(&text[copied..]);
    out
}

/// Whether `text` contains the words `heard`, in the form [`normal`] gives.
pub fn contains(text: &str, heard: &str) -> bool {
    let heard: Vec<&str> = heard.split(' ').collect();
    let words = words(text);
    (0..words.len()).any(|i| matches(text, &words[i..], &heard))
}

/// How words are compared: case and different ways to type the same letter don't matter.
pub fn normal(text: &str) -> String {
    text.to_lowercase()
        .replace('’', "'")
        // Some Bangla letters can be typed as one character or two.
        .replace('\u{9df}', "\u{9af}\u{9bc}")
        .replace('\u{9dc}', "\u{9a1}\u{9bc}")
        .replace('\u{9dd}', "\u{9a2}\u{9bc}")
}

/// A word without the punctuation around it.
struct Word {
    from: usize,
    to: usize,
    normal: String,
    starts_sentence: bool,
}

fn words(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut starts_sentence = true;
    for part in text.split_whitespace() {
        // Both are parts of the same string.
        let start = part.as_ptr() as usize - text.as_ptr() as usize;
        let word = part.trim_matches(is_punctuation);
        if !word.is_empty() {
            let from = word.as_ptr() as usize - text.as_ptr() as usize;
            words.push(Word {
                from,
                to: from + word.len(),
                normal: normal(word),
                starts_sentence: starts_sentence || text[..start].ends_with('\n'),
            });
            starts_sentence = false;
        }
        starts_sentence |= part.contains(['.', '?', '!', '…', '।', '؟']) && part.trim_end_matches(is_punctuation).len() < part.len();
    }
    words
}

fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(c, '।' | '॥' | '«' | '»' | '¿' | '¡' | '،' | '؛' | '؟')
        // Dashes, quotes and dots. The joiners before them belong to words.
        || ('\u{2010}'..='\u{2027}').contains(&c)
        || ('\u{3000}'..='\u{3003}').contains(&c)
        || ('\u{3008}'..='\u{3011}').contains(&c)
}

/// Whether `words` begin with `heard`, with nothing but spaces in between.
fn matches(text: &str, words: &[Word], heard: &[&str]) -> bool {
    words.len() >= heard.len()
        && words.iter().zip(heard).all(|(word, heard)| word.normal == *heard)
        && words[..heard.len()]
            .windows(2)
            .all(|pair| text[pair[0].to..pair[1].from].trim_matches([' ', '\u{a0}']).is_empty())
}

/// What the user changed: heard, meant, and whether it starts a sentence. Rewording is left out.
fn corrections(before: &str, after: &str, language: &str) -> Vec<(String, String, bool)> {
    // Without spaces there is no telling where a word begins.
    if !has_spaces(language) {
        return Vec::new();
    }
    let (old, new) = (words(before), words(after));
    let mut found: Vec<(String, String, bool)> = Vec::new();
    let mut add = |old: &[Word], new: &[Word]| {
        let heard = old.iter().map(|word| word.normal.as_str()).collect::<Vec<_>>().join(" ");
        let meant = after[new[0].from..new[new.len() - 1].to]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if is_mistake(&heard, &normal(&meant), language) && !found.iter().any(|(other, ..)| *other == heard) {
            found.push((heard, meant, new[0].starts_sentence));
        }
    };
    for (old, new) in changed(&old, &new) {
        if old.len() == new.len() && old.iter().zip(new).all(|(a, b)| is_mistake(&a.normal, &b.normal, language)) {
            for (a, b) in old.iter().zip(new) {
                add(std::slice::from_ref(a), std::slice::from_ref(b));
            }
        } else if (1..=LONGEST).contains(&old.len()) && (1..=LONGEST).contains(&new.len()) {
            add(old, new);
        }
    }
    found
}

/// Whether `heard` looks like a mishearing of `meant` that is safe to replace anywhere.
fn is_mistake(heard: &str, meant: &str, language: &str) -> bool {
    let letters = |text: &str| text.chars().filter(|c| !is_punctuation(*c) && *c != ' ').collect::<Vec<_>>();
    let (a, b) = (letters(heard), letters(meant));
    let longer = a.len().max(b.len());
    a.len().min(b.len()) >= SHORTEST
        && !heard.chars().chain(meant.chars()).any(char::is_numeric)
        && !is_common(heard, language)
        // The model wrote an English word in Bangla letters, or the other way around.
        && (TAKE_TURNS.contains(&language) && heard.contains(is_bangla) != meant.contains(is_bangla) && one_word(heard, meant)
        // Two words that sound alike share letters. "Good" and "great" is someone changing their mind.
        || distance(&a, &b) * 2 < longer)
}

fn one_word(heard: &str, meant: &str) -> bool {
    !heard.contains(' ') && !meant.contains(' ')
}

/// The stretches that differ, where both texts have words.
fn changed<'a>(old: &'a [Word], new: &'a [Word]) -> Vec<(&'a [Word], &'a [Word])> {
    // Length of the longest common part from each pair of places on.
    let mut common = vec![vec![0u32; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i].normal == new[j].normal {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let mut found = Vec::new();
    let (mut i, mut j) = (0, 0);
    let (mut from_i, mut from_j) = (0, 0);
    loop {
        let end = i == old.len() || j == new.len();
        if end || old[i].normal == new[j].normal {
            let (to_i, to_j) = if end { (old.len(), new.len()) } else { (i, j) };
            if from_i < to_i && from_j < to_j {
                found.push((&old[from_i..to_i], &new[from_j..to_j]));
            }
            if end {
                return found;
            }
            (i, j) = (i + 1, j + 1);
            (from_i, from_j) = (i, j);
        } else if common[i + 1][j] >= common[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
}

/// How many letters to add, remove or change to get from one to the other.
fn distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let changed = diagonal + usize::from(x != y);
            diagonal = row[j + 1];
            row[j + 1] = changed.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row[b.len()]
}

fn starts_uppercase(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_uppercase)
}

fn with_first<I: Iterator<Item = char>>(text: &str, change: impl Fn(char) -> I) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| change(c).chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(corrected: &[(&str, &str)], language: &str) -> Vec<Lesson> {
        let mut lessons = Vec::new();
        for (before, after) in corrected {
            learn(&mut lessons, before, after, language, |_| 0);
        }
        lessons
    }

    #[test]
    fn a_corrected_word_comes_out_right_the_next_time() {
        let lessons = after(
            &[(
                "Ask Ravid about the cooper netties cluster.",
                "Ask Rafid about the Kubernetes cluster.",
            )],
            "en",
        );
        assert_eq!(lessons.len(), 2);
        assert_eq!(
            apply(&lessons, "Cooper netties is down.\n\n(ravid), fix it, ravidw.", "en"),
            "Kubernetes is down.\n\n(Rafid), fix it, ravidw."
        );
        assert_eq!(apply(&lessons, "The cooper. Netties", "en"), "The cooper. Netties");
        assert_eq!(apply(&lessons, "cooper netties", "de"), "cooper netties");
    }

    #[test]
    fn a_capital_at_the_start_of_a_sentence_says_nothing() {
        let lessons = after(&[("Ship are grazing.", "Sheep are grazing.")], "en");
        assert_eq!(apply(&lessons, "I saw a ship. Ship ran.", "en"), "I saw a sheep. Sheep ran.");
    }

    #[test]
    fn works_in_bangla() {
        let lessons = after(&[("আমি রাজশাই যাব।", "আমি রাজশাহী যাব।")], "bn");
        assert_eq!(apply(&lessons, "রাজশাই, রাজশাই।", "bn"), "রাজশাহী, রাজশাহী।");
    }

    #[test]
    fn learns_in_texts_that_mix_english_and_bangla() {
        let lessons = after(&[("আমি কাল অফিস যাব। Ask Ravid.", "আমি কাল office যাব। Ask Rafid.")], "bn");
        assert_eq!(lessons[0].language, "bn");
        assert_eq!((lessons[1].language.as_str(), lessons[1].meant.as_str()), ("en", "Rafid"));
        assert_eq!(
            apply(&lessons, "Ravid is here. আমি অফিস যাব।", "en"),
            "Rafid is here. আমি office যাব।"
        );
        assert_eq!(apply(&lessons, "Ravid", "de"), "Ravid");
    }

    #[test]
    fn rewording_is_not_a_mistake() {
        for (before, new) in [
            ("It was good.", "It was great."),
            ("Come on Thursday.", "Come on Friday."),
            ("Put it in the box.", "Put it on the box."),
            ("Pay 1500 now.", "Pay 1600 now."),
            ("I agree.", "I agree completely."),
            ("I agree completely.", "I agree."),
            ("Same words.", "same, words!"),
            ("This is one long sentence here.", "Nothing about it stayed as before."),
            ("", "New text."),
        ] {
            assert_eq!(after(&[(before, new)], "en"), [], "{before}");
        }
        assert_eq!(after(&[("你好吗", "你好妈")], "zh-Hans"), []);
    }

    #[test]
    fn a_word_that_was_also_right_is_only_replaced_once_corrected_more_often() {
        let mut lessons = Vec::new();
        let (before, right) = ("The ship eats.", "The sheep eats.");
        assert!(!learn(&mut lessons, before, right, "en", |_| 1)[0].replaces());
        assert_eq!(apply(&lessons, "A ship.", "en"), "A ship.");
        assert!(learn(&mut lessons, before, right, "en", |_| 1)[0].replaces());
        assert_eq!(lessons.len(), 1);
        assert_eq!(apply(&lessons, "A ship.", "en"), "A sheep.");
    }

    #[test]
    fn changing_a_replacement_back_forgets_it() {
        let mut lessons = after(&[("The ship eats.", "The sheep eats.")], "en");
        assert_eq!(learn(&mut lessons, "The sheep sank.", "The ship sank.", "en", |_| 0), []);
        assert_eq!(lessons, []);
    }

    #[test]
    fn finds_whole_words_only() {
        assert!(contains("The Cooper netties cluster", "cooper netties"));
        assert!(!contains("Shipping", "ship"));
        assert!(!contains("", "ship"));
    }
}
