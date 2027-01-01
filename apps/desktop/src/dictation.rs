//! The thread that listens and recognizes. It owns the models, so they stay loaded between dictations.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::{Duration, Instant};

use yapadoo_core::Transcript;
use yapadoo_core::languages::language;
use yapadoo_core::learn;
use yapadoo_core::loaded::Loaded;
use yapadoo_core::progress::{LEVELS, has_spaces};
use yapadoo_store::lessons::{listen_for, mark_used};

use crate::audio::{Microphone, Problem};
use crate::insert::{Inserted, Target, insert};
use crate::overlay::{self, Action, Notice};
use crate::permissions::{self, Permission};
use crate::sound::{self, Sound};
use crate::ui::Listening;
use crate::{App, cased, change_settings, keys, tray, window};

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

pub fn spawn(app: App, models: PathBuf, commands: Receiver<Command>) {
    std::thread::Builder::new()
        .name("dictation".into())
        .spawn(move || run(&app, &models, &commands))
        .expect("the system can start a thread");
}

/// The last dictation, in case its language was detected wrong.
struct Last {
    samples: Vec<f32>,
    language: String,
    text: String,
    target: Target,
}

fn run(app: &App, folder: &Path, commands: &Receiver<Command>) {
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
        window::dictated();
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
    transcript: Transcript,
    samples: Vec<f32>,
    /// Another language it may have been, if there was too little speech to be sure.
    or: Option<String>,
}

/// Record and recognize until the key comes up.
fn listen(
    app: &App,
    loaded: &Loaded,
    language: Option<String>,
    pressed_at: Instant,
    hold: bool,
    commands: &Receiver<Command>,
    postponed: &mut Option<Command>,
) -> Result<Outcome, Notice> {
    window::show_state(Listening::Starting);
    let settings = app.settings().clone();
    let lessons = app.lessons.all();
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
    let mut shown = false;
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
            window::show_state(Listening::Finishing);
        }
        match audio.recv_timeout(Duration::from_millis(20)) {
            Ok(samples) => {
                active.push(&samples)?;
                // Only a short dictation may need to be done over.
                if !active.is_sure() {
                    kept.extend_from_slice(&samples);
                }
                if microphone.is_some() && !shown {
                    shown = true;
                    window::show_state(Listening::Listening);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                let (language, sure, transcript) = active.finish()?;
                let or = loaded.codes.iter().find(|code| !sure && **code != language).cloned();
                return Ok(Outcome::Heard(Heard {
                    language,
                    transcript,
                    samples: kept,
                    or,
                }));
            }
        }
    }
}

/// The text to paste: what was heard, corrected and in the style for the app it goes to.
fn tidy(app: &App, transcript: &Transcript, language: &str, target: &Target) -> String {
    let settings = app.settings().clone();
    let lessons = app.lessons.all();
    let post = &settings.post;
    let heard = if post.fillers { &transcript.clean } else { &transcript.raw };
    let names: Vec<String> = settings
        .words
        .iter()
        .chain(lessons.iter().map(|lesson| &lesson.meant))
        .cloned()
        .collect();
    let front = target.app.as_ref().map(|front| front.id.as_str());
    post.apply(&learn::apply(&lessons, heard, language), language, front, &names)
}

fn describe(problem: Problem) -> Notice {
    match problem {
        Problem::Missing => Notice::new("No microphone found").with(cased("Sound Settings"), Action::Sound),
        Problem::Blocked => Notice::new("Microphone is off for Yapadoo").with(cased("Turn On…"), Action::Microphone),
        Problem::Other(text) => Notice::new(text),
    }
}

/// Counts, saves and types what was heard. An error is something to tell the user, even if all went well.
fn finish(app: &App, heard: Heard, target: Target, last: &mut Option<Last>) -> Result<(), Notice> {
    let text = tidy(app, &heard.transcript, &heard.language, &target);
    if text.is_empty() {
        return Err(Notice::new("Didn’t hear anything"));
    }
    if let Some(front) = &target.app
        && app.settings().post.clone().used(&front.id, &front.name)
        && let Err(error) = change_settings(app, |settings| {
            settings.post.used(&front.id, &front.name);
        })
    {
        eprintln!("settings: {error}");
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

fn redo(app: &App, loaded: &Loaded, previous: Last, code: &str) -> Result<(), Notice> {
    window::show_state(Listening::Finishing);
    let settings = app.settings().clone();
    let lessons = app.lessons.all();
    let words = |language: &str| listen_for(&settings.words, &lessons, language);
    let engines = loaded.engines();
    let mut active = loaded.dictate(&engines, Some(code), &words)?;
    active.push(&previous.samples)?;
    let (.., transcript) = active.finish()?;
    let text = tidy(app, &transcript, code, &previous.target);
    if text.is_empty() {
        return Err(Notice::new(format!("Didn’t hear any {}", native(code))));
    }
    if let Err(error) = app.history.take_back(&previous.text, &previous.language) {
        eprintln!("history: {error}");
    }
    record(app, &text, code);
    previous.target.activate();
    put(app, &text, code, true)
}

/// Types the text into the active app.
fn put(app: &App, text: &str, language: &str, replacing: bool) -> Result<(), Notice> {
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
fn record(app: &App, text: &str, language: &str) -> Option<Notice> {
    // "New line" alone.
    if text.trim().is_empty() {
        return None;
    }
    let state = app;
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
    window::refresh();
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

/// Ends with a space, so that the next dictation doesn't run into this one.
fn with_space(text: &str, language: &str) -> String {
    if has_spaces(language) && !text.ends_with('\n') {
        format!("{text} ")
    } else {
        text.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_dictations_with_a_space_where_the_language_uses_them() {
        assert_eq!(with_space("Hello.", "en"), "Hello. ");
        assert_eq!(with_space("Hello.\n", "en"), "Hello.\n");
        assert_eq!(with_space("こんにちは。", "ja"), "こんにちは。");
    }
}
