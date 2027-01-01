//! Yapadoo for Windows, Mac and Linux: hold a key, talk, and the text appears in the app you're using.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod dictation;
mod front;
mod insert;
mod keys;
mod local;
mod login;
mod models;
mod moving;
mod overlay;
mod permissions;
mod settings;
mod setup;
mod single;
mod sound;
mod sys;
mod tray;
mod ui;
mod updates;
mod window;

use std::ops::Deref;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use yapadoo_core::languages::language;
use yapadoo_core::learn;

use dictation::Command;
use keys::Keys;
use overlay::{Action, Notice, notify};
use permissions::Permission;
use settings::Settings;
use updates::Updates;
use yapadoo_store::history::{Entry, History};
use yapadoo_store::lessons::Lessons;

/// Passed when the system starts the app at login, so that no window opens.
const BACKGROUND: &str = "--background";
/// Deletes everything this user saved, instead of starting.
const ERASE: &str = "--erase";

/// Everything but the windows. Cheap to clone.
#[derive(Clone)]
struct App(Arc<Yapadoo>);

impl Deref for App {
    type Target = Yapadoo;

    fn deref(&self) -> &Yapadoo {
        &self.0
    }
}

struct Yapadoo {
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    models: PathBuf,
    history: History,
    lessons: Lessons,
    updates: Updates,
    dictation: Sender<Command>,
    keys: Keys,
    clipboard: Mutex<Option<arboard::Clipboard>>,
    /// The text of the last dictation since the app started.
    last: Mutex<Option<String>>,
    downloading: AtomicBool,
    /// The languages of the last download, in case it has to be tried again.
    wanted: Mutex<Vec<String>>,
}

impl Yapadoo {
    fn settings(&self) -> MutexGuard<'_, Settings> {
        self.settings.lock().expect("no code panics while holding the settings")
    }
}

impl Yapadoo {
    /// Saves a new order of the user's words. The window isn't told, because it may be where the text is about to go.
    fn reorder_words(&self, words: Vec<String>) {
        let mut settings = self.settings();
        // Unless they were changed in the meantime.
        if settings.words.len() == words.len() && settings.words.iter().all(|word| words.contains(word)) {
            settings.words = words;
            if let Err(error) = settings.save(&self.settings_path) {
                eprintln!("settings: {error}");
            }
        }
    }
}

/// Button and menu labels are written like Mac and GNOME ones. Windows only capitalizes the first word.
fn cased(label: &str) -> String {
    match label.split_once(' ') {
        Some((first, rest)) if cfg!(windows) => format!("{first} {}", rest.to_lowercase().replace("yapadoo", "Yapadoo")),
        _ => label.into(),
    }
}

/// Whether the chosen languages are downloaded.
fn is_ready(state: &Yapadoo) -> bool {
    let settings = state.settings();
    let codes: Vec<&str> = settings.languages.iter().map(String::as_str).collect();
    !codes.is_empty() && models::missing(&state.models, &codes).is_empty()
}

/// Downloads what `codes` need and switches to them. If the download fails, the previous languages keep working.
fn choose_languages(app: &App, codes: &[String]) -> Result<(), String> {
    if codes.is_empty() || codes.iter().any(|code| language(code).is_none()) {
        return Err("Choose at least one language.".into());
    }
    if app.downloading.swap(true, Ordering::SeqCst) {
        return Err("A download is already running.".into());
    }
    *app.wanted.lock().expect("no code panics while holding this") = codes.to_vec();
    let result = switch_languages(app, codes);
    app.downloading.store(false, Ordering::SeqCst);
    if result.is_err() && !window::IS_OPEN.load(Ordering::SeqCst) {
        let missing = |code: &&String| !models::missing(&app.models, &[code]).is_empty();
        let mut stopped = codes.iter().filter(missing).filter_map(|code| language(code));
        let name = match (stopped.next(), stopped.next()) {
            (Some(one), None) => one.native,
            _ => "Language",
        };
        notify(
            app,
            Notice::new(format!("{name} download stopped")).with(cased("Try Again"), Action::Retry),
        );
    }
    result
}

fn switch_languages(app: &App, codes: &[String]) -> Result<(), String> {
    let names: Vec<&str> = codes.iter().map(String::as_str).collect();
    let mut last = None;
    models::fetch(&app.models, &names, |done, total| {
        if done == total || last.is_none_or(|at: Instant| at.elapsed() > Duration::from_millis(100)) {
            last = Some(Instant::now());
            window::download_progress(done, total);
        }
    })?;
    let settings = change_settings(app, |settings| settings.set_languages(codes.to_vec()))?;
    // A key that another app has taken is no reason to refuse a language. The window shows the problem.
    let _ = keys::apply(app, &settings);
    let _ = app.dictation.send(Command::Load(codes.to_vec()));
    Ok(())
}

/// Deletes the models of removed languages. Until then, removing one can be undone without another download.
fn delete_unused_models(app: &App) {
    let codes = app.settings().languages.clone();
    if !codes.is_empty() && !app.downloading.load(Ordering::SeqCst) {
        models::remove_unused(&app.models, &codes.iter().map(String::as_str).collect::<Vec<_>>());
    }
}

/// Changes and saves the settings. If saving fails, nothing changes.
fn change_settings(app: &App, change: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
    let changed = {
        let mut settings = app.settings();
        let mut changed = settings.clone();
        change(&mut changed);
        changed.save(&app.settings_path)?;
        *settings = changed.clone();
        changed
    };
    tray::refresh(app);
    window::refresh();
    Ok(changed)
}

/// What a shortcut is for.
#[derive(Clone)]
enum Use {
    Talk,
    /// Another one for the same.
    AlsoTalk,
    /// One that skips detection, by language code.
    Language(String),
}

/// Changes a shortcut. Without `keys`, the main one goes back to the default and the others are removed. If the new
/// shortcut doesn't work, nothing changes.
fn set_shortcut(app: &App, what: Use, keys: Option<String>) -> Result<(), String> {
    let old = app.settings().clone();
    let mut new = old.clone();
    match (what, keys) {
        (Use::Talk, keys) => new.shortcut = keys.unwrap_or_else(|| settings::DEFAULT_SHORTCUT.into()),
        (Use::AlsoTalk, keys) => new.second_shortcut = keys,
        (Use::Language(code), Some(keys)) => {
            new.language_shortcuts.insert(code, keys);
        }
        (Use::Language(code), None) => {
            new.language_shortcuts.remove(&code);
        }
    }
    let result = keys::apply(app, &new).and_then(|()| {
        change_settings(app, |settings| {
            settings.shortcut = new.shortcut;
            settings.second_shortcut = new.second_shortcut;
            settings.language_shortcuts = new.language_shortcuts;
        })
    });
    if result.is_err() {
        let _ = keys::apply(app, &old);
    }
    result.map(|_| ())
}

/// The practice button in the setup. Works like the key.
fn talk(app: &App, on: bool) {
    let _ = app.dictation.send(if on {
        Command::Start {
            language: None,
            at: Instant::now(),
            hold: true,
        }
    } else {
        Command::Stop(Instant::now())
    });
}

/// The button on the overlay.
fn act(app: &App, action: Action) {
    // Something else may take over the overlay right away.
    overlay::hide_after(app, Duration::ZERO);
    match action {
        Action::Copy => copy_last(app),
        Action::Redo(code) => {
            let _ = app.dictation.send(Command::Redo(code));
        }
        Action::Retry => {
            let codes = app.wanted.lock().expect("no code panics while holding this").clone();
            let app = app.clone();
            std::thread::spawn(move || {
                let _ = choose_languages(&app, &codes);
            });
        }
        Action::Microphone => request_microphone(),
        Action::Sound => permissions::open_sound_settings(),
        Action::Accessibility => permissions::request_accessibility(),
        Action::Open(pane) => show_window(&pane),
    }
}

fn copy_last(app: &App) {
    let last = app.last.lock().expect("no code panics while holding this").clone();
    if let Some(text) = last {
        let _ = insert::copy_for_user(app, &text);
    }
}

/// Corrects an entry, and learns from it. Returns the words that were learned.
fn correct_entry(state: &Yapadoo, entry: &Entry, text: String) -> Result<Vec<String>, String> {
    state.history.correct(entry, &text)?;
    let mut others = state.history.entries()?;
    let corrected = Entry { text, ..entry.clone() };
    if let Some(place) = others.iter().rposition(|other| *other == corrected) {
        others.remove(place);
    }
    let others: Vec<&str> = others
        .iter()
        .filter(|other| learn::mix(&other.language, &entry.language))
        .map(|other| other.text.as_str())
        .collect();
    let learned = state.lessons.learn(&entry.text, &corrected.text, &entry.language, &others)?;
    Ok(learned.into_iter().map(|lesson| lesson.meant).collect())
}

fn request_microphone() {
    permissions::request_microphone(window::refresh);
}

/// Tries the microphone where the system has no way to ask for it. Some only find out when it's used.
fn check_microphone() -> Result<(), String> {
    match audio::Microphone::open() {
        Ok(_) => Ok(()),
        Err(audio::Problem::Missing) => Err("No microphone found. Connect one and try again.".into()),
        Err(audio::Problem::Blocked) => {
            request_microphone();
            Err("Turn on microphone access for desktop apps, then come back.".into())
        }
        Err(audio::Problem::Other(text)) => Err(format!("{text}.")),
    }
}

/// Also in the tray menu, but some Linux desktops have no tray.
fn quit() {
    let _ = slint::quit_event_loop();
}

/// Closes Yapadoo and deletes everything it saved. A second process does that, because Windows keeps open files.
fn erase_soon() -> Result<(), String> {
    login::set(false)?;
    let app = match std::env::var_os("APPIMAGE") {
        Some(image) => image.into(),
        None => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    std::process::Command::new(app).arg(ERASE).spawn().map_err(|e| e.to_string())?;
    quit();
    Ok(())
}

/// Waits for the other Yapadoo to close, and deletes the files.
fn erase() -> std::io::Result<()> {
    for _ in 0..100 {
        if single::is_first(|| {}) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let Some(folders) = Folders::find() else { return Ok(()) };
    let all = [folders.settings, folders.data, folders.roaming].into_iter().chain(folders.caches);
    let mut result = Ok(());
    for folder in all.filter(|folder| folder.exists()) {
        result = result.and(std::fs::remove_dir_all(folder));
    }
    single::let_go();
    result
}

/// Opens the window at one of its panes.
fn show_window(pane: &str) {
    let pane = pane.to_string();
    window::with(move |ui| ui.open(&pane));
}

/// Where the system wants an app's files.
struct Folders {
    settings: PathBuf,
    /// For what belongs to this computer.
    data: PathBuf,
    /// Where Windows keeps what follows the user to other computers. Elsewhere the same as `data`.
    roaming: PathBuf,
    caches: Vec<PathBuf>,
}

impl Folders {
    fn find() -> Option<Self> {
        const ID: &str = "app.yapadoo";
        Some(Self {
            settings: dirs::config_dir()?.join(ID),
            data: dirs::data_local_dir()?.join(ID),
            roaming: dirs::data_dir()?.join(ID),
            caches: [
                // On Windows, that's where the data is.
                dirs::cache_dir().filter(|_| !cfg!(windows)),
                dirs::home_dir()
                    .filter(|_| cfg!(target_os = "macos"))
                    .map(|home| home.join("Library/WebKit")),
            ]
            .into_iter()
            .flatten()
            .map(|folder| folder.join(ID))
            .collect(),
        })
    }
}

fn start() -> Result<(), Box<dyn std::error::Error>> {
    let folders = Folders::find().ok_or("This user has no folders for an app's files.")?;
    moving::move_in(&folders);
    let settings_path = folders.settings.join("settings.json");
    let models = folders.data.join("models");
    let settings = Settings::load(&settings_path);
    let (dictation, commands) = channel();
    let app = App(Arc::new(Yapadoo {
        dictation,
        settings: Mutex::new(settings.clone()),
        settings_path,
        models: models.clone(),
        history: History::open(&folders.data),
        lessons: Lessons::open(folders.data.join("learned.json")),
        updates: Updates::default(),
        keys: Keys::default(),
        clipboard: Mutex::new(None),
        last: Mutex::new(None),
        downloading: AtomicBool::new(false),
        wanted: Mutex::new(Vec::new()),
    }));
    window::create(&app)?;
    dictation::spawn(app.clone(), models, commands);
    let ready = is_ready(&app);
    if ready {
        let _ = app.dictation.send(Command::Load(settings.languages.clone()));
    }
    keys::start(&app);
    updates::watch(&app);
    sys::on_reopen(|| show_window("Home"));

    let keys_work = keys::apply(&app, &settings).is_ok();
    let all_set = settings.set_up && ready && permissions::accessibility() == Permission::Granted;
    if keys_work && all_set && std::env::args().any(|arg| arg == BACKGROUND) {
        window::with(|_| sys::show_in_dock(false));
    } else {
        show_window(if keys_work { "Home" } else { "Keys" });
    }
    slint::run_event_loop_until_quit()?;
    Ok(())
}

fn main() {
    #[cfg(target_os = "macos")]
    permissions::answer_if_asked();
    if std::env::args().any(|arg| arg == ERASE) {
        if let Err(error) = erase() {
            eprintln!("erase: {error}");
            std::process::exit(1);
        }
        return;
    }
    if !single::is_first(|| show_window("Home")) {
        return;
    }
    if let Err(error) = start() {
        eprintln!("Yapadoo couldn't start: {error}");
        std::process::exit(1);
    }
    single::let_go();
}
