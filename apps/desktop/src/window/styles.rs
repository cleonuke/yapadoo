//! The Styles and Post-processing pages.

use slint::SharedString;
use yapadoo_core::style::{Group, Style};

use super::{Ui, at, fill};
use crate::ui::{Dialog, Styled};

/// What the pages are in the middle of.
#[derive(Default)]
pub struct Styles {
    group: usize,
    /// The IDs of the apps on show.
    apps: Vec<String>,
    /// The app whose group is being chosen.
    moving: Option<String>,
}

fn usual(group: Group) -> &'static str {
    match group {
        Group::Personal => "WhatsApp, Telegram, Messenger and other chats start here.",
        Group::Work => "Slack, Teams, Zoom and Notion start here.",
        Group::Email => "Outlook, Thunderbird, Apple Mail and others start here.",
        Group::Other => "Everything else starts here.",
    }
}

impl Ui {
    pub(super) fn fill_styles(&mut self) {
        let post = self.app.settings().post.clone();
        let group = Group::ALL[self.styles.group];
        let mut apps: Vec<_> = post.apps.iter().filter(|(id, _)| post.group(Some(id)) == group).collect();
        apps.sort_by_key(|(_, app)| app.name.to_lowercase());
        self.styles.apps = apps.iter().map(|(id, _)| (*id).clone()).collect();
        fill(
            &self.models.group_apps,
            apps.iter().map(|(_, app)| app.name.as_str().into()).collect(),
        );
        let data = self.data();
        data.set_group(self.styles.group as i32);
        data.set_style(Style::ALL.iter().position(|style| *style == post.style(group)).unwrap_or(0) as i32);
        data.set_usual_apps(usual(group).into());
    }

    pub(super) fn fill_post(&self) {
        let post = self.app.settings().post.clone();
        let data = self.data();
        data.set_fillers(post.fillers);
        data.set_repeats(post.repeats);
        data.set_commands(post.commands);
    }

    /// What Settings says next to the names of the pages.
    pub(super) fn fill_style_summaries(&self) {
        let post = self.app.settings().post.clone();
        let first = post.style(Group::ALL[0]);
        let same = Group::ALL.iter().all(|group| post.style(*group) == first);
        let on = [post.fillers, post.repeats, post.commands].iter().filter(|on| **on).count();
        let data = self.data();
        data.set_style_summary(if same { first.name() } else { "By app" }.into());
        data.set_post_summary(["Off", "1 of 3 on", "2 of 3 on", "On"][on].into());
    }

    pub(super) fn show_group(&mut self, i: i32) {
        self.styles.group = usize::try_from(i).unwrap_or(0).min(Group::ALL.len() - 1);
        self.fill_styles();
    }

    pub(super) fn set_style(&mut self, i: i32) {
        let Some(style) = at(&Style::ALL, i).copied() else { return };
        let group = Group::ALL[self.styles.group];
        self.change(|settings| {
            settings.post.styles.insert(group, style);
        });
    }

    pub(super) fn choose_group(&mut self, i: i32) {
        let Some(id) = at(&self.styles.apps, i).cloned() else { return };
        let name = self.app.settings().post.apps.get(&id).map(|app| app.name.clone());
        self.styles.moving = Some(id);
        let data = self.data();
        data.set_moving(name.unwrap_or_default().into());
        data.set_dialog(Dialog::Move);
    }

    pub(super) fn move_to(&mut self, i: i32) {
        self.data().set_dialog(Dialog::None);
        let (Some(group), Some(id)) = (at(&Group::ALL, i).copied(), self.styles.moving.take()) else {
            return;
        };
        self.change(|settings| {
            if let Some(app) = settings.post.apps.get_mut(&id) {
                app.group = Some(group).filter(|group| *group != Group::of(&id));
            }
        });
    }
}

pub fn groups() -> Vec<SharedString> {
    Group::ALL.iter().map(|group| group.name().into()).collect()
}

pub fn choices() -> Vec<Styled> {
    let choice = |style: &Style| Styled {
        name: style.name().into(),
        example: style.example().into(),
    };
    Style::ALL.iter().map(choice).collect()
}
