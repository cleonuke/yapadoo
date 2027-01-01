//! Removes hesitation sounds and repeated words, and follows spoken commands, without a language model.
//!
//! Only sounds that are never real words are removed. "Like", "so" and "you know" stay, because telling
//! filler from meaning there needs context.

const ENGLISH_FILLERS: &[&str] = &["um", "umm", "uh", "uhh", "uhm", "erm", "hmm"];

/// Without the mark that ends its sentence. Real words that only look like these are left alone.
const BANGLA_FILLERS: &[&str] = &["উম", "উমম", "উম্ম", "উম্"];

/// Words nobody says twice on purpose. "Had had" and "very very" can be right, and Bangla repeats words to change
/// their meaning, as in "আস্তে আস্তে".
#[rustfmt::skip]
const NEVER_TWICE: &[&str] = &[
    "a", "an", "the", "i", "we", "he", "she", "they", "my", "your", "our", "their", "to",
    "of", "in", "on", "at", "for", "from", "with", "and", "but", "or", "if", "is", "are", "was", "were", "it", "i'm", "it's", "we're",
];
/// How many of them, from the start, are an accident even with a comma in between.
const UP_TO_A_COMMA: usize = 13;

/// `language` is the code being dictated. Fillers are only removed in English and Bangla:
/// "um" is a word in German and Portuguese.
pub fn clean(text: &str, language: &str) -> String {
    // The Bangla model sometimes ends a sentence twice.
    let text = &text.replace("।.", "।");
    let fillers = match language.split(['-', '_']).next() {
        Some("en") => ENGLISH_FILLERS,
        Some("bn") => BANGLA_FILLERS,
        _ => return text.to_string(),
    };
    text.split('\n')
        .map(|line| clean_line(line, fillers))
        .collect::<Vec<_>>()
        .join("\n")
}

fn clean_line(line: &str, fillers: &[&str]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut capitalize = false;
    for word in line.split_whitespace() {
        // Signs that belong to a Bangla letter aren't alphanumeric.
        let bare = word.trim_matches(|c: char| c.is_ascii_punctuation() || "।…“”‘’".contains(c));
        if fillers.contains(&bare.to_lowercase().as_str()) && bare != "UM" && bare != "UH" {
            let starts_sentence = out.last().is_none_or(|w| ends_sentence(w));
            if ends_sentence(word) {
                // The filler closed the sentence, so its full stop moves to the word before.
                if let Some(last) = out.last_mut().filter(|w| !ends_sentence(w)) {
                    let mark = word.chars().rev().find(|c| ".?!।".contains(*c)).unwrap_or('.');
                    last.truncate(last.trim_end_matches(',').len());
                    last.push(mark);
                }
            }
            capitalize |= starts_sentence;
            continue;
        }
        out.push(if capitalize { uppercase_first(word) } else { word.to_string() });
        capitalize = false;
    }
    out.join(" ")
}

fn ends_sentence(word: &str) -> bool {
    word.trim_end_matches(['"', '\'', ')', '”', '’'])
        .ends_with(['.', '?', '!', '…', '।'])
}

/// Removes words said twice by accident. Only known for English.
pub(crate) fn remove_repeats(text: &str, language: &str) -> String {
    if !["en", "bn"].contains(&language) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    let mut last = String::new();
    for part in text.split_inclusive(char::is_whitespace) {
        let word = part.trim_end();
        let bare = word.trim_end_matches(',').to_lowercase().replace('’', "'");
        // "Log in, in short" is fine.
        let accident = !out.trim_end().ends_with(',') || NEVER_TWICE[..UP_TO_A_COMMA].contains(&bare.as_str());
        if !bare.is_empty() && bare == last && NEVER_TWICE.contains(&bare.as_str()) && accident {
            // "The, the" has its comma at the first one, and "the the," at the second.
            let kept = trim_end_comma(out.trim_end()).len();
            out.truncate(kept);
            out.push_str(&part[trim_end_comma(word).len()..]);
            continue;
        }
        out.push_str(part);
        if !word.is_empty() || part.contains('\n') {
            last = bare;
        }
    }
    out
}

pub(crate) fn trim_end_comma(text: &str) -> &str {
    text.trim_end_matches(',')
}

struct Commands {
    line: &'static [&'static str],
    paragraph: &'static [&'static str],
    /// After one of these, or before, someone talks about a new line.
    not_after: &'static [&'static str],
    not_before: &'static [&'static str],
}

#[rustfmt::skip]
const ENGLISH_COMMANDS: Commands = Commands {
    line: &["new line", "newline"],
    paragraph: &["new paragraph"],
    not_after: &[
        "a", "an", "the", "this", "that", "another", "each", "every", "one", "my", "your", "our", "his", "her", "their", "its",
        "per", "of", "in", "on", "with", "for", "no", "any", "some", "whole", "say", "said", "says", "saying", "add", "insert",
        "start", "begin", "make", "use", "type", "press", "need", "want", "entire", "brand", "first", "second", "next", "is",
    ],
    not_before: &["of", "is", "was", "in", "for", "at", "or", "character", "characters", "item", "items", "break", "feed", "command", "about"],
};

#[rustfmt::skip]
const BANGLA_COMMANDS: Commands = Commands {
    line: &["নতুন লাইন", "নিউ লাইন"],
    paragraph: &["নতুন প্যারা", "নতুন প্যারাগ্রাফ", "নিউ প্যারাগ্রাফ", "নতুন অনুচ্ছেদ"],
    not_after: &["একটা", "একটি", "এই", "ওই", "প্রতি", "প্রতিটি", "আরেকটা", "আরেকটি", "কোনো", "এক"],
    not_before: &[
        "শুরু", "যোগ", "দাও", "দিন", "দেন", "দিয়ে", "লেখ", "লেখো", "লিখ", "লিখো", "লিখুন", "করো", "করুন", "কর", "দরকার", "লাগবে", "আছে",
        "নেই", "নিয়ে", "থেকে", "হবে",
    ],
};

/// Turns "new line" and "new paragraph" into one, unless the sentence seems to be about one. The recognizer usually
/// writes a command between commas or full stops, so there has to be a mark, or the start or end, on one side.
pub(crate) fn follow_commands(text: &str, language: &str) -> String {
    let sets: &[&Commands] = match language.split(['-', '_']).next() {
        Some("en") => &[&ENGLISH_COMMANDS],
        // One dictation can have both.
        Some("bn") => &[&BANGLA_COMMANDS, &ENGLISH_COMMANDS],
        _ => return text.into(),
    };
    let parts: Vec<&str> = text
        .split_inclusive(char::is_whitespace)
        .filter(|part| !part.trim().is_empty())
        .collect();
    let bare: Vec<String> = parts
        .iter()
        .map(|part| crate::learn::normal(part.trim().trim_matches(|c: char| c.is_ascii_punctuation() || "।…“”".contains(c))))
        .collect();
    let marked = |part: &str| part.trim_end().ends_with(['.', ',', '?', '!', '…', '।', ':', ';']);
    let command = |i: usize| {
        sets.iter().find_map(|set| {
            let breaks = set
                .paragraph
                .iter()
                .map(|words| (words, "\n\n"))
                .chain(set.line.iter().map(|words| (words, "\n")));
            let fits = |words: &str| {
                let words: Vec<String> = words.split(' ').map(crate::learn::normal).collect();
                let end = i + words.len();
                let found = bare[i..].starts_with(&words) && !parts[i..end - 1].iter().any(|part| marked(part));
                let before = i.checked_sub(1);
                let alone = before.is_none_or(|b| marked(parts[b])) || marked(parts[end.min(parts.len()) - 1]) || end == parts.len();
                let about = before.is_some_and(|b| !marked(parts[b]) && is_in(&bare[b], set.not_after))
                    || (end < parts.len() && !marked(parts[end - 1]) && is_in(&bare[end], set.not_before));
                (found && alone && !about).then_some(words.len())
            };
            breaks.filter_map(|(words, mark)| Some((fits(words)?, mark))).next()
        })
    };
    let mut out = String::with_capacity(text.len());
    let (mut i, mut capitalize) = (0, false);
    while i < parts.len() {
        if let Some((length, mark)) = command(i) {
            let kept = trim_end_comma(out.trim_end_matches([' ', '\t'])).len();
            out.truncate(kept);
            out.push_str(mark);
            (i, capitalize) = (i + length, true);
            continue;
        }
        if capitalize {
            out.push_str(&uppercase_first(parts[i]));
        } else {
            out.push_str(parts[i]);
        }
        (i, capitalize) = (i + 1, false);
    }
    out
}

fn is_in(word: &str, words: &[&str]) -> bool {
    words.iter().any(|other| crate::learn::normal(other) == word)
}

fn uppercase_first(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::{clean, follow_commands, remove_repeats};

    #[test]
    fn removes_fillers_and_fixes_the_sentence_start() {
        assert_eq!(clean("Um, please send the, uh, invoice.", "en"), "Please send the, invoice.");
        assert_eq!(clean("Done. Uh, next one.", "en"), "Done. Next one.");
    }

    #[test]
    fn keeps_the_full_stop_a_filler_carried() {
        assert_eq!(clean("I think so, um. Let's go.", "en"), "I think so. Let's go.");
        assert_eq!(clean("Really, uh?", "en"), "Really?");
    }

    #[test]
    fn leaves_real_words_alone() {
        for text in ["I like the umbrella.", "So, you know him?", "The UM campus.", ""] {
            assert_eq!(clean(text, "en"), text);
        }
    }

    #[test]
    fn leaves_other_languages_alone() {
        assert_eq!(clean("Wir treffen uns um acht.", "de"), "Wir treffen uns um acht.");
    }

    #[test]
    fn ends_a_bangla_sentence_once() {
        assert_eq!(clean("জানানো হয়।.", "bn"), "জানানো হয়।");
    }

    #[test]
    fn only_filler_becomes_empty() {
        assert_eq!(clean("Um.", "en"), "");
    }

    #[test]
    fn removes_bangla_fillers_but_not_words_that_start_like_them() {
        assert_eq!(clean("উম, আমি যাব।", "bn"), "আমি যাব।");
        assert_eq!(clean("আমি উম যাব।", "bn"), "আমি যাব।");
        assert_eq!(clean("উমর আসবে।", "bn"), "উমর আসবে।");
    }

    #[test]
    fn removes_words_said_twice_by_accident() {
        for (text, right) in [
            ("I think the the report is ready.", "I think the report is ready."),
            ("The, the report.", "The report."),
            ("I I want to to go.", "I want to go."),
            ("We can go to, to the shop.", "We can go to the shop."),
        ] {
            assert_eq!(remove_repeats(text, "en"), right);
        }
        for text in [
            "The problem that that had had is very very big.",
            "No, no, wait.",
            "Come in. In fact, stay.",
            "Log in, in short.",
        ] {
            assert_eq!(remove_repeats(text, "en"), text);
        }
        assert_eq!(remove_repeats("আস্তে আস্তে চলো।", "bn"), "আস্তে আস্তে চলো।");
        assert_eq!(remove_repeats("die die", "de"), "die die");
    }

    /// The first ones are what the recognizer made of synthetic speech.
    #[test]
    fn follows_commands() {
        for (text, right) in [
            (
                "Dear John, new line, thanks for your message.",
                "Dear John\nThanks for your message.",
            ),
            ("Our John Newline, thanks for your message.", "Our John\nThanks for your message."),
            (
                "We'll send it tomorrow. New paragraph. See you soon...",
                "We'll send it tomorrow.\n\nSee you soon...",
            ),
            (
                "We'll send it tomorrow new paragraph. See you soon.",
                "We'll send it tomorrow\n\nSee you soon.",
            ),
            ("Okay, new line, eggs, new line, bread.", "Okay\nEggs\nBread."),
            ("Done. New line.", "Done.\n"),
        ] {
            assert_eq!(follow_commands(text, "en"), right);
        }
        assert_eq!(follow_commands("প্রিয় রাফি, নতুন লাইন, কেমন আছো?", "bn"), "প্রিয় রাফি\nকেমন আছো?");
        assert_eq!(follow_commands("Hello, new line, কেমন আছো?", "bn"), "Hello\nকেমন আছো?");
    }

    #[test]
    fn leaves_sentences_about_lines_alone() {
        for text in [
            "He started a new line after the title.",
            "Need a new paragraph about the budget.",
            "Company launched a new line of shoes.",
            "Please start a new line.",
            "New line items are missing.",
            "Press Enter to get to the new line, then type.",
            "We open new line after new line in Dhaka.",
        ] {
            assert_eq!(follow_commands(text, "en"), text);
        }
        assert_eq!(follow_commands("এখানে একটা নতুন লাইন শুরু করো।", "bn"), "এখানে একটা নতুন লাইন শুরু করো।");
        assert_eq!(follow_commands("new line", "de"), "new line");
    }
}
