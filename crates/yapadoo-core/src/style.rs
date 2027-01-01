//! Tidies recognized text before it is pasted, in the style chosen for the app it goes to.
//!
//! Everything here is a plain rule. Words are never replaced by others.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::cleanup::{follow_commands, remove_repeats, trim_end_comma};
use crate::learn::normal;

/// How a text is written down. Every style keeps the words.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Capitals and punctuation as recognized.
    #[default]
    Formal,
    /// Fewer commas, and no period at the end.
    Casual,
    /// As casual, and without capitals.
    VeryCasual,
}

impl Style {
    pub const ALL: [Self; 3] = [Self::Formal, Self::Casual, Self::VeryCasual];

    pub fn name(self) -> &'static str {
        match self {
            Self::Formal => "Formal",
            Self::Casual => "Casual",
            Self::VeryCasual => "Very casual",
        }
    }

    /// The same message in this style, to show what it does.
    pub fn example(self) -> &'static str {
        match self {
            Self::Formal => "Hey, are you free for lunch tomorrow? Let’s do 12, if that works for you.",
            Self::Casual => "Hey are you free for lunch tomorrow? Let’s do 12 if that works for you",
            Self::VeryCasual => "hey are you free for lunch tomorrow? let’s do 12 if that works for you",
        }
    }
}

/// What people use an app for. Apps of one group share a style.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Personal,
    Work,
    Email,
    #[default]
    Other,
}

impl Group {
    pub const ALL: [Self; 4] = [Self::Personal, Self::Work, Self::Email, Self::Other];

    pub fn name(self) -> &'static str {
        match self {
            Self::Personal => "Personal",
            Self::Work => "Work",
            Self::Email => "Email",
            Self::Other => "Other",
        }
    }

    /// The usual group of an app. `id` is a program's file name on Windows, a bundle ID on a Mac, a window class on
    /// Linux and a package name on Android.
    pub fn of(id: &str) -> Self {
        let id = id.to_lowercase();
        let id = id.strip_suffix(".exe").unwrap_or(&id);
        let known = |names: &[&str]| names.contains(&id);
        if known(PERSONAL) {
            Self::Personal
        } else if known(WORK) {
            Self::Work
        } else if known(EMAIL) {
            Self::Email
        } else {
            Self::Other
        }
    }
}

#[rustfmt::skip]
const PERSONAL: &[&str] = &[
    "whatsapp", "whatsapp.root", "net.whatsapp.whatsapp", "com.whatsapp", "whatsapp-desktop", "zapzap",
    "telegram", "ru.keepcoder.telegram", "com.tdesktop.telegram", "org.telegram.desktop", "telegramdesktop",
    "org.telegram.messenger", "org.telegram.messenger.web", "org.thunderdog.challegram",
    "signal", "org.whispersystems.signal-desktop", "org.thoughtcrime.securesms",
    "messenger", "com.facebook.archon", "com.facebook.orca", "com.facebook.mlite", "com.facebook.katana",
    "discord", "com.hnc.discord", "com.discord",
    "com.apple.mobilesms", "com.google.android.apps.messaging", "com.samsung.android.messaging",
    "instagram", "com.instagram.android", "com.instagram.barcelona", "com.snapchat.android",
    "viber", "com.viber.osx", "com.viber.voip", "imoim", "com.imo.android.imoim",
    "wechat", "weixin", "com.tencent.xinwechat", "com.tencent.mm", "line", "jp.naver.line.mac", "jp.naver.line.android",
    "element", "im.riot.app", "im.vector.app", "com.reddit.frontpage", "com.twitter.android",
];

#[rustfmt::skip]
const WORK: &[&str] = &[
    "slack", "com.tinyspeck.slackmacgap", "com.slack",
    "teams", "ms-teams", "com.microsoft.teams", "com.microsoft.teams2", "teams-for-linux",
    "zoom", "us.zoom.xos", "us.zoom.videomeetings", "webex", "com.cisco.webexmeetingsapp", "ciscocollabhost",
    "notion", "notion.id", "com.notion.android", "notion.android", "linear", "com.linear", "asana", "com.asana.app",
    "com.google.android.apps.dynamite", "mattermost", "mattermost.desktop", "com.mattermost.rn",
    "com.linkedin.android",
];

#[rustfmt::skip]
const EMAIL: &[&str] = &[
    "outlook", "olk", "com.microsoft.outlook", "com.microsoft.office.outlook",
    "com.apple.mail", "hxoutlook", "com.google.android.gm", "com.samsung.android.email.provider",
    "thunderbird", "org.mozilla.thunderbird", "net.thunderbird.android", "com.fsck.k9", "thunderbird-esr",
    "geary", "org.gnome.geary", "evolution", "org.gnome.evolution", "kmail", "org.kde.kmail2", "mailspring",
    "proton mail", "ch.protonmail.desktop", "ch.protonmail.android", "com.readdle.smartemail-mac", "com.readdle.spark",
    "com.superhuman.electron", "com.yahoo.mobile.client.android.mail",
];

/// An app the user dictated into.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppUsed {
    /// What people call it.
    pub name: String,
    /// Where the user moved it. `None` leaves it in [`Group::of`].
    #[serde(default)]
    pub group: Option<Group>,
}

/// What to do with a text before it is pasted. Part of the settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PostProcessing {
    /// Leave out "um" and "uh". This one is up to the caller: [`crate::Transcript`] has the text with and without.
    pub fillers: bool,
    /// Leave out words said twice by accident.
    pub repeats: bool,
    /// Turn "new line" and "new paragraph" into one.
    pub commands: bool,
    /// Groups that aren't listed are formal.
    pub styles: BTreeMap<Group, Style>,
    /// By the ID of the app.
    pub apps: BTreeMap<String, AppUsed>,
}

impl Default for PostProcessing {
    fn default() -> Self {
        Self {
            fillers: true,
            repeats: true,
            commands: true,
            styles: BTreeMap::new(),
            apps: BTreeMap::new(),
        }
    }
}

impl PostProcessing {
    /// Remembers an app, so that the user can choose its group. Returns whether anything changed.
    pub fn used(&mut self, id: &str, name: &str) -> bool {
        match self.apps.get_mut(id) {
            Some(app) if app.name == name => false,
            Some(app) => {
                app.name = name.into();
                true
            }
            None => {
                let (name, group) = (name.into(), None);
                self.apps.insert(id.into(), AppUsed { name, group });
                true
            }
        }
    }

    pub fn group(&self, app: Option<&str>) -> Group {
        app.map_or(Group::Other, |id| {
            self.apps.get(id).and_then(|app| app.group).unwrap_or_else(|| Group::of(id))
        })
    }

    pub fn style(&self, group: Group) -> Style {
        self.styles.get(&group).copied().unwrap_or_default()
    }

    /// The text to paste. `app` is the ID of the app it goes to, if that is known. `names` keep their capitals.
    pub fn apply(&self, text: &str, language: &str, app: Option<&str>, names: &[String]) -> String {
        let mut text = text.to_string();
        if self.repeats {
            text = remove_repeats(&text, language);
        }
        if self.commands {
            text = follow_commands(&text, language);
        }
        restyle(&text, language, self.style(self.group(app)), names)
    }
}

/// Words a sentence can open with that need no comma after them in a chat.
const OPENERS: &[&str] = &[
    "hey", "hi", "hello", "yes", "yeah", "yep", "ok", "okay", "so", "well", "oh", "thanks", "sure", "also", "anyway", "actually", "please",
];
/// Words that need no comma before them in a chat.
const JOINERS: &[&str] = &[
    "and", "but", "or", "so", "if", "because", "too", "then", "though", "please", "right", "when",
];
/// Abbreviations that keep their dot.
const DOTTED: &[&str] = &[
    "etc.", "mr.", "mrs.", "ms.", "dr.", "jr.", "sr.", "inc.", "ltd.", "co.", "st.", "vs.",
];

fn restyle(text: &str, language: &str, style: Style, names: &[String]) -> String {
    if style == Style::Formal {
        return text.into();
    }
    let text = without_last_period(&fewer_commas(text));
    if style == Style::VeryCasual {
        lowercase(&text, language, names)
    } else {
        text
    }
}

fn without_last_period(text: &str) -> String {
    let trimmed = text.trim_end();
    let last = trimmed.split_whitespace().next_back().unwrap_or_default();
    let without = trimmed.strip_suffix(['.', '।', '。']).unwrap_or(trimmed);
    // "etc.", "p.m." and "..." mean something.
    let inner = last.strip_suffix('.').unwrap_or_default();
    if DOTTED.contains(&last.to_lowercase().as_str()) || inner.contains('.') && !inner.contains(['/', '@']) && !is_number(inner) {
        return trimmed.into();
    }
    without.into()
}

fn is_number(text: &str) -> bool {
    text.chars().all(|c| c.is_numeric() || ".,".contains(c))
}

/// Only for commas next to known English words, so other languages keep theirs.
fn fewer_commas(text: &str) -> String {
    let parts: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    let mut out = String::with_capacity(text.len());
    let mut opens = true;
    for (i, part) in parts.iter().enumerate() {
        let word = part.trim_end();
        let bare = |word: &str| word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        let drop = word.ends_with(',')
            && ((opens && OPENERS.contains(&bare(word).as_str()))
                || parts.get(i + 1).is_some_and(|next| JOINERS.contains(&bare(next).as_str())));
        if drop {
            out.push_str(trim_end_comma(word));
            out.push_str(&part[word.len()..]);
        } else {
            out.push_str(part);
        }
        if !word.is_empty() {
            opens = word.ends_with(['.', '?', '!', '…']);
        }
        opens |= part.ends_with('\n');
    }
    out
}

/// Lowers every word but names and those with capitals inside, such as "PDF" and "iPhone".
fn lowercase(text: &str, language: &str, names: &[String]) -> String {
    let parts: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    let bare = |part: &str| normal(part.trim_matches(|c: char| !c.is_alphanumeric()));
    let words: Vec<String> = parts.iter().map(|part| bare(part).trim_end_matches("'s").to_string()).collect();
    let names: Vec<Vec<String>> = names
        .iter()
        .map(|name| {
            name.split_whitespace()
                .map(|word| bare(word).trim_end_matches("'s").to_string())
                .collect::<Vec<_>>()
        })
        .filter(|name| !name.is_empty())
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (i, part) in parts.iter().enumerate() {
        let here = names
            .iter()
            .filter(|name| words[i..].starts_with(name))
            .map(Vec::len)
            .max()
            .unwrap_or(0);
        kept = here.max(kept);
        if kept > 0 {
            kept -= 1;
            out.push_str(part);
            continue;
        }
        let mut letters = part.chars().filter(|c| c.is_alphabetic());
        let plain = letters.next().is_some_and(char::is_uppercase) && !letters.any(char::is_uppercase);
        if plain {
            out.extend(part.chars().flat_map(|c| lower(c, language)));
        } else {
            out.push_str(part);
        }
    }
    out
}

fn lower(c: char, language: &str) -> impl Iterator<Item = char> {
    let turkic = language == "tr" || language.starts_with("az");
    let c = match c {
        'I' if turkic => 'ı',
        'İ' if turkic => 'i',
        c => c,
    };
    c.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn styled(style: Style) -> PostProcessing {
        PostProcessing {
            styles: Group::ALL.map(|group| (group, style)).into(),
            ..PostProcessing::default()
        }
    }

    fn names() -> Vec<String> {
        vec!["Rafid".into(), "Cox's Bazar".into()]
    }

    #[test]
    fn the_examples_are_true() {
        for style in Style::ALL {
            assert_eq!(styled(style).apply(Style::Formal.example(), "en", None, &[]), style.example());
        }
    }

    #[test]
    fn formal_changes_nothing() {
        let text = "Well, yes. I think so, too.";
        assert_eq!(PostProcessing::default().apply(text, "en", Some("slack"), &[]), text);
    }

    #[test]
    fn casual_keeps_what_has_a_meaning() {
        for (text, casual) in [
            ("Is that so?", "Is that so?"),
            ("Wait...", "Wait..."),
            ("Bring pens, paper, etc.", "Bring pens, paper, etc."),
            ("See you at 5 p.m.", "See you at 5 p.m."),
            ("It costs 3.50.", "It costs 3.50"),
            ("Go to example.com.", "Go to example.com."),
            ("Red, green, and blue.", "Red, green and blue"),
            ("One. Two.", "One. Two"),
            ("কাল দেখা হবে। ভালো থেকো।", "কাল দেখা হবে। ভালো থেকো"),
            ("", ""),
        ] {
            assert_eq!(styled(Style::Casual).apply(text, "en", None, &[]), casual);
        }
    }

    #[test]
    fn very_casual_keeps_names_and_acronyms() {
        let post = styled(Style::VeryCasual);
        assert_eq!(
            post.apply(
                "I told Rafid's team. The PDF is on John's iPhone in Cox’s Bazar.",
                "en",
                None,
                &names()
            ),
            "i told Rafid's team. the PDF is on john's iPhone in Cox’s Bazar"
        );
        assert_eq!(post.apply("Isparta'da. İyi.", "tr", None, &[]), "ısparta'da. iyi");
    }

    #[test]
    fn each_app_gets_the_style_of_its_group() {
        let mut post = PostProcessing::default();
        post.styles.insert(Group::Personal, Style::VeryCasual);
        let text = "See you.";
        for id in ["WhatsApp.exe", "net.whatsapp.WhatsApp", "com.whatsapp", "TelegramDesktop"] {
            assert_eq!(post.apply(text, "en", Some(id), &[]), "see you", "{id}");
        }
        assert_eq!(post.apply(text, "en", Some("firefox"), &[]), text);
        assert_eq!(post.apply(text, "en", None, &[]), text);

        assert!(post.used("firefox", "Firefox"));
        assert!(!post.used("firefox", "Firefox"));
        assert_eq!(post.apply(text, "en", Some("firefox"), &[]), text);
        post.apps.get_mut("firefox").unwrap().group = Some(Group::Personal);
        assert_eq!(post.apply(text, "en", Some("firefox"), &[]), "see you");
    }

    #[test]
    fn known_apps_are_written_as_they_are_compared_and_in_one_group() {
        let all: Vec<&&str> = PERSONAL.iter().chain(WORK).chain(EMAIL).collect();
        for (i, id) in all.iter().enumerate() {
            assert_eq!(id.to_lowercase(), ***id);
            assert!(!all[..i].contains(id), "{id}");
        }
    }

    #[test]
    fn each_part_can_be_turned_off() {
        let text = "I saw the the note, new line, and left.";
        let mut post = PostProcessing::default();
        assert_eq!(post.apply(text, "en", None, &[]), "I saw the note\nAnd left.");
        post.repeats = false;
        assert_eq!(post.apply(text, "en", None, &[]), "I saw the the note\nAnd left.");
        post.commands = false;
        assert_eq!(post.apply(text, "en", None, &[]), text);
    }
}
