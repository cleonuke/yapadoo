//! Fills the window with what the app knows, and does what its buttons ask for. Everything here is on the main thread.

mod languages;
mod past;
mod record;
mod styles;

pub use languages::{bytes_left, downloading, shared_bytes_left};
pub use record::readable;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use chrono::Local;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use slint::winit_030::winit::window::Theme as WindowTheme;
use slint::winit_030::{EventResult, WinitWindowAccessor as _};
use slint::{CloseRequestResponse, ComponentHandle as _, Model as _, ModelRc, SharedString, Timer, TimerMode, VecModel};
use yapadoo_core::languages::language;
use yapadoo_core::progress::{LEVELS, favorite_words, level};

use crate::overlay::Action;
use crate::permissions::{self, Permission};
use crate::settings::{self, Look};
use crate::setup::Setup;
use crate::ui::{self, Counted, Data, Dialog, LevelRow, Listening, MainWindow, Overlay, Picture, System, Theme, Tray};
use yapadoo_store::history::Entry;

use crate::{App, change_settings, local, login, sys, talk, tray, updates};

/// Words a minute, for the time saved.
const TYPING: f64 = 40.0;
const SPEAKING: f64 = 150.0;

/// Whether the user can see the window.
pub static IS_OPEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
    static NEXT_IS_OVERLAY: RefCell<bool> = const { RefCell::new(false) };
    /// Whether the Mac's Command key is held, and nothing else.
    static COMMAND: Cell<bool> = const { Cell::new(false) };
}

/// What an updater row says while something is going on, or after it failed.
#[derive(Default)]
struct Updating {
    text: String,
    busy: bool,
}

pub struct Ui {
    pub app: App,
    pub main: MainWindow,
    pub overlay: Overlay,
    pub tray: Tray,
    /// What the button on the overlay does.
    pub offer: Option<Action>,
    pub setup: Setup,
    pub models: Models,
    past: past::Past,
    styles: styles::Styles,
    languages: languages::Languages,
    recorder: Option<record::Recorder>,
    key_error: String,
    updating: Updating,
    general_error: String,
    _watch: Timer,
}

/// The lists, which keep what the user is doing in a row when another one changes.
pub struct Models {
    levels: Rc<VecModel<LevelRow>>,
    favorites: Rc<VecModel<Counted>>,
    group_apps: Rc<VecModel<SharedString>>,
    days: Rc<VecModel<ui::DayBar>>,
    dictations: Rc<VecModel<ui::Dictation>>,
    words: Rc<VecModel<SharedString>>,
    learned: Rc<VecModel<ui::Learned>>,
    languages: Rc<VecModel<ui::Chosen>>,
    offered: Rc<VecModel<ui::Offered>>,
    missing: Rc<VecModel<ui::Missing>>,
    keys: Rc<VecModel<ui::KeyRow>>,
    pub spoken: Rc<VecModel<ui::Offered>>,
}

fn list<T: Clone + 'static>() -> Rc<VecModel<T>> {
    Rc::new(VecModel::default())
}

/// Changes only the rows that are different.
pub fn fill<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    for (i, row) in rows.into_iter().enumerate() {
        match model.row_data(i) {
            None => model.push(row),
            Some(old) if old != row => model.set_row_data(i, row),
            Some(_) => {}
        }
    }
}

/// Runs `action` on the main thread, soon. Can be called from anywhere.
pub fn with(action: impl FnOnce(&mut Ui) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        now(action);
    });
}

/// Runs `action` right away. Only for the main thread, and not from inside of another one.
fn now<T>(action: impl FnOnce(&mut Ui) -> T) -> Option<T> {
    UI.with_borrow_mut(|ui| ui.as_mut().map(action))
}

/// Runs `work` elsewhere, and `then` on the main thread with what it returned.
pub fn meanwhile<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, then: impl FnOnce(&mut Ui, T) + Send + 'static) {
    std::thread::spawn(move || {
        let result = work();
        with(move |ui| then(ui, result));
    });
}

pub fn refresh() {
    with(Ui::refresh);
}

pub fn show_state(state: Listening) {
    with(move |ui| {
        ui.overlay.set_state(state);
        ui.setup.practicing = Some(state);
        ui.fill_practice();
    });
}

/// A dictation ended, one way or another.
pub fn dictated() {
    with(|ui| {
        ui.setup.practicing = None;
        // Even a try that heard nothing shows how it works, and nobody should get stuck in the setup.
        ui.setup.practiced = true;
        ui.fill_practice();
    });
}

pub fn download_progress(done: u64, total: u64) {
    with(move |ui| {
        ui.setup.downloaded(done, total);
        ui.languages.downloaded(done, total);
        if ui.app.settings().set_up {
            ui.fill_languages();
        } else {
            ui.fill_download();
        }
    });
}

pub fn update_progress(done: u64, total: Option<u64>) {
    with(move |ui| {
        ui.updating.text = match total {
            Some(total) if done >= total => "Installing…".into(),
            Some(total) => format!("Downloading, {}%", done * 100 / total.max(1)),
            None => "Downloading…".into(),
        };
        ui.fill_general();
    });
}

pub fn create(app: &App) -> Result<(), slint::PlatformError> {
    let selector = slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(|attributes| {
            if NEXT_IS_OVERLAY.take() {
                sys::overlay_attributes(attributes)
            } else {
                sys::main_attributes(attributes)
            }
        });
    // Wayland doesn't let apps listen for shortcuts, type or place windows the way X11 does, so the app runs as an X11
    // app there. That only reaches other X11 apps, which the window points out.
    #[cfg(target_os = "linux")]
    let selector = if std::env::var_os("DISPLAY").is_some() {
        use slint::winit_030::winit::platform::x11::EventLoopBuilderExtX11 as _;
        let mut builder = slint::winit_030::winit::event_loop::EventLoop::with_user_event();
        builder.with_x11();
        selector.with_winit_event_loop_builder(builder)
    } else {
        selector
    };
    selector.select()?;
    let mut spoken = app.settings().languages.clone();
    spoken.extend(settings::system_languages().into_iter().map(String::from));
    choose_fonts(&spoken);

    let main = MainWindow::new()?;
    NEXT_IS_OVERLAY.set(true);
    let overlay = Overlay::new()?;
    NEXT_IS_OVERLAY.set(false);
    let tray = tray::create(app)?;

    let theme = main.global::<Theme>();
    theme.set_natural_line(main.get_natural_line());
    theme.set_system(if cfg!(target_os = "macos") {
        System::Macos
    } else if cfg!(windows) {
        System::Windows
    } else {
        System::Linux
    });

    for theme in [main.global::<Theme>(), overlay.global::<Theme>()] {
        theme.set_narrow(cfg!(target_os = "macos"));
        theme.on_connected(|text| is_connected(&text));
    }

    let models = Models {
        levels: list(),
        favorites: list(),
        group_apps: list(),
        days: list(),
        dictations: list(),
        words: list(),
        learned: list(),
        languages: list(),
        offered: list(),
        missing: list(),
        keys: list(),
        spoken: list(),
    };
    let data = main.global::<Data>();
    data.set_all_levels(ModelRc::from(models.levels.clone()));
    data.set_favorites(ModelRc::from(models.favorites.clone()));
    data.set_group_apps(ModelRc::from(models.group_apps.clone()));
    data.set_groups(ModelRc::new(VecModel::from(styles::groups())));
    data.set_styles(ModelRc::new(VecModel::from(styles::choices())));
    data.set_days(ModelRc::from(models.days.clone()));
    data.set_dictations(ModelRc::from(models.dictations.clone()));
    data.set_words(ModelRc::from(models.words.clone()));
    data.set_learned(ModelRc::from(models.learned.clone()));
    data.set_languages(ModelRc::from(models.languages.clone()));
    data.set_offered(ModelRc::from(models.offered.clone()));
    data.set_missing(ModelRc::from(models.missing.clone()));
    data.set_keys(ModelRc::from(models.keys.clone()));
    data.set_spoken(ModelRc::from(models.spoken.clone()));
    connect(&data);
    overlay.on_act(|| {
        now(|ui| {
            if let Some(action) = ui.offer.take() {
                crate::act(&ui.app, action);
            }
        });
    });

    main.window().on_close_requested(|| {
        IS_OPEN.store(false, Ordering::SeqCst);
        now(Ui::stop_recording);
        // Closing the window keeps Yapadoo listening. Quit is in the tray menu.
        sys::show_in_dock(false);
        CloseRequestResponse::HideWindow
    });
    main.window().on_winit_window_event(|window, event| match event {
        WindowEvent::Focused(true) => {
            // The user may come back from the system's settings, or from another day.
            Timer::single_shot(Duration::from_millis(100), || {
                now(Ui::refresh);
            });
            EventResult::Propagate
        }
        WindowEvent::Focused(false) => {
            now(Ui::stop_recording);
            EventResult::Propagate
        }
        WindowEvent::KeyboardInput { event, .. } if now(|ui| ui.record_event(event)) == Some(true) => EventResult::PreventDefault,
        WindowEvent::MouseInput { button, state, .. } if now(|ui| ui.record_click(*button, *state)) == Some(true) => {
            EventResult::PreventDefault
        }
        // Mac apps close their windows with this. The menu bar would do it, but it only has the app's own menu.
        WindowEvent::KeyboardInput { event, .. }
            if cfg!(target_os = "macos")
                && COMMAND.get()
                && event.state.is_pressed()
                && event.physical_key == PhysicalKey::Code(KeyCode::KeyW) =>
        {
            window.dispatch_event(slint::platform::WindowEvent::CloseRequested);
            EventResult::PreventDefault
        }
        WindowEvent::ModifiersChanged(modifiers) => {
            COMMAND.set(modifiers.state() == ModifiersState::SUPER);
            now(|ui| {
                if let Some(recorder) = &mut ui.recorder {
                    recorder.held = modifiers.state();
                }
            });
            EventResult::Propagate
        }
        _ => EventResult::Propagate,
    });

    // System Settings can sit next to the setup window, so its answer may come without a change of focus.
    let watch = Timer::default();
    if cfg!(target_os = "macos") {
        watch.start(TimerMode::Repeated, Duration::from_millis(1500), || {
            now(|ui| {
                if IS_OPEN.load(Ordering::SeqCst) && !ui.app.settings().set_up {
                    ui.fill_permissions();
                }
            });
        });
    }

    let ui = Ui {
        app: app.clone(),
        setup: Setup::new(app),
        main,
        overlay,
        tray,
        offer: None,
        models,
        past: past::Past::default(),
        styles: styles::Styles::default(),
        languages: languages::Languages::default(),
        recorder: None,
        key_error: String::new(),
        updating: Updating::default(),
        general_error: String::new(),
        _watch: watch,
    };
    ui.apply_look();
    tray::fill(&ui.tray, app);
    UI.set(Some(ui));
    // The overlay's window stays around, hidden by the system, because that's faster than making a new one each time.
    slint::invoke_from_event_loop(|| {
        now(|ui| {
            let _ = ui.overlay.show();
        });
        put_overlay_away();
    })
    .map_err(|e| slint::PlatformError::Other(e.to_string()))
}

/// Hides the overlay's window as soon as it exists, which can be a moment after it's shown.
fn put_overlay_away() {
    let hidden = now(|ui| ui.overlay.window().with_winit_window(sys::hide_overlay).is_some());
    if hidden != Some(true) {
        Timer::single_shot(Duration::from_millis(20), put_overlay_away);
    }
}

/// Whether the letters of a text are connected or stacked, or have their own spacing. More room between them would show.
fn is_connected(text: &str) -> bool {
    text.chars()
        .any(|letter| !matches!(letter, '\0'..'\u{590}' | '\u{1e00}'..'\u{3000}'))
}

#[test]
fn only_plain_letters_get_more_room() {
    assert!(
        ["English", "Tiếng Việt", "Русский", "Yapadoo’s “own”…"]
            .iter()
            .all(|text| !is_connected(text))
    );
    assert!(
        ["বাংলা", "I said আমি", "العربية", "हिन्दी", "日本語"]
            .iter()
            .all(|text| is_connected(text))
    );
}

/// Many computers have no good font for Bangla, so it comes with the app.
///
/// On Windows, Slint looks for Chinese and Japanese letters in a single font, which may only know those of one language.
/// So the fonts of both are named here, the one the user is likelier to read first.
fn choose_fonts(spoken: &[String]) {
    use slint::fontique_012::fontique::{Blob, FontInfoOverride, GenericFamily};
    let mut fonts = slint::fontique_012::shared_collection();
    let files: [&'static [u8]; 3] = [
        include_bytes!("../ui/fonts/HindSiliguri-400.ttf"),
        include_bytes!("../ui/fonts/HindSiliguri-500.ttf"),
        include_bytes!("../ui/fonts/HindSiliguri-600.ttf"),
    ];
    let one_family = FontInfoOverride {
        family_name: Some("Hind Siliguri"),
        ..Default::default()
    };
    for file in files {
        fonts.register_fonts(Blob::new(std::sync::Arc::new(file)), Some(one_family));
    }
    // Right after the system's own font, and so before every other one that knows Bangla.
    let mut families: Vec<_> = fonts.generic_families(GenericFamily::SystemUi).collect();
    if families.is_empty() {
        families = fonts.generic_families(GenericFamily::SansSerif).collect();
    }
    if let Some(ours) = fonts.family_id("Hind Siliguri") {
        families.insert(families.len().min(1), ours);
    }
    if cfg!(windows) {
        let mut names = ["Microsoft YaHei", "Yu Gothic"];
        if spoken
            .iter()
            .find(|code| *code == "ja" || code.starts_with("zh"))
            .is_some_and(|code| code == "ja")
        {
            names.reverse();
        }
        families.extend(names.iter().filter_map(|name| fonts.family_id(name)));
    }
    fonts.set_generic_families(GenericFamily::SystemUi, families.into_iter());
}

fn connect(data: &Data) {
    /// Calls a method of [`Ui`].
    macro_rules! on {
        ($($event:ident => $method:ident($($value:ident),*);)*) => {
            $(data.$event(|$($value),*| {
                now(|ui| ui.$method($($value),*));
            });)*
        };
    }
    on! {
        on_go => go(pane);
        on_drag => drag();
        on_share => share();
        on_copy_card => copy_card();
        on_searched => search();
        on_set_keep_history => keep_history(on);
        on_copy_entry => copy_entry(i);
        on_edit_entry => edit_entry(i);
        on_delete_entry => delete_entry(i);
        on_save_edit => save_edit();
        on_cancel_edit => cancel_edit();
        on_undo_delete => undo_delete();
        on_show_more => show_more();
        on_clear_history => clear_history();
        on_turn_off_history => turn_off_history(wipe);
        on_add_word => add_word(word);
        on_remove_word => remove_word(i);
        on_forget => forget(i);
        on_set_start_at_login => start_at_login(on);
        on_check_for_update => check_for_update();
        on_install_update => install_update();
        on_set_look => set_look(i);
        on_remove_language => remove_language(i);
        on_undo_remove => undo_remove();
        on_try_again => try_again();
        on_set_detect => set_detect(on);
        on_offer_languages => offer_languages();
        on_tick_offered => tick_offered(i, on);
        on_add_languages => add_languages();
        on_record_key => record_key(i);
        on_fix => fix(i);
        on_to_step => go_to_step(step);
        on_search_spoken => search_spoken(text);
        on_tick_spoken => tick_spoken(i, on);
        on_download => download();
        on_ask_microphone => ask_microphone();
        on_practice_edited => fill_practice();
        on_finish_setup => finish_setup();
        on_erase => erase();
        on_show_group => show_group(i);
        on_set_style => set_style(i);
        on_choose_group => choose_group(i);
        on_move_to => move_to(i);
    }
    macro_rules! set {
        ($($event:ident => $($setting:ident).+;)*) => {
            $(data.$event(|on| {
                now(|ui| ui.change(|settings| settings.$($setting).+ = on));
            });)*
        };
    }
    set! {
        on_set_tray => tray;
        on_set_sounds => sounds;
        on_set_levels => levels;
        on_set_check_updates => check_updates;
        on_set_toggle => toggle;
        on_set_fillers => post.fillers;
        on_set_repeats => post.repeats;
        on_set_commands => post.commands;
    }
    data.on_quit(crate::quit);
    data.on_ask_access(permissions::request_accessibility);
    data.on_talk(|on| {
        now(|ui| talk(&ui.app, on));
    });
    data.on_open(|dialog| {
        now(|ui| ui.data().set_dialog(dialog));
    });
    data.on_close(|| {
        now(|ui| ui.data().set_dialog(Dialog::None));
    });
}

/// The row that a list's callback is about.
pub fn at<T>(rows: &[T], i: i32) -> Option<&T> {
    rows.get(usize::try_from(i).ok()?)
}

impl Ui {
    pub fn data(&self) -> Data<'_> {
        self.main.global::<Data>()
    }

    pub fn open(&mut self, pane: &str) {
        sys::show_in_dock(true);
        IS_OPEN.store(true, Ordering::SeqCst);
        self.go(pane.into());
        self.refresh();
        if let Err(error) = self.main.show() {
            eprintln!("window: {error}");
        }
        self.main.window().set_minimized(false);
        self.main.window().with_winit_window(|window| window.focus_window());
    }

    fn drag(&mut self) {
        self.main.window().with_winit_window(|window| {
            let _ = window.drag_window();
        });
    }

    fn go(&mut self, pane: SharedString) {
        let old = self.data().get_pane();
        if old == pane {
            return;
        }
        match old.as_str() {
            "Home" => self.leave_history(),
            "Languages" => self.leave_languages(),
            "Keys" => {
                self.stop_recording();
                self.key_error.clear();
            }
            "About" if !self.updating.busy => self.updating = Updating::default(),
            _ => {}
        }
        self.general_error.clear();
        self.data().set_pane(pane);
        self.refresh();
    }

    /// Changes a setting, and says so if that fails.
    pub fn change(&mut self, change: impl FnOnce(&mut settings::Settings)) {
        self.general_error = change_settings(&self.app, change).err().unwrap_or_default();
        self.refresh();
    }

    fn set_look(&mut self, i: i32) {
        self.change(|settings| {
            settings.look = match i {
                1 => Look::Light,
                2 => Look::Dark,
                _ => Look::System,
            };
        });
        self.apply_look();
    }

    fn apply_look(&self) {
        let look = self.app.settings().look;
        self.main.global::<Theme>().set_look(match look {
            Look::System => ui::Look::System,
            Look::Light => ui::Look::Light,
            Look::Dark => ui::Look::Dark,
        });
        let theme = match look {
            Look::System => None,
            Look::Light => Some(WindowTheme::Light),
            Look::Dark => Some(WindowTheme::Dark),
        };
        self.main.window().with_winit_window(|window| window.set_theme(theme));
    }

    /// Shows what the app knows now.
    pub fn refresh(&mut self) {
        // It's filled when it opens.
        if !IS_OPEN.load(Ordering::SeqCst) {
            return;
        }
        let set_up = self.app.settings().set_up;
        let keep_history = self.app.settings().keep_history;
        let data = self.data();
        data.set_all_set(set_up);
        data.set_keep_history(keep_history);
        data.set_still(sys::prefers_still());
        data.set_wayland(cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some());
        self.apply_look();
        self.fill_permissions();
        if !set_up {
            return self.fill_setup();
        }
        let settings = self.app.settings().clone();
        data.set_shortcut(readable(&settings.shortcut, false).into());
        let names: Vec<_> = settings
            .languages
            .iter()
            .filter_map(|code| language(code))
            .map(|l| l.native)
            .collect();
        data.set_chosen_languages(
            if names.len() < 4 {
                names.join(", ")
            } else {
                names.len().to_string()
            }
            .into(),
        );
        match self.data().get_pane().as_str() {
            "Home" => {
                self.fill_progress();
                self.fill_general();
                self.fill_history();
            }
            "Progress" => self.fill_progress(),
            "History" => self.fill_history(),
            "Dictionary" => self.fill_words(),
            "Styles" => self.fill_styles(),
            "Post-processing" => self.fill_post(),
            "Settings" | "About" => self.fill_general(),
            "Languages" => self.fill_languages(),
            _ => self.fill_keys(),
        }
    }

    pub fn fill_progress(&self) {
        let totals = self.app.history.totals();
        let entries = self.app.history.entries().unwrap_or_default();
        let words = totals.words;
        let level = level(words);
        let (name, from) = LEVELS[level];
        let data = self.data();
        data.set_levels(self.app.settings().levels);
        data.set_level(level as i32);
        data.set_level_name(name.into());
        let count = local::number(words);
        if let Some((next, to)) = LEVELS.get(level + 1) {
            data.set_level_part((words - from) as f32 / (to - from) as f32);
            data.set_level_left(format!("{} words to {next}", local::number(to - words)).into());
        } else {
            data.set_level_part(1.0);
            data.set_level_left("The top level".into());
        }
        let rows = LEVELS.iter().enumerate().map(|(i, (name, from))| LevelRow {
            name: (*name).into(),
            from: if i == 0 {
                "0".into()
            } else {
                format!("{} words", local::number(*from)).into()
            },
        });
        fill(&self.models.levels, rows.collect());
        data.set_spoke(words > 0);
        data.set_total(count.as_str().into());
        data.set_saved(local::duration(words as f64 / TYPING - words as f64 / SPEAKING).into());
        data.set_best(local::number(totals.days.values().copied().max().unwrap_or(0)).into());
        let today = Local::now().date_naive();
        let streak = local::streak(&totals.days, today);
        data.set_streak(local::plural(streak, "day").into());
        data.set_streak_days(local::number(streak).into());
        let week: Vec<_> = (0..7)
            .rev()
            .filter_map(|back| today.checked_sub_days(chrono::Days::new(back)))
            .collect();
        let said = |day: &chrono::NaiveDate| totals.days.get(&day.to_string()).copied().unwrap_or(0);
        let most = week.iter().map(said).max().unwrap_or(0).max(1);
        let rows = week.iter().map(|day| {
            let name = day.format("%A").to_string();
            ui::DayBar {
                letter: name[..1].into(),
                name: name.into(),
                words: if said(day) == 0 {
                    "".into()
                } else {
                    local::number(said(day)).into()
                },
                part: said(day) as f32 / most as f32,
                today: *day == today,
            }
        });
        fill(&self.models.days, rows.collect());
        let favorites = favorite_words(entries.iter().map(|e| (e.text.as_str(), e.language.as_str())), 6);
        let rows = favorites.iter().map(|(word, count)| Counted {
            word: word.into(),
            count: local::number(*count).into(),
            part: *count as f32 / favorites[0].1 as f32,
        });
        fill(&self.models.favorites, rows.collect());
        data.set_card_words(format!("{count} words, spoken").into());
        let few: Vec<&str> = favorites.iter().take(3).map(|(word, _)| word.as_str()).collect();
        data.set_card_favorites(if few.is_empty() {
            "".into()
        } else {
            format!("Says “{}” a lot", few.join("”, “")).into()
        });
    }

    fn share(&mut self) {
        self.data().set_card_copied(false);
    }

    /// Draws the card three times as large, so that it stays sharp wherever it is pasted.
    fn copy_card(&mut self) {
        let data = self.data();
        let draw = || {
            let picture = Picture::new()?;
            picture.set_name(data.get_level_name());
            picture.set_words(data.get_card_words());
            if data.get_include_favorites() {
                picture.set_favorites(data.get_card_favorites());
            }
            picture.window().take_snapshot()
        };
        let copied = draw().map_err(|e| e.to_string()).and_then(|pixels| {
            let image = arboard::ImageData {
                width: pixels.width() as usize,
                height: pixels.height() as usize,
                bytes: pixels.as_bytes().into(),
            };
            crate::insert::with_clipboard(&self.app, |clipboard| clipboard.set_image(image).map_err(|e| e.to_string()))
        });
        match copied {
            Ok(()) => data.set_card_copied(true),
            Err(error) => eprintln!("card: {error}"),
        }
    }

    fn fill_words(&self) {
        let words = self.app.settings().words.clone();
        fill(&self.models.words, words.into_iter().map(Into::into).collect());
        // Newest first.
        let lessons = self.app.lessons.all().into_iter().rev().map(|lesson| {
            let language = language(&lesson.language).map_or(lesson.language.as_str(), |l| l.native);
            let why = if lesson.replaces() {
                format!("Heard as “{}” in {language}", lesson.heard)
            } else {
                format!("Not replaced yet, because you also say “{}”", lesson.heard)
            };
            ui::Learned {
                meant: lesson.meant.into(),
                why: why.into(),
                heard: lesson.heard.into(),
            }
        });
        fill(&self.models.learned, lessons.collect());
    }

    fn add_word(&mut self, word: SharedString) {
        let word = word.split_whitespace().collect::<Vec<_>>().join(" ");
        if !word.is_empty() {
            self.change(|settings| {
                if !settings.words.contains(&word) {
                    settings.words.push(word);
                }
            });
        }
    }

    fn remove_word(&mut self, i: i32) {
        // By its text, because the order changes as words are used.
        let word = usize::try_from(i).ok().and_then(|i| self.models.words.row_data(i));
        self.change(|settings| settings.words.retain(|other| Some(other.as_str()) != word.as_deref()));
    }

    fn forget(&mut self, i: i32) {
        let lessons: Vec<_> = self.app.lessons.all().into_iter().rev().collect();
        if let Some(lesson) = at(&lessons, i) {
            let _ = self.app.lessons.forget(lesson);
        }
        self.refresh();
    }

    fn fill_general(&self) {
        self.fill_style_summaries();
        let settings = self.app.settings().clone();
        let data = self.data();
        data.set_start_at_login(login::is_on());
        data.set_tray(settings.tray);
        data.set_sounds(settings.sounds);
        data.set_levels(settings.levels);
        data.set_check_updates(settings.check_updates);
        data.set_version(env!("CARGO_PKG_VERSION").into());
        data.set_can_update(updates::are_known());
        data.set_installs_updates(updates::can_install());
        let found = self.app.updates.version();
        let text = if !self.updating.text.is_empty() {
            self.updating.text.clone()
        } else if found.is_none() {
            String::new()
        } else if !updates::can_install() {
            "Download it to replace this one".into()
        } else if cfg!(target_os = "macos") {
            // The permission belongs to one exact build, as long as Yapadoo isn't signed by Apple.
            format!("You may have to allow Yapadoo under {} again", access())
        } else {
            "Yapadoo restarts by itself".into()
        };
        data.set_update(found.unwrap_or_default().into());
        data.set_update_text(text.into());
        data.set_updating(self.updating.busy);
        data.set_general_error(self.general_error.as_str().into());
    }

    fn erase(&mut self) {
        if let Err(error) = crate::erase_soon() {
            self.general_error = error;
            self.refresh();
        }
    }

    fn start_at_login(&mut self, on: bool) {
        self.general_error = login::set(on).err().unwrap_or_default();
        self.refresh();
    }

    fn update(&mut self, text: &str, work: impl FnOnce(&App) -> Result<(), String> + Send + 'static) {
        self.updating = Updating {
            text: text.into(),
            busy: true,
        };
        self.refresh();
        let app = self.app.clone();
        meanwhile(
            move || work(&app),
            |ui, result| {
                let text = match result {
                    Err(error) => error,
                    // If there is one, the row says so.
                    Ok(()) if ui.app.updates.version().is_some() => String::new(),
                    Ok(()) => "You have the newest version".into(),
                };
                ui.updating = Updating { text, busy: false };
                ui.refresh();
            },
        );
    }

    fn check_for_update(&mut self) {
        self.update("Checking…", |app| updates::check(app).map(|_| ()));
    }

    fn install_update(&mut self) {
        self.update("Downloading…", updates::install);
    }

    fn fill_permissions(&self) {
        let accessibility = permissions::accessibility();
        let microphone = permissions::microphone();
        let data = self.data();
        data.set_access(access().into());
        data.set_partial(accessibility == Permission::Partial);
        data.set_steps(permissions::has_app_choice() && accessibility != Permission::Granted);
        data.set_typing_on(accessibility == Permission::Granted);
        data.set_microphone_on(if cfg!(target_os = "macos") {
            microphone == Permission::Granted
        } else {
            self.setup.microphone_works
        });
        let mut missing = Vec::new();
        if accessibility != Permission::Granted {
            let limited = if accessibility == Permission::Partial { "limited" } else { "off" };
            missing.push(ui::Missing {
                title: format!("{} is {limited}", access()).into(),
                why: "Without it, Yapadoo can’t notice your key or type for you".into(),
            });
        }
        if microphone != Permission::Granted {
            missing.push(ui::Missing {
                title: "Microphone is off".into(),
                why: "Yapadoo can’t hear you".into(),
            });
        }
        fill(&self.models.missing, missing);
    }

    fn fix(&mut self, i: i32) {
        if i == 0 && permissions::accessibility() != Permission::Granted {
            permissions::request_accessibility();
        } else {
            crate::request_microphone();
        }
    }

    fn entry_language(entry: &Entry) -> &str {
        language(&entry.language).map_or(entry.language.as_str(), |l| l.native)
    }
}

fn access() -> &'static str {
    if permissions::has_app_choice() {
        "System & App Protection Override"
    } else {
        "Accessibility"
    }
}
