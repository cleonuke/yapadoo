//! The models for the languages the user chose, ready to dictate with.

use std::path::Path;

use crate::detect::{AutoDictation, Detector};
use crate::languages::{DETECTOR_FILE, VAD_FILE, language};
use crate::{Dictation, Engine, Transcript, Words};

/// The models for the chosen languages.
pub struct Loaded {
    /// By file name, because several languages can share one model.
    engines: Vec<(String, Engine)>,
    pub codes: Vec<String>,
    /// Only with two or more languages: with one there is nothing to detect.
    detector: Option<Detector>,
}

impl Loaded {
    pub fn new(folder: &Path, codes: &[String]) -> Result<Self, String> {
        let vad = folder.join(VAD_FILE);
        let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4));
        let mut files: Vec<String> = Vec::new();
        for code in codes {
            let file = language(code).ok_or_else(|| format!("unknown language {code}"))?.pack().file();
            if !files.contains(&file) {
                files.push(file);
            }
        }
        if files.is_empty() {
            return Err("Choose a language first".into());
        }
        let vad = vad.as_path();
        // All at once, because someone is already talking.
        let (engines, detector) = std::thread::scope(|scope| {
            let detector = (codes.len() > 1).then(|| scope.spawn(|| Detector::load(&folder.join(DETECTOR_FILE), vad)));
            let engines: Vec<_> = files
                .iter()
                .map(|file| scope.spawn(move || Engine::load(&folder.join(file), vad, threads)))
                .collect();
            let crashed = || "a model couldn’t be loaded".to_string();
            let engines: Result<Vec<Engine>, String> = engines.into_iter().map(|engine| engine.join().map_err(|_| crashed())?).collect();
            let detector = detector.map(|detector| detector.join().map_err(|_| crashed())?).transpose();
            (engines, detector)
        });
        let (engines, detector) = (files.into_iter().zip(engines?).collect(), detector?);
        Ok(Self {
            engines,
            codes: codes.to_vec(),
            detector,
        })
    }

    /// The chosen languages, each with the engine that recognizes it.
    pub fn engines(&self) -> Vec<(&str, &Engine)> {
        let engine = |code: &str| {
            let file = language(code)?.pack().file();
            self.engines.iter().find(|(name, _)| *name == file).map(|(_, engine)| engine)
        };
        self.codes.iter().filter_map(|code| Some((code.as_str(), engine(code)?))).collect()
    }

    pub fn dictate<'a>(
        &'a self,
        engines: &'a [(&'a str, &'a Engine)],
        wanted: Option<&str>,
        words: Words<'a>,
    ) -> Result<Active<'a>, String> {
        if let (Some(detector), None) = (&self.detector, wanted) {
            return Ok(Active::Detecting(Box::new(detector.dictate(engines, words)?)));
        }
        let (code, engine) = engines
            .iter()
            .find(|(code, _)| wanted.is_none_or(|wanted| wanted == *code))
            .ok_or("That language isn’t downloaded")?;
        Ok(Active::Fixed(code, Box::new(engine.dictate(code, words)?)))
    }
}

/// A dictation in a fixed language, or one that detects it.
pub enum Active<'a> {
    Fixed(&'a str, Box<Dictation<'a>>),
    Detecting(Box<AutoDictation<'a>>),
}

impl Active<'_> {
    /// Whether the language was chosen by the user, or detected from enough speech.
    pub fn is_sure(&self) -> bool {
        match self {
            Self::Fixed(..) => true,
            Self::Detecting(dictation) => dictation.is_sure(),
        }
    }

    pub fn push(&mut self, samples: &[f32]) -> Result<(), String> {
        match self {
            Self::Fixed(_, dictation) => dictation.push(samples),
            Self::Detecting(dictation) => dictation.push(samples)?,
        }
        Ok(())
    }

    /// Returns the language, whether it is sure, and the text.
    pub fn finish(self) -> Result<(String, bool, Transcript), String> {
        match self {
            Self::Fixed(code, dictation) => Ok((code.into(), true, dictation.finish())),
            Self::Detecting(dictation) => {
                let (code, sure, transcript) = dictation.finish()?;
                Ok((code.into(), sure, transcript))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn models() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models")
    }

    fn no_words(_: &str) -> Vec<String> {
        Vec::new()
    }

    #[test]
    fn detects_only_with_two_languages_and_no_language_shortcut() {
        let one = Loaded::new(&models(), &["en".into()]).expect("models missing: run scripts/get-models.sh");
        let engines = one.engines();
        assert!(one.detector.is_none());
        assert!(matches!(one.dictate(&engines, None, &no_words), Ok(Active::Fixed("en", _))));

        let two = Loaded::new(&models(), &["en".into(), "ru".into(), "bn".into()]).unwrap();
        let engines = two.engines();
        assert_eq!(two.engines.len(), 2, "English and Russian share a model");
        assert_eq!(engines.len(), 3);
        assert!(matches!(two.dictate(&engines, None, &no_words), Ok(Active::Detecting(_))));
        assert!(matches!(two.dictate(&engines, Some("bn"), &no_words), Ok(Active::Fixed("bn", _))));
        assert!(two.dictate(&engines, Some("ja"), &no_words).is_err());
    }
}
