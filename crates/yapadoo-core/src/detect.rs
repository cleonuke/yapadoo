//! Works out which of the user's languages is being spoken, then dictates in it.
//!
//! The detector is small, and often takes English with a South Asian accent for Bangla. The Bangla model knows better:
//! it writes Bangla in Bangla letters, but English in Latin letters or not at all. So between those two, it has the
//! last word. Asking it is quick enough to do at every pause, which is where people can switch from one to the other.

use std::path::Path;
use tinyasr::lid;

use crate::loudness::Loudness;
use crate::{Dictation, Engine, SAMPLE_RATE, Transcript, Words};

/// Speech to hear before settling on a language. One second is noticeably less reliable.
const ENOUGH_SPEECH: usize = 2 * SAMPLE_RATE as usize;
/// How often to look again while there is not enough speech yet.
const CHECK_EVERY: usize = SAMPLE_RATE as usize / 2;
/// Speech it takes to tell whether the language has changed.
const SHORTEST_TURN: usize = SAMPLE_RATE as usize;
/// Speech after which to recognize a part even without a pause, so that the end doesn't take long.
const LONGEST_TURN: usize = 15 * SAMPLE_RATE as usize;
/// Silence after which the language may have changed.
const PAUSE: usize = SAMPLE_RATE as usize * 3 / 10;
/// Longest silence to keep while waiting for more speech. Going through minutes of it again and again takes long.
const LONGEST_SILENCE: usize = 10 * SAMPLE_RATE as usize;

/// The language detection model (about 4 MB, for every language).
pub struct Detector {
    model: lid::Model,
}

impl Detector {
    /// `model` is the unzipped `tinylid.bin` and `vad` the unzipped Silero model.
    pub fn load(model: &Path, vad: &Path) -> Result<Self, String> {
        let mut model = lid::Model::from_file(model)?;
        model.set_vad(&std::fs::read(vad).map_err(|e| format!("{}: {e}", vad.display()))?)?;
        Ok(Self { model })
    }

    /// Start a dictation in whichever of `engines` matches the speech. The first is used when no speech is heard.
    /// Each entry is a language code and the engine that has it.
    pub fn dictate<'a>(&'a self, engines: &'a [(&'a str, &'a Engine)], words: Words<'a>) -> Result<AutoDictation<'a>, String> {
        if engines.is_empty() {
            return Err("no languages to choose from".into());
        }
        Ok(AutoDictation {
            detector: self,
            engines,
            words,
            waiting: Vec::new(),
            loudness: Loudness::default(),
            checked: 0,
            sure: false,
            // With only these two, there is nothing for the detector to do.
            turns: Turns::new(engines).filter(|_| engines.len() == 2),
            speech: 0,
            active: None,
            done: Vec::new(),
            length: 0,
        })
    }
}

/// Like [`Dictation`], but picks the language from the first two seconds of speech. It keeps that language, except
/// that English and Bangla can take turns.
pub struct AutoDictation<'a> {
    detector: &'a Detector,
    engines: &'a [(&'a str, &'a Engine)],
    words: Words<'a>,
    /// Audio whose language isn't known yet. Nothing said in the meantime is lost.
    waiting: Vec<f32>,
    loudness: Loudness,
    checked: usize,
    /// Whether there was enough speech to tell.
    sure: bool,
    /// Set if the user has English and Bangla, once the detector has heard one of them.
    turns: Option<Turns<'a>>,
    /// Speech in the turns so far.
    speech: usize,
    active: Option<(&'a str, Dictation<'a>)>,
    /// What was said before the last change of language, with how much audio each part had.
    done: Vec<(&'a str, usize, Transcript)>,
    /// Audio given to `active`.
    length: usize,
}

/// The two languages that can take turns in one dictation.
#[derive(Clone, Copy)]
struct Turns<'a> {
    english: (&'a str, &'a Engine),
    bangla: (&'a str, &'a Engine),
}

impl<'a> Turns<'a> {
    fn new(engines: &[(&'a str, &'a Engine)]) -> Option<Self> {
        let find = |code| engines.iter().find(|(c, _)| *c == code).copied();
        Some(Self {
            english: find("en")?,
            bangla: find("bn")?,
        })
    }

    fn hear(&self, samples: &[f32]) -> Result<(&'a str, &'a Engine), String> {
        let mut dictation = self.bangla.1.dictate(self.bangla.0, &|_| Vec::new())?;
        dictation.push(samples);
        let text = dictation.finish().raw;
        Ok(if is_bangla(&text) { self.bangla } else { self.english })
    }
}

/// Whether the Bangla model heard Bangla, even if with some English words in it.
fn is_bangla(text: &str) -> bool {
    let bangla = text.chars().filter(|c| ('\u{980}'..='\u{9ff}').contains(c)).count();
    let latin = text.chars().filter(char::is_ascii_alphabetic).count();
    bangla > latin
}

impl<'a> AutoDictation<'a> {
    pub fn push(&mut self, samples: &[f32]) -> Result<(), String> {
        if let (Some((_, dictation)), None) = (&mut self.active, &self.turns) {
            dictation.push(samples);
            return Ok(());
        }
        self.waiting.extend_from_slice(samples);
        self.loudness.hear(samples);
        if !self.loudness.is_enough() || self.waiting.len() < self.checked + CHECK_EVERY {
            return Ok(());
        }
        self.checked = self.waiting.len();
        if self.turns.is_some() {
            if self.is_turn_over() {
                return self.take_turn();
            }
        } else if self.has_enough() {
            return self.settle();
        }
        self.shorten_silence();
        Ok(())
    }

    /// Cuts the middle out of a long silence at the end of the audio waiting.
    fn shorten_silence(&mut self) {
        let (from, to) = (
            self.speech_end() + LONGEST_SILENCE / 4,
            self.waiting.len().saturating_sub(LONGEST_SILENCE / 4),
        );
        if to.saturating_sub(from) >= LONGEST_SILENCE / 2 {
            self.waiting.drain(from..to);
            self.checked = self.waiting.len();
        }
    }

    fn speech_end(&self) -> usize {
        let ranges = self.detector.model.speech_ranges(&self.waiting).unwrap_or_default();
        ranges.last().map_or(0, |(_, end)| *end)
    }

    fn has_enough(&mut self) -> bool {
        self.sure = self.speech() >= ENOUGH_SPEECH;
        self.sure
    }

    /// How much speech is waiting.
    fn speech(&self) -> usize {
        self.detector.model.speech(&self.waiting).map_or(0, |speech| speech.len())
    }

    /// Whether the speaker has paused after saying enough to tell the language, or has gone on for very long.
    fn is_turn_over(&self) -> bool {
        let ranges = self.detector.model.speech_ranges(&self.waiting).unwrap_or_default();
        let speech: usize = ranges.iter().map(|(start, end)| end - start).sum();
        let quiet = self.waiting.len() - ranges.last().map_or(0, |(_, end)| *end);
        speech >= LONGEST_TURN || (speech >= SHORTEST_TURN && quiet >= PAUSE)
    }

    /// Whether there has been enough speech to be sure of the language.
    pub fn is_sure(&self) -> bool {
        self.sure
    }

    /// End the dictation. Returns the language used most, whether there was enough speech to be sure of it, and the text.
    pub fn finish(mut self) -> Result<(&'a str, bool, Transcript), String> {
        if !self.loudness.is_enough() {
            // How much louder it has to be is clear now, so go through it again.
            let mut quiet = std::mem::take(&mut self.waiting);
            self.loudness.raise(&mut quiet);
            (self.loudness, self.checked) = (Loudness::default(), 0);
            for samples in quiet.chunks(CHECK_EVERY) {
                self.push(samples)?;
            }
        }
        if self.active.is_none() && self.turns.is_none() {
            self.has_enough();
            self.settle()?;
        }
        match self.turns {
            Some(turns) if self.active.is_none() => self.take_only_turn(turns)?,
            Some(_) => self.take_turn()?,
            None => {}
        }
        if let Some((code, dictation)) = self.active.take() {
            self.done.push((code, self.length, dictation.finish()));
        }
        let length = |code: &str| self.done.iter().filter(|part| part.0 == code).map(|part| part.1).sum::<usize>();
        let code = self
            .done
            .iter()
            .map(|part| part.0)
            .max_by_key(|code| length(code))
            .unwrap_or(self.engines[0].0);
        let join = |text: fn(&Transcript) -> &String| {
            let parts: Vec<&str> = self
                .done
                .iter()
                .map(|part| text(&part.2).as_str())
                .filter(|text| !text.is_empty())
                .collect();
            parts.join(" ")
        };
        let transcript = Transcript {
            raw: join(|t| &t.raw),
            clean: join(|t| &t.clean),
        };
        Ok((code, self.sure, transcript))
    }

    /// Picks the language. The audio waiting goes to it, or is the start of the first turn.
    fn settle(&mut self) -> Result<(), String> {
        let codes: Vec<&str> = self.engines.iter().map(|(code, _)| *code).collect();
        let heard = self.detector.model.detect(&self.waiting, &codes);
        let (code, engine) = heard
            .and_then(|(heard, _)| self.engines.iter().find(|(code, _)| *code == heard))
            .unwrap_or(&self.engines[0]);
        if ["en", "bn"].contains(code) {
            self.turns = Turns::new(self.engines);
        }
        if self.turns.is_none() {
            self.give(code, engine)?;
        }
        Ok(())
    }

    /// Recognizes the audio waiting, in the language it is in.
    fn take_turn(&mut self) -> Result<(), String> {
        self.checked = 0;
        let Some(turns) = self.turns else { return Ok(()) };
        let speech = self.speech();
        self.speech += speech;
        self.sure = self.speech >= ENOUGH_SPEECH;
        let (code, engine) = match &self.active {
            // Too little to tell: most likely the rest of what was being said.
            Some((code, _)) if speech < SHORTEST_TURN => {
                if *code == turns.bangla.0 {
                    turns.bangla
                } else {
                    turns.english
                }
            }
            _ => turns.hear(&self.waiting)?,
        };
        self.give(code, engine)
    }

    /// Like [`AutoDictation::take_turn`] when everything was said in one go, as in most dictations. The user is waiting,
    /// so this already recognizes it in the language the detector expects while the Bangla model makes up its mind.
    fn take_only_turn(&mut self, turns: Turns<'a>) -> Result<(), String> {
        let speech = self.speech();
        self.speech += speech;
        self.sure = self.speech >= ENOUGH_SPEECH;
        let expected = match self.detector.model.detect(&self.waiting, &[turns.english.0, turns.bangla.0]) {
            Some((code, _)) if code == turns.english.0 => turns.english,
            _ => turns.bangla,
        };
        let waiting = &self.waiting;
        let recognize = |(code, engine): (&'a str, &'a Engine)| {
            let mut dictation = engine.dictate(code, self.words)?;
            dictation.push(waiting);
            Ok::<_, String>(dictation.finish())
        };
        let (heard, early) = std::thread::scope(|threads| {
            let heard = threads.spawn(|| turns.hear(waiting));
            let early = recognize(expected);
            (heard.join().unwrap_or_else(|_| Err("the recognizer crashed".into())), early)
        });
        let heard = heard?;
        let transcript = if heard.0 == expected.0 { early? } else { recognize(heard)? };
        self.done.push((heard.0, self.waiting.len(), transcript));
        self.waiting.clear();
        Ok(())
    }

    /// Goes on in this language with the audio waiting.
    fn give(&mut self, code: &'a str, engine: &'a Engine) -> Result<(), String> {
        if self.active.as_ref().is_none_or(|(active, _)| *active != code) {
            let before = self.active.replace((code, engine.dictate(code, self.words)?));
            let length = std::mem::take(&mut self.length);
            self.done.extend(before.map(|(code, dictation)| (code, length, dictation.finish())));
        }
        let samples = std::mem::take(&mut self.waiting);
        self.length += samples.len();
        if let Some((_, dictation)) = &mut self.active {
            dictation.push(&samples);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::is_bangla;

    #[test]
    fn english_words_do_not_make_it_english() {
        assert!(is_bangla("আমি কাল office যাব।"));
        assert!(!is_bangla("The days spot, which is good."));
        // The Bangla model often writes nothing when it hears English.
        assert!(!is_bangla(""));
    }
}
