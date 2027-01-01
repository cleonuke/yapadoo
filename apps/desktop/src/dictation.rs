//! The thread that listens and recognizes. It owns the models, so they stay loaded between dictations.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use yapadoo_core::detect::{AutoDictation, Detector};
use yapadoo_core::languages::{DETECTOR_FILE, VAD_FILE, language};
use yapadoo_core::progress::{LEVELS, has_spaces};
use yapadoo_core::{Dictation, Engine, SAMPLE_RATE, Words, learn};

use crate::audio::{Microphone, Problem};
use crate::insert::{Inserted, Target, insert};
use crate::lessons::{listen_for, mark_used};
use crate::overlay::{self, Action, Notice};
use crate::permissions::{self, Permission};
use crate::sound::{self, Sound};
use crate::{Yapadoo, cased, keys, tray};

/// People let go of the key while still finishing the last word.
const TAIL: Duration = Duration::from_millis(200);
/// In case the system never reports the key coming up.
const LONGEST: Duration = Duration::from_secs(10 * 60);
/// Holding the key for less than this was a tap.
const TAP: Duration = Duration::from_millis(400);

pub enum Command {
    /// Use these languages from now on.
    Load(Vec<String>),
    /// The key went down. `None` listens for whatever the settings say.
    Start {
        language: Option<String>,
        at: Instant,
        /// Whether letting go ends it.
        hold: bool,
    },
    /// The key came up, or was pressed again.
    Stop(Instant),
    /// Forget what was said. `quiet` if the user never meant to dictate.
    Cancel { quiet: bool },
    /// Replace the last dictation by what it is in this language.
    Redo(String),
}

/// What the overlay shows. The words themselves only appear in the app being dictated into, once the key comes up.
#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum Status {
    Starting,
    Listening {
        /// Loudness, 0 to 1.
        level: f32,
    },
    Finishing,
}

pub fn spawn(app: AppHandle, models: PathBuf) -> Sender<Command> {
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("dictation".into())
        .spawn(move || run(&app, &models, &rx))
        .expect("the system can start a thread");
    tx
}

/// The last dictation, in case its language was detected wrong.
struct Last {
    samples: Vec<f32>,
    language: String,
    text: String,
    target: Target,
}

fn run(app: &AppHandle, folder: &Path, commands: &Receiver<Command>) {
    let mut loaded = Err("Choose a language first".to_string());
    let mut last: Option<Last> = None;
    let mut postponed = None;
    while let Some(command) = postponed.take().or_else(|| commands.recv().ok()) {
        let result = match command {
            Command::Load(codes) => {
                loaded = Loaded::new(folder, &codes);
                last = None;
                continue;
            }
            Command::Stop(_) | Command::Cancel { .. } => continue,
            Command::Start { language, at, hold } => {
                let target = Target::current();
                overlay::show(app, false);
                let outcome = match &loaded {
                    Ok(loaded) => listen(app, loaded, language, at, hold, commands, &mut postponed),
                    Err(error) => Err(Notice::new(error.clone()).with(cased("Open Yapadoo"), Action::Open("Languages".into()))),
                };
                keys::set_recording(app, false);
                match outcome {
                    Ok(Outcome::Heard(heard)) => finish(app, heard, target, &mut last),
                    Ok(Outcome::Tapped) => Err(Notice::new("Keep holding while you talk")),
                    Ok(Outcome::Canceled) => Err(Notice::new("Canceled, nothing typed")),
                    Ok(Outcome::Dropped) => Ok(()),
                    Err(notice) => Err(notice),
                }
            }
            Command::Redo(code) => match (&loaded, last.take()) {
                (Ok(loaded), Some(previous)) => {
                    overlay::show(app, false);
                    redo(app, loaded, previous, &code)
                }
                _ => continue,
            },
        };
        // The window's practice screen wants to know as well.
        let _ = app.emit("dictated", result.is_ok());
        match result {
            Ok(()) => overlay::hide_after(app, Duration::ZERO),
            Err(notice) => overlay::notify(app, notice),
        }
    }
}

enum Outcome {
    Heard(Heard),
    Tapped,
    Canceled,
    /// The user never meant to dictate.
    Dropped,
}

struct Heard {
    language: String,
    text: String,
    samples: Vec<f32>,
    /// Another language it may have been, if there was too little speech to be sure.
    or: Option<String>,
}

/// Record and recognize until the key comes up.
fn listen(
    app: &AppHandle,
    loaded: &Loaded,
    language: Option<String>,
    pressed_at: Instant,
    hold: bool,
    commands: &Receiver<Command>,
    postponed: &mut Option<Command>,
) -> Result<Outcome, Notice> {
    show(app, Status::Starting);
    let settings = app.state::<Yapadoo>().settings().clone();
    let lessons = app.state::<Yapadoo>().lessons.all();
    let words = |language: &str| listen_for(&settings.words, &lessons, language);
    let engines = loaded.engines();
    if permissions::microphone() != Permission::Granted {
        return Err(describe(Problem::Blocked));
    }
    // First, to miss as little as possible: what it hears waits in `audio`.
    let (microphone, audio) = Microphone::open().map_err(describe)?;
    keys::set_recording(app, true);
    let mut active = loaded.dictate(&engines, language.or(settings.only.clone()).as_deref(), &words)?;
    if settings.sounds {
        sound::play(Sound::Start);
    }
    let mut microphone = Some(microphone);
    let mut kept = Vec::new();
    let mut stop_at = Instant::now() + LONGEST;
    let mut stopping = false;
    let mut last_shown = None;
    loop {
        match commands.try_recv() {
            Ok(Command::Stop(at)) if !stopping => {
                if hold && at.duration_since(pressed_at) < TAP {
                    return Ok(Outcome::Tapped);
                }
                stopping = true;
                stop_at = Instant::now() + TAIL;
            }
            Ok(Command::Cancel { quiet }) if !stopping => return Ok(if quiet { Outcome::Dropped } else { Outcome::Canceled }),
            Ok(command @ (Command::Load(_) | Command::Start { .. })) => *postponed = Some(command),
            Ok(_) | Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => return Err("Yapadoo is closing".to_string().into()),
        }
        if microphone.is_some() && Instant::now() >= stop_at {
            // Ends `audio` once everything already recorded has been read.
            microphone = None;
            // A press from here on is a new dictation, which waits in `commands`.
            if postponed.is_none() {
                keys::set_recording(app, false);
            }
            if settings.sounds {
                sound::play(Sound::Stop);
            }
            show(app, Status::Finishing);
        }
        match audio.recv_timeout(Duration::from_millis(20)) {
            Ok(samples) => {
                active.push(&samples)?;
                // Only a short dictation may need to be done over.
                if !active.is_sure() {
                    kept.extend_from_slice(&samples);
                }
                if microphone.is_some() && last_shown.is_none_or(|at: Instant| at.elapsed() > Duration::from_millis(50)) {
                    last_shown = Some(Instant::now());
                    show(app, Status::Listening { level: loudness(&samples) });
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                let (language, sure, text) = active.finish()?;
                let or = loaded.codes.iter().find(|code| !sure && **code != language).cloned();
                return Ok(Outcome::Heard(Heard {
                    text: learn::apply(&lessons, &text, &language),
                    language,
                    samples: kept,
                    or,
                }));
            }
        }
    }
}

fn describe(problem: Problem) -> Notice {
    match problem {
        Problem::Missing => Notice::new("No microphone found").with(cased("Sound Settings"), Action::Sound),
        Problem::Blocked => Notice::new("Microphone is off for Yapadoo").with(cased("Turn On…"), Action::Microphone),
        Problem::Other(text) => Notice::new(text),
    }
}

/// Counts, saves and types what was heard. An error is something to tell the user, even if all went well.
fn finish(app: &AppHandle, heard: Heard, target: Target, last: &mut Option<Last>) -> Result<(), Notice> {
    let text = heard.text;
    if text.is_empty() {
        return Err(Notice::new("Didn’t hear anything"));
    }
    // Before pasting, so that the text isn't lost if that goes wrong.
    let level = record(app, &text, &heard.language);
    *last = heard.or.is_some().then(|| Last {
        samples: heard.samples,
        language: heard.language.clone(),
        text: text.clone(),
        target,
    });
    put(app, &text, &heard.language, false)?;
    if let Some(level) = level {
        return Err(level);
    }
    match &heard.or {
        Some(other) => {
            let label = format!("Redo in {}", native(other));
            Err(Notice::new(format!("Typed in {}", native(&heard.language))).with(label, Action::Redo(other.clone())))
        }
        None => Ok(()),
    }
}

fn redo(app: &AppHandle, loaded: &Loaded, previous: Last, code: &str) -> Result<(), Notice> {
    show(app, Status::Finishing);
    let settings = app.state::<Yapadoo>().settings().clone();
    let lessons = app.state::<Yapadoo>().lessons.all();
    let words = |language: &str| listen_for(&settings.words, &lessons, language);
    let engines = loaded.engines();
    let mut active = loaded.dictate(&engines, Some(code), &words)?;
    active.push(&previous.samples)?;
    let (.., text) = active.finish()?;
    let text = learn::apply(&lessons, &text, code);
    if text.is_empty() {
        return Err(Notice::new(format!("Didn’t hear any {}", native(code))));
    }
    if let Err(error) = app.state::<Yapadoo>().history.take_back(&previous.text, &previous.language) {
        eprintln!("history: {error}");
    }
    record(app, &text, code);
    previous.target.activate();
    put(app, &text, code, true)
}

/// Types the text into the active app.
fn put(app: &AppHandle, text: &str, language: &str, replacing: bool) -> Result<(), Notice> {
    let keys = if cfg!(target_os = "macos") { "⌘ V" } else { "Ctrl + V" };
    match insert(app, &with_space(text, language), replacing) {
        Ok(Inserted::Pasted) => Ok(()),
        Ok(Inserted::CopiedOnly) => {
            Err(Notice::new(format!("Copied, press {keys} to paste")).with(cased("Turn On…"), Action::Accessibility))
        }
        Ok(Inserted::Blocked) => Err(Notice::new("Windows blocks typing in this app").with(cased("Copy Text"), Action::Copy)),
        Err(error) => {
            eprintln!("insert: {error}");
            Err(Notice::new("Yapadoo couldn’t type that").with(cased("Copy Text"), Action::Copy))
        }
    }
}

fn native(code: &str) -> &str {
    language(code).map_or(code, |l| l.native)
}

/// Adds the text to the history and word count. Returns the news if a new level was reached just now.
fn record(app: &AppHandle, text: &str, language: &str) -> Option<Notice> {
    let state = app.state::<Yapadoo>();
    let settings = state.settings().clone();
    let level = state.history.add(text, language, settings.keep_history).unwrap_or_else(|error| {
        eprintln!("history: {error}");
        None
    });
    *state.last.lock().expect("no code panics while holding this") = Some(text.into());
    let mut words = settings.words.clone();
    mark_used(&mut words, text);
    if words != settings.words {
        state.reorder_words(words);
    }
    tray::refresh(app);
    let _ = app.emit("progress", ());
    level.filter(|_| settings.levels).map(|level| Notice {
        cheerful: true,
        ..Notice::new(level_news(LEVELS[level].0))
    })
}

fn level_news(name: &str) -> String {
    match name {
        "Yapper" | "Big Yapper" | "Storyteller" => format!("You’re a {name} now"),
        "Chatty" | "Nonstop" | "Unmuted" => format!("You’re {name} now"),
        _ => format!("You reached {name}"),
    }
}

fn show(app: &AppHandle, status: Status) {
    let _ = app.emit("dictation", status);
}

/// Ends with a space, so that the next dictation doesn't run into this one.
fn with_space(text: &str, language: &str) -> String {
    if has_spaces(language) { format!("{text} ") } else { text.into() }
}

struct Loaded {
    /// By file name, because several languages can share one model.
    engines: Vec<(String, Engine)>,
    codes: Vec<String>,
    /// Only with two or more languages: with one there is nothing to detect.
    detector: Option<Detector>,
}

impl Loaded {
    fn new(folder: &Path, codes: &[String]) -> Result<Self, String> {
        let vad = folder.join(VAD_FILE);
        let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4));
        let mut engines: Vec<(String, Engine)> = Vec::new();
        for code in codes {
            let file = language(code).ok_or_else(|| format!("unknown language {code}"))?.pack().file();
            if !engines.iter().any(|(name, _)| *name == file) {
                let engine = Engine::load(&folder.join(&file), &vad, threads)?;
                engines.push((file, engine));
            }
        }
        if engines.is_empty() {
            return Err("Choose a language first".into());
        }
        let detector = if codes.len() > 1 {
            Some(Detector::load(&folder.join(DETECTOR_FILE), &vad)?)
        } else {
            None
        };
        Ok(Self {
            engines,
            codes: codes.to_vec(),
            detector,
        })
    }

    /// The chosen languages, each with the engine that recognizes it.
    fn engines(&self) -> Vec<(&str, &Engine)> {
        let engine = |code: &str| {
            let file = language(code)?.pack().file();
            self.engines.iter().find(|(name, _)| *name == file).map(|(_, engine)| engine)
        };
        self.codes.iter().filter_map(|code| Some((code.as_str(), engine(code)?))).collect()
    }

    fn dictate<'a>(&'a self, engines: &'a [(&'a str, &'a Engine)], wanted: Option<&str>, words: Words<'a>) -> Result<Active<'a>, String> {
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

enum Active<'a> {
    Fixed(&'a str, Box<Dictation<'a>>),
    Detecting(Box<AutoDictation<'a>>),
}

impl Active<'_> {
    /// Whether the language was chosen by the user, or detected from enough speech.
    fn is_sure(&self) -> bool {
        match self {
            Self::Fixed(..) => true,
            Self::Detecting(dictation) => dictation.is_sure(),
        }
    }

    fn push(&mut self, samples: &[f32]) -> Result<(), String> {
        match self {
            Self::Fixed(_, dictation) => dictation.push(samples),
            Self::Detecting(dictation) => dictation.push(samples)?,
        }
        Ok(())
    }

    /// Returns the language, whether it is sure, and the text.
    fn finish(self) -> Result<(String, bool, String), String> {
        match self {
            Self::Fixed(code, dictation) => Ok((code.into(), true, dictation.finish().clean)),
            Self::Detecting(dictation) => {
                let (code, sure, transcript) = dictation.finish()?;
                Ok((code.into(), sure, transcript.clean))
            }
        }
    }
}

/// 0 for a quiet room (-55 dB), 1 for loud speech (-15 dB).
fn loudness(samples: &[f32]) -> f32 {
    let recent = &samples[samples.len().saturating_sub(SAMPLE_RATE as usize / 20)..];
    let power = recent.iter().map(|s| s * s).sum::<f32>() / recent.len().max(1) as f32;
    ((10.0 * power.max(1e-10).log10() + 55.0) / 40.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn separates_dictations_with_a_space_where_the_language_uses_them() {
        assert_eq!(with_space("Hello.", "en"), "Hello. ");
        assert_eq!(with_space("こんにちは。", "ja"), "こんにちは。");
    }

    #[test]
    fn loudness_stays_in_range() {
        assert_eq!(loudness(&[]), 0.0);
        assert_eq!(loudness(&[0.0; 800]), 0.0);
        assert_eq!(loudness(&[1.0; 800]), 1.0);
    }
}
