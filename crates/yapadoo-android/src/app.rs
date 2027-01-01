//! Everything the app can ask for.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use yapadoo_core::languages::{LANGUAGES, MODEL_BASE_URL, code_for_locale, downloads, language};
use yapadoo_core::learn::{self, Lesson};
use yapadoo_core::progress::{LEVELS, favorite_words, has_spaces, level};
use yapadoo_core::style::{Group, Style};
use yapadoo_store::history::{self, Entry, History};
use yapadoo_store::lessons::{Lessons, mark_used};
use yapadoo_store::write_json;

use crate::listener::{Heard, Listener, Plan};
use crate::settings::Settings;

const MOST_USED: usize = 6;

pub struct Yapadoo {
    settings_path: PathBuf,
    settings: Mutex<Settings>,
    models: PathBuf,
    history: History,
    lessons: Lessons,
    listener: Listener,
    /// The dictation that [`Yapadoo::redo`] would replace.
    last: Mutex<Option<Heard>>,
    /// The app that the current dictation goes to, if Android said so.
    front: Mutex<Option<Front>>,
}

impl Yapadoo {
    pub fn open(folder: &Path) -> Self {
        let settings_path = folder.join("settings.json");
        let models = folder.join("models");
        Self {
            settings: Mutex::new(Settings::load(&settings_path)),
            settings_path,
            history: History::open(folder),
            lessons: Lessons::open(folder.join("learned.json")),
            listener: Listener::new(models.clone()),
            models,
            last: Mutex::new(None),
            front: Mutex::new(None),
        }
    }

    pub fn push(&self, samples: Vec<f32>) {
        self.listener.push(samples);
    }

    pub fn call(&self, method: &str, arguments: Value) -> Result<Value, String> {
        match method {
            "state" => Ok(self.state()),
            "ready" => Ok(self.ready()),
            "change" => self.change(arguments),
            "suggest" => Ok(suggest(&read::<Vec<String>>(arguments)?)),
            "missing" => Ok(self.missing(&read::<Vec<String>>(arguments)?)),
            "choose" => self.choose(read(arguments)?),
            "start" => {
                *self.front.lock().expect("no code panics while holding this") = read(arguments)?;
                let plan = self.plan();
                self.listener.start(plan);
                Ok(Value::Null)
            }
            "cancel" => {
                self.listener.cancel();
                Ok(Value::Null)
            }
            "finish" => {
                let heard = self.listener.finish()?;
                self.record(heard)
            }
            "redo" => self.redo(read(arguments)?),
            "styles" => Ok(self.styles()),
            "style" => {
                let Choice { group, style } = read(arguments)?;
                self.edit(|settings| {
                    settings.post.styles.insert(group, style);
                })
            }
            "move" => {
                let Move { app, group } = read(arguments)?;
                self.edit(|settings| {
                    if let Some(app) = settings.post.apps.get_mut(&app) {
                        app.group = Some(group);
                    }
                })
            }
            "tidy" => {
                let tidy: Tidy = read(arguments)?;
                self.edit(|settings| {
                    let post = &mut settings.post;
                    (post.fillers, post.repeats, post.commands) = (tidy.fillers, tidy.repeats, tidy.commands);
                })
            }
            "totals" => Ok(self.totals()),
            "progress" => self.progress(),
            "history" => self.entries(read(arguments)?),
            "remove" => self.history.remove(&read(arguments)?).map(Value::from),
            "restore" => self.history.restore(read(arguments)?).map(Value::from),
            "correct" => self.correct(read(arguments)?),
            "clear" => self.history.delete().map(Value::from),
            "learned" => Ok(self.learned()),
            "forget" => self.lessons.forget(&read::<Lesson>(arguments)?).map(Value::from),
            _ => Err(format!("unknown method {method}")),
        }
    }

    fn settings(&self) -> Settings {
        self.settings.lock().expect("no code panics while holding the settings").clone()
    }

    fn save(&self, settings: Settings) -> Result<(), String> {
        write_json(&self.settings_path, &settings)?;
        *self.settings.lock().expect("no code panics while holding the settings") = settings;
        Ok(())
    }

    fn edit(&self, change: impl FnOnce(&mut Settings)) -> Result<Value, String> {
        let mut settings = self.settings();
        change(&mut settings);
        self.save(settings).map(Value::from)
    }

    fn state(&self) -> Value {
        let settings = self.settings();
        let codes: Vec<&str> = settings.languages.iter().map(String::as_str).collect();
        let languages: Vec<Value> = LANGUAGES
            .iter()
            .map(|l| json!({ "code": l.code, "name": l.name, "native": l.native, "pack": l.pack, "bytes": l.pack().gz_bytes }))
            .collect();
        json!({
            "ready": !codes.is_empty() && self.wanted(&codes).is_empty(),
            "settings": settings,
            "languages": languages,
            "levels": LEVELS,
        })
    }

    /// What a dictation has to know before it starts. Much less than [`Yapadoo::state`], because someone is waiting.
    fn ready(&self) -> Value {
        let settings = self.settings();
        let codes: Vec<&str> = settings.languages.iter().map(String::as_str).collect();
        json!({ "ready": !codes.is_empty() && self.wanted(&codes).is_empty(), "vibrate": settings.vibrate })
    }

    /// Changes only the settings given.
    fn change(&self, changes: Value) -> Result<Value, String> {
        let mut settings = serde_json::to_value(self.settings()).map_err(|e| e.to_string())?;
        for (name, value) in changes.as_object().into_iter().flatten() {
            settings[name] = value.clone();
        }
        self.save(read(settings)?).map(Value::from)
    }

    fn wanted(&self, codes: &[&str]) -> Vec<yapadoo_core::languages::Download> {
        let mut files = downloads(codes);
        files.retain(|download| !self.models.join(&download.file).exists());
        files
    }

    /// What to download before these languages can be chosen, and where to put it.
    fn missing(&self, codes: &[String]) -> Value {
        let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
        let file = |d: yapadoo_core::languages::Download| {
            json!({
                "url": format!("{MODEL_BASE_URL}/{}.gz", d.file),
                "path": self.models.join(&d.file),
                "sha256": d.gz_sha256,
                "bytes": d.gz_bytes,
            })
        };
        self.wanted(&codes).into_iter().map(file).collect()
    }

    /// Uses these languages from now on, and deletes the models that none of them needs.
    fn choose(&self, codes: Vec<String>) -> Result<Value, String> {
        let wanted: Vec<&str> = codes.iter().map(String::as_str).collect();
        if codes.is_empty() || codes.iter().any(|code| language(code).is_none()) || !self.wanted(&wanted).is_empty() {
            return Err("Those languages aren’t downloaded yet".into());
        }
        let needed = downloads(&wanted);
        let mut settings = self.settings();
        settings.only = settings.only.filter(|only| codes.contains(only));
        settings.languages.clone_from(&codes);
        self.save(settings)?;
        for entry in fs::read_dir(&self.models).into_iter().flatten().flatten() {
            if !needed.iter().any(|d| entry.file_name() == d.file.as_str()) {
                let _ = fs::remove_file(entry.path());
            }
        }
        Ok(Value::Null)
    }

    fn plan(&self) -> Plan {
        let settings = self.settings();
        Plan {
            languages: settings.languages,
            only: settings.only,
            words: settings.words,
            lessons: self.lessons.all(),
            fillers: !settings.post.fillers,
        }
    }

    /// Counts and saves what was heard. An empty text means nobody said anything.
    fn record(&self, mut heard: Heard) -> Result<Value, String> {
        *self.last.lock().expect("no code panics while holding this") = None;
        let mut settings = self.settings();
        let front = self.front.lock().expect("no code panics while holding this").clone();
        if !heard.text.is_empty() {
            let app = front.as_ref().map(|app| app.id.as_str());
            heard.text = settings.post.apply(&heard.text, &heard.language, app, &self.names(&settings));
        }
        if heard.text.is_empty() {
            return Ok(json!({ "text": "" }));
        }
        if let Some(Front { id, name }) = &front
            && settings.post.used(id, name)
        {
            let _ = self.save(settings.clone());
        }
        // The text still has to reach the user if this fails.
        let reached = self
            .history
            .add(&heard.text, &heard.language, settings.keep_history)
            .unwrap_or_default();
        let before = settings.words.clone();
        mark_used(&mut settings.words, &heard.text);
        if settings.words != before {
            let _ = self.save(settings.clone());
        }
        let native = |code: &str| language(code).map_or(code, |l| l.native).to_string();
        let answer = json!({
            "text": heard.text,
            "spaces": has_spaces(&heard.language),
            "native": native(&heard.language),
            "or": heard.or,
            "or_native": heard.or.as_deref().map(native),
            "level": reached.filter(|_| settings.levels).map(|level| LEVELS[level].0),
        });
        if heard.or.is_some() {
            *self.last.lock().expect("no code panics while holding this") = Some(heard);
        }
        Ok(answer)
    }

    /// What keeps its capitals in every style.
    fn names(&self, settings: &Settings) -> Vec<String> {
        let learned = self.lessons.all().into_iter().map(|lesson| lesson.meant);
        settings.words.iter().cloned().chain(learned).collect()
    }

    /// Everything for choosing styles: the groups with their apps, and what the styles look like.
    fn styles(&self) -> Value {
        let post = self.settings().post;
        let group = |group: Group| {
            let apps = post.apps.iter().filter(|(id, _)| post.group(Some(id)) == group);
            let mut apps: Vec<(&String, &String)> = apps.map(|(id, app)| (id, &app.name)).collect();
            apps.sort_by_key(|(_, name)| name.to_lowercase());
            let apps: Vec<Value> = apps.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect();
            json!({ "id": group, "name": group.name(), "style": post.style(group), "apps": apps })
        };
        let style = |style: Style| json!({ "id": style, "name": style.name(), "example": style.example() });
        json!({ "groups": Group::ALL.map(group), "styles": Style::ALL.map(style) })
    }

    /// Recognizes the last dictation again in this language, and replaces it in the history.
    fn redo(&self, code: String) -> Result<Value, String> {
        let last = self.last.lock().expect("no code panics while holding this").take();
        let last = last.ok_or("There is nothing to redo")?;
        let heard = self.listener.redo(Plan {
            only: Some(code),
            ..self.plan()
        })?;
        if !heard.text.is_empty() {
            let _ = self.history.take_back(&last.text, &last.language);
        }
        self.record(heard)
    }

    /// The part of [`Yapadoo::progress`] that doesn't need every dictation to be read.
    fn totals(&self) -> Value {
        let totals = self.history.totals();
        json!({ "words": totals.words, "days": totals.days, "level": level(totals.words) })
    }

    fn progress(&self) -> Result<Value, String> {
        let totals = self.history.totals();
        let entries = self.history.entries()?;
        let favorites = favorite_words(entries.iter().map(|e| (e.text.as_str(), e.language.as_str())), MOST_USED);
        Ok(json!({ "words": totals.words, "days": totals.days, "level": level(totals.words), "favorites": favorites }))
    }

    /// Newest first.
    fn entries(&self, Search { search, limit }: Search) -> Result<Value, String> {
        let mut entries = self.history.entries()?;
        let total = entries.len();
        entries.retain(|entry| history::matches(entry, &search));
        let found = entries.len();
        let shown: Vec<Value> = entries
            .iter()
            .rev()
            .take(limit)
            .map(|e| json!({ "entry": e, "native": language(&e.language).map_or(e.language.as_str(), |l| l.native) }))
            .collect();
        Ok(json!({ "total": total, "found": found, "entries": shown }))
    }

    /// Changes an entry, and learns from the difference. Returns the words that were learned.
    fn correct(&self, Correction { entry, text }: Correction) -> Result<Value, String> {
        self.history.correct(&entry, &text)?;
        let mut others = self.history.entries()?;
        let corrected = Entry { text, ..entry.clone() };
        if let Some(place) = others.iter().rposition(|other| *other == corrected) {
            others.remove(place);
        }
        let others: Vec<&str> = others
            .iter()
            .filter(|other| learn::mix(&other.language, &entry.language))
            .map(|other| other.text.as_str())
            .collect();
        let learned = self.lessons.learn(&entry.text, &corrected.text, &entry.language, &others)?;
        Ok(learned.into_iter().map(|lesson| lesson.meant).collect())
    }

    /// Newest first.
    fn learned(&self) -> Value {
        let lessons = self.lessons.all().into_iter().rev();
        lessons
            .map(|lesson| json!({ "replaces": lesson.replaces(), "lesson": lesson }))
            .collect()
    }
}

#[derive(Clone, Deserialize)]
struct Front {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct Choice {
    group: Group,
    style: Style,
}

#[derive(Deserialize)]
struct Move {
    app: String,
    group: Group,
}

#[derive(Deserialize)]
struct Tidy {
    fillers: bool,
    repeats: bool,
    commands: bool,
}

#[derive(Deserialize)]
struct Search {
    search: String,
    limit: usize,
}

#[derive(Deserialize)]
struct Correction {
    entry: Entry,
    text: String,
}

fn read<T: DeserializeOwned>(arguments: Value) -> Result<T, String> {
    serde_json::from_value(arguments).map_err(|e| e.to_string())
}

/// The languages a phone with these locales should offer first.
fn suggest(locales: &[String]) -> Value {
    let mut codes: Vec<&str> = Vec::new();
    for code in locales.iter().filter_map(|locale| code_for_locale(locale)) {
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A copy of the app with English and Bangla from `models/`.
    fn app(name: &str) -> (PathBuf, Yapadoo) {
        let folder = std::env::temp_dir().join(format!("yapadoo-android-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("models")).unwrap();
        let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
        for file in downloads(&["en", "bn"]) {
            fs::copy(models.join(&file.file), folder.join("models").join(&file.file)).expect("run scripts/get-models.sh");
        }
        let app = Yapadoo::open(&folder);
        app.call("choose", json!(["en", "bn"])).unwrap();
        (folder, app)
    }

    fn say(app: &Yapadoo, file: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/audio").join(file);
        let samples: Vec<f32> = hound::WavReader::open(path)
            .unwrap()
            .samples::<i16>()
            .map(|s| f32::from(s.unwrap()) / 32768.0)
            .collect();
        app.call("start", Value::Null).unwrap();
        for chunk in samples.chunks(1600) {
            app.push(chunk.to_vec());
        }
    }

    #[test]
    fn dictates_in_both_languages_and_remembers_it() {
        let (folder, app) = app("dictates");
        say(&app, "8455-210777-0068.wav");
        let heard = app.call("finish", Value::Null).unwrap();
        assert_eq!(heard["text"], "Your power is sufficient, I said.");
        say(&app, "bn-070a2946a9.wav");
        let heard = app.call("finish", Value::Null).unwrap();
        assert_eq!(heard["native"], "বাংলা");

        say(&app, "8455-210777-0068.wav");
        app.call("cancel", Value::Null).unwrap();
        assert!(app.call("finish", Value::Null).is_err());

        let history = app.call("history", json!({ "search": "", "limit": 1 })).unwrap();
        assert_eq!((&history["total"], history["entries"].as_array().unwrap().len()), (&json!(2), 1));
        assert_eq!(app.call("progress", Value::Null).unwrap()["words"], 10);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_dictation_in_the_wrong_language_can_be_redone_once() {
        let (folder, app) = app("redo");
        say(&app, "8455-210777-0068.wav");
        let heard = app.listener.finish().unwrap();
        // As if there had been too little speech to be sure.
        app.record(Heard {
            or: Some("bn".into()),
            ..heard
        })
        .unwrap();
        app.call("redo", json!("bn")).unwrap();
        assert!(app.call("redo", json!("bn")).is_err());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn learns_from_a_correction() {
        let (folder, app) = app("learns");
        let heard = |text: &str| Heard {
            text: text.into(),
            language: "en".into(),
            or: None,
        };
        app.record(heard("Ask Yapadu about it.")).unwrap();
        let history = app.call("history", json!({ "search": "", "limit": 9 })).unwrap();
        let entry = &history["entries"][0]["entry"];
        let learned = app
            .call("correct", json!({ "entry": entry, "text": "Ask Yapadoo about it." }))
            .unwrap();
        assert_eq!(learned, json!(["Yapadoo"]));
        let all = app.call("learned", Value::Null).unwrap();
        app.call("forget", all[0]["lesson"].clone()).unwrap();
        assert_eq!(app.call("learned", Value::Null).unwrap(), json!([]));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn writes_in_the_style_of_the_app() {
        let (folder, app) = app("styles");
        let chat = json!({ "id": "com.whatsapp", "name": "WhatsApp" });
        app.call("style", json!({ "group": "personal", "style": "very_casual" })).unwrap();
        app.call("start", chat).unwrap();
        let heard = |text: &str| Heard {
            text: text.into(),
            language: "en".into(),
            or: None,
        };
        assert_eq!(
            app.record(heard("See you at the the station.")).unwrap()["text"],
            "see you at the station"
        );
        let history = app.call("history", json!({ "search": "", "limit": 1 })).unwrap();
        assert_eq!(history["entries"][0]["entry"]["text"], "see you at the station");
        assert_eq!(app.call("styles", Value::Null).unwrap()["groups"][0]["apps"][0]["name"], "WhatsApp");

        app.call("move", json!({ "app": "com.whatsapp", "group": "work" })).unwrap();
        assert_eq!(app.record(heard("See you.")).unwrap()["text"], "See you.");
        app.call("start", Value::Null).unwrap();
        app.call("tidy", json!({ "fillers": false, "repeats": false, "commands": true }))
            .unwrap();
        assert!(app.plan().fillers);
        assert_eq!(app.record(heard("The the end.")).unwrap()["text"], "The the end.");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn settings_change_one_at_a_time_and_languages_need_their_models() {
        let (folder, app) = app("settings");
        app.call("change", json!({ "levels": false, "only": "bn" })).unwrap();
        assert!(app.call("change", json!({ "levels": "maybe" })).is_err());
        assert!(app.call("choose", json!(["en", "ja"])).is_err());
        assert_eq!(app.call("missing", json!(["en", "ja"])).unwrap().as_array().unwrap().len(), 1);
        app.call("choose", json!(["en"])).unwrap();
        let settings = Yapadoo::open(&folder).settings();
        assert_eq!(
            (settings.levels, settings.only, settings.languages),
            (false, None, vec!["en".into()])
        );
        assert_eq!(fs::read_dir(folder.join("models")).unwrap().count(), 3, "Bangla is gone");
        assert_eq!(app.call("state", Value::Null).unwrap()["ready"], true);
        fs::remove_dir_all(folder).unwrap();
    }
}
