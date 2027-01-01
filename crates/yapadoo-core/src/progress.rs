//! Word counts, levels and favorite words, from what the user has dictated.

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

/// Level names, with the total words at which each begins.
pub const LEVELS: &[(&str, u64)] = &[
    ("Whisper", 0),
    ("Murmur", 100),
    ("Small Talk", 1_000),
    ("Chatty", 5_000),
    ("Yapper", 10_000),
    ("Big Yapper", 25_000),
    ("Storyteller", 50_000),
    ("Nonstop", 100_000),
    ("Unmuted", 250_000),
    ("Yapadoo", 500_000),
];

/// Where `words` falls in [`LEVELS`], from 0.
pub fn level(words: u64) -> usize {
    LEVELS.iter().rposition(|(_, from)| *from <= words).unwrap_or(0)
}

/// Languages written without spaces between words, with roughly how many letters make a word.
const LETTERS_PER_WORD: &[(&str, usize)] = &[
    ("zh-Hans", 2),
    ("zh-Hant", 2),
    ("yue", 2),
    ("ja", 2),
    ("th", 4),
    ("lo", 4),
    ("km", 4),
    ("my", 4),
];

/// Whether `language` puts spaces between words.
pub fn has_spaces(language: &str) -> bool {
    letters_per_word(language).is_none()
}

fn letters_per_word(language: &str) -> Option<usize> {
    LETTERS_PER_WORD
        .iter()
        .find(|(code, _)| *code == language)
        .map(|(_, letters)| *letters)
}

/// An estimate for languages without spaces.
pub fn count_words(text: &str, language: &str) -> u64 {
    let words = match letters_per_word(language) {
        Some(letters) => text.chars().filter(|c| c.is_alphanumeric()).count().div_ceil(letters),
        None => text.unicode_words().count(),
    };
    words as u64
}

/// Whether a word, in lower case, is among the most common ones. Only known for English and Bangla.
pub(crate) fn is_common(word: &str, language: &str) -> bool {
    // One dictation can have both.
    ["en", "bn"].contains(&language) && (COMMON_ENGLISH.contains(&word) || COMMON_BANGLA.contains(&word))
}

/// The `limit` words used most, with how often. `texts` are pairs of a text and its language.
/// Words too common to say anything about the user are left out, as are languages without spaces.
pub fn favorite_words<'a>(texts: impl IntoIterator<Item = (&'a str, &'a str)>, limit: usize) -> Vec<(String, u64)> {
    let mut counts: HashMap<String, u64> = HashMap::new();
    for (text, language) in texts.into_iter().filter(|(_, language)| has_spaces(language)) {
        for word in text.unicode_words() {
            let word = word.to_lowercase().replace('’', "'").replace('\u{9df}', "\u{9af}\u{9bc}");
            if word.chars().any(char::is_alphabetic) && !is_common(&word, language) {
                *counts.entry(word).or_default() += 1;
            }
        }
    }
    let mut words: Vec<_> = counts.into_iter().collect();
    words.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    words.truncate(limit);
    words
}

#[rustfmt::skip]
const COMMON_ENGLISH: &[&str] = &[
    "a", "about", "after", "all", "also", "am", "an", "and", "any", "are", "as", "at", "be", "because", "been", "but",
    "by", "can", "can't", "could", "did", "didn't", "do", "does", "doesn't", "don't", "for", "from", "get", "go", "got",
    "had", "has", "have", "he", "he's", "her", "here", "him", "his", "how", "i", "i'd", "i'll", "i'm", "i've", "if", "in",
    "into", "is", "isn't", "it", "it's", "its", "just", "let", "let's", "like", "me", "more", "my", "no", "not", "now", "of",
    "on", "one", "or", "our", "out", "over", "she", "she's", "should", "so", "some", "than", "that", "that's", "the",
    "their", "them", "then", "there", "there's", "these", "they", "they're", "this", "those", "to", "too", "up", "us",
    "very", "was", "wasn't", "we", "we're", "we'll", "were", "what", "what's", "when", "where", "which", "who", "why",
    "will", "with", "won't", "would", "you", "you're", "your",
];

/// "য়" is spelled as two characters throughout, as the model does.
#[rustfmt::skip]
const COMMON_BANGLA: &[&str] = &[
    "আমি", "আমার", "আমাকে", "আমরা", "আমাদের", "তুমি", "তোমার", "তোমাকে", "আপনি", "আপনার", "আপনাকে", "সে", "তার", "তাকে",
    "তারা", "তাদের", "তিনি", "এ", "এই", "এটা", "এটি", "ও", "ওই", "ওটা", "সেই", "সেটা", "যে", "যা", "যদি", "কি", "কী", "কে",
    "কেন", "কোন", "কোনো", "এবং", "আর", "বা", "কিন্তু", "তবে", "তাই", "না", "নেই", "নয\u{9bc}", "হ্যাঁ", "হয\u{9bc}", "হবে", "হয\u{9bc}ে", "হয\u{9bc}েছে",
    "হচ্ছে", "ছিল", "আছে", "করে", "করা", "করতে", "করবে", "করেছে", "থেকে", "জন্য", "সঙ্গে", "সাথে", "মধ্যে", "দিয\u{9bc}ে", "নিয\u{9bc}ে",
    "কাছে", "পর", "একটা", "একটি", "এক", "অনেক", "খুব", "এখন", "তখন", "যখন", "এখানে", "সেখানে", "মতো", "তো",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_begin_at_their_word_count() {
        assert_eq!([0, 99, 100, 24_999, 25_000, 9_000_000].map(level), [0, 0, 1, 4, 5, 9]);
        assert!(LEVELS.is_sorted_by_key(|(_, from)| *from));
    }

    #[test]
    fn counts_words_in_each_kind_of_script() {
        assert_eq!(count_words("Don't stop, it's 5 o'clock.", "en"), 5);
        assert_eq!(count_words("বিষয\u{9bc}টি পুলিশকে জানানো হয\u{9bc}।", "bn"), 4);
        assert_eq!(count_words("こんにちは。", "ja"), 3);
        assert_eq!(count_words(" ... ", "en"), 0);
    }

    #[test]
    fn favorite_words_skip_the_common_ones() {
        let texts = [
            ("The invoice is late. Send the Invoice again.", "en"),
            ("পুলিশ হয\u{9bc} পুলিশ", "bn"),
            ("你好你好你好", "zh-Hans"),
            ("Invoice 2026", "de"),
        ];
        let words = favorite_words(texts, 2);
        assert_eq!(words, [("invoice".to_string(), 3), ("পুলিশ".to_string(), 2)]);
    }
}
