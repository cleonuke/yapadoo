//! Yapadoo for Windows, Mac and Linux: hold a key, talk, and the text appears in the app you're using.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod dictation;
mod history;
mod insert;
mod keys;
mod lessons;
mod models;
mod moving;
mod overlay;
mod permissions;
mod settings;
mod sound;
mod tray;
mod updates;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, Theme, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt as _;
use yapadoo_core::languages::{LANGUAGES, downloads, language};
use yapadoo_core::learn::{self, Lesson};
use yapadoo_core::progress::{LEVELS, favorite_words, level};

use dictation::Command;
use history::{Entry, History};
use keys::Keys;
use lessons::Lessons;
use overlay::{Action, Notice, notify};
use permissions::Permission;
use settings::{Look, Settings};
use updates::Updates;

/// Passed when the system starts the app at login, so that no window opens.
const BACKGROUND: &str = "--background";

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

/// Everything the window needs to draw itself.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    system: &'static str,
    /// Whether the chosen languages are downloaded.
    ready: bool,
    all_languages: Vec<LanguageInfo>,
    system_languages: Vec<&'static str>,
    /// Bytes of the files every language needs, if they are not downloaded yet.
    shared_bytes: u64,
    settings: Settings,
    default_shortcut: &'static str,
    shortcut_error: Option<String>,
    levels: &'static [(&'static str, u64)],
    microphone: Permission,
    accessibility: Permission,
    /// Whether macOS offers to allow only some apps, which isn't enough.
    app_choice: bool,
    start_at_login: bool,
    /// Whether shortcuts and pasting only reach some apps.
    wayland: bool,
    version: String,
    /// Whether this build knows where to look for new versions.
    can_update: bool,
    /// The new version, if one was found.
    update: Option<String>,
}

#[derive(Serialize)]
struct LanguageInfo {
    code: &'static str,
    name: &'static str,
    native: &'static str,
    pack: &'static str,
    bytes: u64,
    /// What is left to download. 0 if the pack is already here.
    missing: u64,
}

#[tauri::command]
fn snapshot(app: AppHandle, state: State<Yapadoo>) -> Snapshot {
    let settings = state.settings().clone();
    let bytes_left = |file: &str, bytes| if state.models.join(file).exists() { 0 } else { bytes };
    Snapshot {
        system: std::env::consts::OS,
        ready: is_ready(&state),
        all_languages: LANGUAGES
            .iter()
            .map(|l| LanguageInfo {
                code: l.code,
                name: l.name,
                native: l.native,
                pack: l.pack,
                bytes: l.pack().gz_bytes,
                missing: bytes_left(&l.pack().file(), l.pack().gz_bytes),
            })
            .collect(),
        system_languages: settings::system_languages(),
        shared_bytes: downloads(&[]).iter().map(|d| bytes_left(&d.file, d.gz_bytes)).sum(),
        settings,
        default_shortcut: settings::DEFAULT_SHORTCUT,
        shortcut_error: state.keys.error.lock().expect("no code panics while holding this").clone(),
        levels: LEVELS,
        microphone: permissions::microphone(),
        accessibility: permissions::accessibility(),
        app_choice: permissions::has_app_choice(),
        start_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        wayland: cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some(),
        version: app.package_info().version.to_string(),
        can_update: updates::are_possible(),
        update: state.updates.version(),
    }
}

fn is_ready(state: &Yapadoo) -> bool {
    let settings = state.settings();
    let codes: Vec<&str> = settings.languages.iter().map(String::as_str).collect();
    !codes.is_empty() && models::missing(&state.models, &codes).is_empty()
}

/// Downloads what `codes` need and switches to them. If the download fails, the previous languages keep working.
#[tauri::command(async)]
fn choose_languages(app: AppHandle, state: State<Yapadoo>, codes: Vec<String>) -> Result<(), String> {
    if codes.is_empty() || codes.iter().any(|code| language(code).is_none()) {
        return Err("Choose at least one language.".into());
    }
    if state.downloading.swap(true, Ordering::SeqCst) {
        return Err("A download is already running.".into());
    }
    state.wanted.lock().expect("no code panics while holding this").clone_from(&codes);
    let result = switch_languages(&app, &state, codes.clone());
    state.downloading.store(false, Ordering::SeqCst);
    let seen = app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false));
    if result.is_err() && !seen {
        let missing = |code: &&String| !models::missing(&state.models, &[code]).is_empty();
        let mut stopped = codes.iter().filter(missing).filter_map(|code| language(code));
        let name = match (stopped.next(), stopped.next()) {
            (Some(one), None) => one.native,
            _ => "Language",
        };
        notify(
            &app,
            Notice::new(format!("{name} download stopped")).with(cased("Try Again"), Action::Retry),
        );
    }
    result
}

fn switch_languages(app: &AppHandle, state: &Yapadoo, codes: Vec<String>) -> Result<(), String> {
    let names: Vec<&str> = codes.iter().map(String::as_str).collect();
    let mut last = None;
    models::fetch(&state.models, &names, |done, total| {
        if done == total || last.is_none_or(|at: Instant| at.elapsed() > Duration::from_millis(100)) {
            last = Some(Instant::now());
            let _ = app.emit("download", (done, total));
        }
    })?;
    let settings = change_settings(app, |settings| settings.set_languages(codes.clone()))?;
    // A key that another app has taken is no reason to refuse a language. The window shows the problem.
    let _ = keys::apply(app, &settings);
    let _ = state.dictation.send(Command::Load(codes));
    Ok(())
}

/// Deletes the models of removed languages. Until then, removing one can be undone without another download.
#[tauri::command(async)]
fn delete_unused_models(state: State<Yapadoo>) {
    let codes = state.settings().languages.clone();
    if !codes.is_empty() && !state.downloading.load(Ordering::SeqCst) {
        models::remove_unused(&state.models, &codes.iter().map(String::as_str).collect::<Vec<_>>());
    }
}

/// Changes and saves the settings. If saving fails, nothing changes.
fn change_settings(app: &AppHandle, change: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
    let state = app.state::<Yapadoo>();
    let changed = {
        let mut settings = state.settings();
        let mut changed = settings.clone();
        change(&mut changed);
        changed.save(&state.settings_path)?;
        *settings = changed.clone();
        changed
    };
    tray::refresh(app);
    let _ = app.emit("settings", ());
    Ok(changed)
}

/// What the window can change by itself. Whatever is missing stays as it is.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
#[derive(Default)]
struct Changes {
    set_up: Option<bool>,
    /// An empty code detects the language.
    only: Option<String>,
    toggle: Option<bool>,
    words: Option<Vec<String>>,
    keep_history: Option<bool>,
    levels: Option<bool>,
    sounds: Option<bool>,
    tray: Option<bool>,
    look: Option<Look>,
    check_updates: Option<bool>,
}

#[tauri::command]
fn change(app: AppHandle, changes: Changes) -> Result<(), String> {
    fn set<T>(place: &mut T, value: Option<T>) {
        if let Some(value) = value {
            *place = value;
        }
    }
    let changed = change_settings(&app, |settings| {
        set(&mut settings.set_up, changes.set_up);
        set(
            &mut settings.only,
            changes.only.map(|only| Some(only).filter(|only| !only.is_empty())),
        );
        set(&mut settings.toggle, changes.toggle);
        set(&mut settings.words, changes.words);
        set(&mut settings.keep_history, changes.keep_history);
        set(&mut settings.levels, changes.levels);
        set(&mut settings.sounds, changes.sounds);
        set(&mut settings.tray, changes.tray);
        set(&mut settings.look, changes.look);
        set(&mut settings.check_updates, changes.check_updates);
    })?;
    apply_look(&app, changed.look);
    Ok(())
}

fn apply_look(app: &AppHandle, look: Look) {
    app.set_theme(match look {
        Look::System => None,
        Look::Light => Some(Theme::Light),
        Look::Dark => Some(Theme::Dark),
    });
}

/// Changes the main shortcut, or the one of `language`. Without `keys`, the main one goes back to the default and a
/// language's is removed. If the new shortcut doesn't work, nothing changes.
#[tauri::command]
fn set_shortcut(app: AppHandle, state: State<Yapadoo>, language: Option<String>, keys: Option<String>) -> Result<(), String> {
    // Registering waits for the main thread, which may itself want the settings, so they are not locked meanwhile.
    let old = state.settings().clone();
    let mut new = old.clone();
    match (language, keys) {
        (None, keys) => new.shortcut = keys.unwrap_or_else(|| settings::DEFAULT_SHORTCUT.into()),
        (Some(code), Some(keys)) => {
            new.language_shortcuts.insert(code, keys);
        }
        (Some(code), None) => {
            new.language_shortcuts.remove(&code);
        }
    }
    let result = keys::apply(&app, &new).and_then(|()| {
        change_settings(&app, |settings| {
            settings.shortcut = new.shortcut;
            settings.language_shortcuts = new.language_shortcuts;
        })
    });
    if result.is_err() {
        let _ = keys::apply(&app, &old);
    }
    result.map(|_| ())
}

/// Turns the shortcuts off while the user is pressing keys to choose a new one.
#[tauri::command]
fn pause_shortcuts(app: AppHandle, state: State<Yapadoo>, paused: bool) -> Result<(), String> {
    if paused {
        keys::pause(&app);
        Ok(())
    } else {
        let settings = state.settings().clone();
        keys::apply(&app, &settings)
    }
}

/// The practice button in the setup. Works like the key.
#[tauri::command]
fn talk(state: State<Yapadoo>, on: bool) {
    let _ = state.dictation.send(if on {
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
#[tauri::command]
fn act(app: AppHandle, state: State<Yapadoo>, action: Action) {
    // Something else may take over the overlay right away.
    overlay::hide_after(&app, Duration::ZERO);
    match action {
        Action::Copy => copy_last(&app),
        Action::Redo(code) => {
            let _ = state.dictation.send(Command::Redo(code));
        }
        Action::Retry => {
            let codes = state.wanted.lock().expect("no code panics while holding this").clone();
            std::thread::spawn(move || {
                let _ = choose_languages(app.clone(), app.state(), codes);
            });
        }
        Action::Microphone => request_microphone(app),
        Action::Sound => permissions::open_sound_settings(),
        Action::Accessibility => permissions::request_accessibility(),
        Action::Open(pane) => show_window(&app, &pane),
    }
}

fn copy_last(app: &AppHandle) {
    let last = app
        .state::<Yapadoo>()
        .last
        .lock()
        .expect("no code panics while holding this")
        .clone();
    if let Some(text) = last {
        let _ = insert::copy_for_user(app, &text);
    }
}

#[tauri::command(async)]
fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    insert::copy_for_user(&app, &text)
}

/// Copies a picture, given as RGBA pixels.
#[tauri::command(async)]
fn copy_picture(app: AppHandle, request: tauri::ipc::Request) -> Result<(), String> {
    let width: usize = request
        .headers()
        .get("width")
        .and_then(|width| width.to_str().ok()?.parse().ok())
        .ok_or("no width")?;
    let tauri::ipc::InvokeBody::Raw(pixels) = request.body() else {
        return Err("no pixels".into());
    };
    let image = arboard::ImageData {
        width,
        height: pixels.len() / 4 / width.max(1),
        bytes: pixels.into(),
    };
    insert::with_clipboard(&app, |clipboard| {
        clipboard
            .set_image(image)
            .map_err(|e| format!("The picture couldn’t be copied: {e}"))
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    words: u64,
    /// Words on each day, by local date.
    days: std::collections::BTreeMap<String, u64>,
    /// Position in [`LEVELS`].
    level: usize,
    /// With how often each was used. Comes from the history, so it's empty without one.
    favorite_words: Vec<(String, u64)>,
}

#[tauri::command(async)]
fn progress(state: State<Yapadoo>) -> Result<Progress, String> {
    let totals = state.history.totals();
    let entries = state.history.entries()?;
    Ok(Progress {
        level: level(totals.words),
        words: totals.words,
        days: totals.days,
        favorite_words: favorite_words(entries.iter().map(|e| (e.text.as_str(), e.language.as_str())), 6),
    })
}

#[derive(Serialize)]
struct Found {
    /// Newest first.
    entries: Vec<Entry>,
    /// How many match, and how many there are.
    found: usize,
    total: usize,
}

/// The `limit` newest dictations that contain `search`.
#[tauri::command(async)]
fn history(state: State<Yapadoo>, search: String, limit: usize) -> Result<Found, String> {
    let mut entries = state.history.entries()?;
    let total = entries.len();
    entries.retain(|entry| history::matches(entry, &search));
    let found = entries.len();
    Ok(Found {
        entries: entries.into_iter().rev().take(limit).collect(),
        found,
        total,
    })
}

#[tauri::command(async)]
fn remove_entry(state: State<Yapadoo>, entry: Entry) -> Result<(), String> {
    state.history.remove(&entry)
}

#[tauri::command(async)]
fn restore_entry(state: State<Yapadoo>, entry: Entry) -> Result<(), String> {
    state.history.restore(entry)
}

/// Corrects an entry, and learns from it. Returns the words that were learned.
#[tauri::command(async)]
fn correct_entry(state: State<Yapadoo>, entry: Entry, text: String) -> Result<Vec<String>, String> {
    state.history.correct(&entry, &text)?;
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

#[derive(Serialize)]
struct Learned {
    lesson: Lesson,
    replaces: bool,
}

/// Newest first.
#[tauri::command]
fn learned(state: State<Yapadoo>) -> Vec<Learned> {
    let lessons = state.lessons.all().into_iter().rev();
    lessons
        .map(|lesson| Learned {
            replaces: lesson.replaces(),
            lesson,
        })
        .collect()
}

#[tauri::command]
fn forget_lesson(state: State<Yapadoo>, lesson: Lesson) -> Result<(), String> {
    state.lessons.forget(&lesson)
}

#[tauri::command(async)]
fn delete_history(state: State<Yapadoo>) -> Result<(), String> {
    state.history.delete()
}

#[tauri::command]
fn request_microphone(app: AppHandle) {
    permissions::request_microphone(move || {
        let _ = app.emit("permissions", ());
    });
}

/// Tries the microphone where the system has no way to ask for it. Some only find out when it's used.
#[tauri::command(async)]
fn check_microphone(app: AppHandle) -> Result<(), String> {
    match audio::Microphone::open() {
        Ok(_) => Ok(()),
        Err(audio::Problem::Missing) => Err("No microphone found. Connect one and try again.".into()),
        Err(audio::Problem::Blocked) => {
            request_microphone(app);
            Err("Turn on microphone access for desktop apps, then come back.".into())
        }
        Err(audio::Problem::Other(text)) => Err(format!("{text}.")),
    }
}

#[tauri::command]
fn request_accessibility() {
    permissions::request_accessibility();
}

#[tauri::command]
fn set_start_at_login(app: AppHandle, enabled: bool) -> Result<(), String> {
    let login = app.autolaunch();
    if enabled { login.enable() } else { login.disable() }.map_err(|e| e.to_string())
}

/// Looks for a new version now. The snapshot says if there is one.
#[tauri::command]
async fn check_for_update(app: AppHandle) -> Result<(), String> {
    updates::check(&app).await.map(|_| ())
}

/// Only returns if it fails: the new version starts instead.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    updates::install(&app).await
}

/// Also in the tray menu, but some Linux desktops have no tray.
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

/// Opens the window at one of its panes.
fn show_window(app: &AppHandle, pane: &str) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    let window = app.get_webview_window("main").map_or_else(
        || {
            let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(format!("index.html#{pane}").into()))
                .title("Yapadoo")
                .inner_size(760.0, 540.0)
                .min_inner_size(700.0, 480.0)
                .center();
            // The page continues under the window's buttons.
            #[cfg(target_os = "macos")]
            let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
            builder.build()
        },
        |window| {
            let _ = app.emit_to("main", "pane", pane);
            Ok(window)
        },
    );
    match window {
        Ok(window) => {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(error) => eprintln!("window: {error}"),
    }
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    moving::move_in(app)?;
    let settings_path = app.path().app_config_dir()?.join("settings.json");
    let data = app.path().app_local_data_dir()?;
    let models = data.join("models");
    let settings = Settings::load(&settings_path);
    let state = Yapadoo {
        dictation: dictation::spawn(app.clone(), models.clone()),
        settings: Mutex::new(settings.clone()),
        settings_path,
        models,
        history: History::open(&data),
        lessons: Lessons::open(data.join("learned.json")),
        updates: Updates::default(),
        keys: Keys::default(),
        clipboard: Mutex::new(None),
        last: Mutex::new(None),
        downloading: AtomicBool::new(false),
        wanted: Mutex::new(Vec::new()),
    };
    let ready = is_ready(&state);
    if ready {
        let _ = state.dictation.send(Command::Load(settings.languages.clone()));
    }
    app.manage(state);
    overlay::create(app)?;

    tray::create(app)?;
    apply_look(app, settings.look);
    keys::start(app);
    updates::watch(app);

    let keys_work = keys::apply(app, &settings).is_ok();
    let all_set = settings.set_up && ready && permissions::accessibility() == Permission::Granted;
    if keys_work && all_set && std::env::args().any(|arg| arg == BACKGROUND) {
        #[cfg(target_os = "macos")]
        app.set_activation_policy(tauri::ActivationPolicy::Accessory)?;
    } else {
        show_window(app, if keys_work { "Progress" } else { "Keys" });
    }
    Ok(())
}

/// Wayland doesn't let apps listen for shortcuts, type or place windows the way X11 does, so the app runs as an
/// X11 app there. That only reaches other X11 apps, which the window points out.
#[cfg(target_os = "linux")]
fn prefer_x11() {
    if std::env::var_os("DISPLAY").is_some() && std::env::var_os("GDK_BACKEND").is_none() {
        // SAFETY: called first thing in `main`, before there are other threads.
        unsafe { std::env::set_var("GDK_BACKEND", "x11") };
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    permissions::answer_if_asked();
    #[cfg(target_os = "linux")]
    prefer_x11();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_window(app, "Progress")))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().arg(BACKGROUND).build());
    #[cfg(target_os = "linux")]
    let builder = builder.plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(keys::handle).build());
    builder
        .invoke_handler(tauri::generate_handler![
            snapshot,
            choose_languages,
            delete_unused_models,
            change,
            talk,
            act,
            copy_text,
            copy_picture,
            set_shortcut,
            pause_shortcuts,
            progress,
            history,
            remove_entry,
            restore_entry,
            correct_entry,
            learned,
            forget_lesson,
            delete_history,
            request_microphone,
            check_microphone,
            request_accessibility,
            set_start_at_login,
            check_for_update,
            install_update,
            quit
        ])
        .setup(|app| setup(app.handle()))
        .on_window_event(|window, event| {
            // Closing the window keeps Yapadoo listening. Quit is in the tray menu.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                #[cfg(target_os = "macos")]
                let _ = window.app_handle().set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
        })
        .build(tauri::generate_context!())
        .expect("Yapadoo couldn't start")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                show_window(_app, "Progress");
            }
        });
}
