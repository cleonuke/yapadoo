//! Speech to clean text, on the device. Every Yapadoo app sits on top of this crate.

pub mod cleanup;
pub mod detect;
pub mod languages;
pub mod learn;
pub mod loaded;
mod loudness;
pub mod progress;
pub mod style;

use std::path::Path;
use tinyasr::{DEFAULT_BEAM, Models, Transcription, Word};

use loudness::Loudness;

/// All audio passed to [`Dictation::push`] must be mono at this rate.
pub const SAMPLE_RATE: u32 = 16_000;

/// How many words the recognizer can favor. It ignores the rest.
pub const MOST_WORDS: usize = 64;
/// How strongly to favor them. From 3 on, they also show up where nobody said them.
const WORD_STRENGTH: f32 = 2.0;

/// The words to favor in a language, most important first.
pub type Words<'a> = &'a dyn Fn(&str) -> Vec<String>;

/// The loaded speech model. Load it once and keep it: each dictation borrows it.
pub struct Engine {
    models: Models,
}

impl Engine {
    /// `asr` is an unzipped `.tzf` language pack and `vad` the unzipped Silero model.
    pub fn load(asr: &Path, vad: &Path, threads: usize) -> Result<Self, String> {
        let mut models = Models::load_file(asr, vad)?;
        models.set_threads(threads.max(1));
        Ok(Self { models })
    }

    pub fn languages(&self) -> Vec<&str> {
        self.models.langs()
    }

    /// Start one dictation. `words` are names and terms the recognizer should favor.
    pub fn dictate(&self, language: &str, words: Words) -> Result<Dictation<'_>, String> {
        let mut recognizer = Transcription::new(&self.models, language, DEFAULT_BEAM)?;
        let words = words(language);
        let words: Vec<&str> = words.iter().map(String::as_str).take(MOST_WORDS).collect();
        recognizer.set_context_phrases(&words, WORD_STRENGTH);
        Ok(Dictation {
            recognizer,
            language: language.to_string(),
            words: Vec::new(),
            waiting: Vec::new(),
            loudness: Loudness::default(),
        })
    }
}

/// One press of the hotkey: push audio while it is held, then finish.
pub struct Dictation<'e> {
    /// Recognizes each sentence once it is over.
    recognizer: Transcription<'e>,
    language: String,
    words: Vec<Word>,
    /// Audio kept while it's too quiet to understand. How much louder it has to be is only clear at the end.
    waiting: Vec<f32>,
    loudness: Loudness,
}

impl Dictation<'_> {
    pub fn push(&mut self, samples: &[f32]) {
        self.loudness.hear(samples);
        if self.loudness.is_enough() {
            if !self.waiting.is_empty() {
                self.recognizer.push(&std::mem::take(&mut self.waiting));
            }
            self.recognizer.push(samples);
            self.words.extend(self.recognizer.by_ref().flatten());
        } else {
            self.waiting.extend_from_slice(samples);
        }
    }

    /// End the dictation. Returns the text exactly as recognized and the cleaned version.
    pub fn finish(mut self) -> Transcript {
        self.loudness.raise(&mut self.waiting);
        self.recognizer.push(&self.waiting);
        self.recognizer.finish();
        self.words.extend(self.recognizer.by_ref().flatten());
        let raw = join(&self.words);
        let clean = cleanup::clean(&raw, &self.language);
        Transcript { raw, clean }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    pub raw: String,
    pub clean: String,
}

fn join(words: &[Word]) -> String {
    let mut text = String::new();
    for word in words {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
}
