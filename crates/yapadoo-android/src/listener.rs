//! The thread that recognizes speech. It loads the models when a dictation starts and drops them when nobody has
//! talked for a while, so that Yapadoo takes next to no memory in between.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use yapadoo_core::Transcript;
use yapadoo_core::learn::{self, Lesson};
use yapadoo_core::loaded::Loaded;
use yapadoo_store::lessons::listen_for;

/// Loading takes a fraction of a second, but several dictations in a row shouldn't each have to wait for it.
const KEEP_LOADED: Duration = Duration::from_secs(60);

/// What to listen for.
#[derive(Clone, Default)]
pub struct Plan {
    pub languages: Vec<String>,
    /// `None` detects which one is spoken.
    pub only: Option<String>,
    pub words: Vec<String>,
    pub lessons: Vec<Lesson>,
    /// Whether to keep the filler words.
    pub fillers: bool,
}

impl Plan {
    fn heard(&self, transcript: Transcript, language: String, or: Option<String>) -> Heard {
        let text = if self.fillers { transcript.raw } else { transcript.clean };
        Heard {
            text: learn::apply(&self.lessons, &text, &language),
            language,
            or,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub text: String,
    pub language: String,
    /// Another language it may have been, if there was too little speech to be sure.
    pub or: Option<String>,
}

enum Job {
    Start(Plan),
    Push(Vec<f32>),
    Finish(Sender<Result<Heard, String>>),
    Cancel,
    /// Recognize the last dictation again, as this plan says.
    Redo(Plan, Sender<Result<Heard, String>>),
}

pub struct Listener {
    models: PathBuf,
    jobs: Mutex<Sender<Job>>,
}

impl Listener {
    pub fn new(models: PathBuf) -> Self {
        let jobs = Mutex::new(spawn(models.clone()));
        Self { models, jobs }
    }

    pub fn start(&self, plan: Plan) {
        self.send(Job::Start(plan));
    }

    pub fn push(&self, samples: Vec<f32>) {
        self.send(Job::Push(samples));
    }

    pub fn cancel(&self) {
        self.send(Job::Cancel);
    }

    pub fn finish(&self) -> Result<Heard, String> {
        self.ask(Job::Finish)
    }

    pub fn redo(&self, plan: Plan) -> Result<Heard, String> {
        self.ask(|reply| Job::Redo(plan, reply))
    }

    fn ask(&self, job: impl FnOnce(Sender<Result<Heard, String>>) -> Job) -> Result<Heard, String> {
        let (reply, answer) = channel();
        self.send(job(reply));
        answer
            .recv()
            .unwrap_or_else(|_| Err("Yapadoo couldn’t understand that. Try again.".into()))
    }

    fn send(&self, job: Job) {
        let mut jobs = self.jobs.lock().unwrap_or_else(|broken| broken.into_inner());
        if let Err(unsent) = jobs.send(job) {
            // The thread crashed on an earlier dictation. That one is lost, but not the ones after it.
            *jobs = spawn(self.models.clone());
            let _ = jobs.send(unsent.0);
        }
    }
}

fn spawn(models: PathBuf) -> Sender<Job> {
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("listener".into())
        .spawn(move || run(&models, &rx))
        .expect("the system can start a thread");
    tx
}

/// Someone is waiting for the words, so this goes before what other apps do in the background. The threads that the
/// recognizer starts inherit it.
#[cfg(target_os = "android")]
fn hurry() {
    unsafe extern "C" {
        fn setpriority(which: i32, who: u32, priority: i32) -> i32;
    }
    // SAFETY: a plain system call about the calling thread. If Android refuses, everything stays as it was.
    unsafe { setpriority(0, 0, -8) };
}

#[cfg(not(target_os = "android"))]
fn hurry() {}

fn run(folder: &std::path::Path, jobs: &Receiver<Job>) {
    hurry();
    let mut loaded: Option<Loaded> = None;
    // The audio of the last dictation, if its language may be wrong.
    let mut last = Vec::new();
    loop {
        let job = match jobs.recv_timeout(KEEP_LOADED) {
            Ok(job) => job,
            Err(RecvTimeoutError::Timeout) => {
                (loaded, last) = (None, Vec::new());
                match jobs.recv() {
                    Ok(job) => job,
                    Err(_) => return,
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let (plan, redo) = match job {
            Job::Start(plan) => (plan, None),
            Job::Redo(plan, reply) => (plan, Some(reply)),
            Job::Finish(reply) => {
                let _ = reply.send(Err("Nothing was being said".into()));
                continue;
            }
            Job::Push(_) | Job::Cancel => continue,
        };
        if loaded.as_ref().is_none_or(|loaded| loaded.codes != plan.languages) {
            loaded = None;
            match Loaded::new(folder, &plan.languages) {
                Ok(models) => loaded = Some(models),
                Err(error) => {
                    fail(jobs, redo, error);
                    continue;
                }
            }
        }
        let Some(loaded) = &loaded else { continue };
        let result = match redo {
            Some(reply) => {
                let samples = std::mem::take(&mut last);
                let _ = reply.send(recognize(loaded, &plan, &samples));
                Ok(())
            }
            None => listen(loaded, &plan, jobs, &mut last),
        };
        if let Err(error) = result {
            fail(jobs, None, error);
        }
    }
}

/// Tells whoever waits for the text what went wrong.
fn fail(jobs: &Receiver<Job>, waiting: Option<Sender<Result<Heard, String>>>, error: String) {
    if let Some(reply) = waiting {
        let _ = reply.send(Err(error));
        return;
    }
    while let Ok(job) = jobs.recv() {
        match job {
            Job::Push(_) => {}
            Job::Finish(reply) => {
                let _ = reply.send(Err(error));
                return;
            }
            _ => return,
        }
    }
}

fn recognize(loaded: &Loaded, plan: &Plan, samples: &[f32]) -> Result<Heard, String> {
    let words = |language: &str| listen_for(&plan.words, &plan.lessons, language);
    let engines = loaded.engines();
    let mut active = loaded.dictate(&engines, plan.only.as_deref(), &words)?;
    active.push(samples)?;
    let (language, _, transcript) = active.finish()?;
    Ok(plan.heard(transcript, language, None))
}

/// Recognizes while the audio comes in, until the user is done.
fn listen(loaded: &Loaded, plan: &Plan, jobs: &Receiver<Job>, last: &mut Vec<f32>) -> Result<(), String> {
    last.clear();
    let words = |language: &str| listen_for(&plan.words, &plan.lessons, language);
    let engines = loaded.engines();
    let mut active = loaded.dictate(&engines, plan.only.as_deref(), &words)?;
    loop {
        match jobs.recv() {
            Ok(Job::Push(samples)) => {
                active.push(&samples)?;
                // Only a short dictation may need to be done over.
                if !active.is_sure() {
                    last.extend(samples);
                }
            }
            Ok(Job::Finish(reply)) => {
                let result = active.finish().map(|(language, sure, transcript)| {
                    let or = loaded.codes.iter().find(|code| !sure && **code != language).cloned();
                    plan.heard(transcript, language, or)
                });
                let _ = reply.send(result);
                return Ok(());
            }
            Ok(_) | Err(_) => {
                last.clear();
                return Ok(());
            }
        }
    }
}
