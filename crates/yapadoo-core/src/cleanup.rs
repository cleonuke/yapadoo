//! Removes hesitation sounds without a language model.
//!
//! Only sounds that are never real words are removed. "Like", "so" and "you know" stay, because telling
//! filler from meaning there needs context.

const ENGLISH_FILLERS: &[&str] = &["um", "umm", "uh", "uhh", "uhm", "erm", "hmm"];

/// `language` is the code being dictated. Fillers are only removed in English:
/// "um" is a word in German and Portuguese.
pub fn clean(text: &str, language: &str) -> String {
    // The Bangla model sometimes ends a sentence twice.
    let text = &text.replace("।.", "।");
    if language.split(['-', '_']).next() != Some("en") {
        return text.to_string();
    }
    text.split('\n').map(clean_line).collect::<Vec<_>>().join("\n")
}

fn clean_line(line: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut capitalize = false;
    for word in line.split_whitespace() {
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric());
        if ENGLISH_FILLERS.contains(&bare.to_lowercase().as_str()) && bare != "UM" && bare != "UH" {
            let starts_sentence = out.last().is_none_or(|w| ends_sentence(w));
            if ends_sentence(word) {
                // The filler closed the sentence, so its full stop moves to the word before.
                if let Some(last) = out.last_mut().filter(|w| !ends_sentence(w)) {
                    let mark = word.chars().rev().find(|c| ".?!".contains(*c)).unwrap_or('.');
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
    word.trim_end_matches(['"', '\'', ')', '”', '’']).ends_with(['.', '?', '!', '…'])
}

fn uppercase_first(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::clean;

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
}
