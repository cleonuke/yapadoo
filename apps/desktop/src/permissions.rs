//! macOS asks before an app may listen or type. Other systems don't, or say so when recording starts.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Granted,
    /// Not asked yet.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Unasked,
    /// Only the user can change this now, in System Settings.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Denied,
    /// Only for the apps the user chose. macOS then hides the keyboard from us and drops the keys we press.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Partial,
}

#[cfg(not(target_os = "macos"))]
mod system {
    use super::Permission;

    pub fn microphone() -> Permission {
        Permission::Granted
    }
    pub fn request_microphone(_: impl Fn() + 'static) {
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer").arg("ms-settings:privacy-microphone").spawn();
    }
    pub fn open_sound_settings() {
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer").arg("ms-settings:sound").spawn();
        #[cfg(target_os = "linux")]
        let _ = ["gnome-control-center", "systemsettings", "pavucontrol"].iter().find(|app| {
            let mut command = std::process::Command::new(app);
            match **app {
                "gnome-control-center" => command.arg("sound"),
                "systemsettings" => command.arg("kcm_pulseaudio"),
                _ => &mut command,
            };
            command.spawn().is_ok()
        });
    }
    pub fn accessibility() -> Permission {
        Permission::Granted
    }
    pub fn request_accessibility() {}
    pub fn has_app_choice() -> bool {
        false
    }
}

#[cfg(target_os = "macos")]
mod system {
    use std::process::Command;
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};

    use super::Permission;
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn CGPreflightPostEventAccess() -> bool;
        fn CGRequestPostEventAccess() -> bool;
    }

    const CHECK: &str = "--check-access";
    const REQUEST: &str = "--request-access";

    /// Answers and exits if this process was only started for a question about access.
    ///
    /// Core Graphics keeps its first answer for as long as a process lives, so the app asks through a new one.
    pub fn answer_if_asked() {
        let answer = match std::env::args().nth(1).as_deref() {
            // SAFETY: neither function takes arguments.
            Some(CHECK) => unsafe { CGPreflightPostEventAccess() },
            Some(REQUEST) => unsafe { CGRequestPostEventAccess() },
            _ => return,
        };
        std::process::exit(i32::from(!answer));
    }

    fn ask(question: &str) -> bool {
        let app = std::env::current_exe();
        // If asking fails, don't stand in the way: this only makes the warnings better.
        app.and_then(|app| Command::new(app).arg(question).status())
            .map_or(true, |status| status.success())
    }

    /// Since macOS 27.3 the user can allow only some apps to be controlled.
    pub fn has_app_choice() -> bool {
        static ANSWER: LazyLock<bool> = LazyLock::new(|| {
            let version = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
            (version.majorVersion, version.minorVersion) >= (27, 3)
        });
        *ANSWER
    }

    pub fn microphone() -> Permission {
        // SAFETY: a constant exported by AVFoundation, and a class method that accepts it.
        let status = unsafe { AVMediaTypeAudio.map(|audio| AVCaptureDevice::authorizationStatusForMediaType(audio)) };
        match status {
            Some(AVAuthorizationStatus::Authorized) => Permission::Granted,
            Some(AVAuthorizationStatus::NotDetermined) => Permission::Unasked,
            _ => Permission::Denied,
        }
    }

    /// Shows the system's question the first time, and opens System Settings after that.
    pub fn request_microphone(answered: impl Fn() + 'static) {
        if microphone() == Permission::Denied {
            return open("Privacy_Microphone");
        }
        let handler = RcBlock::new(move |_: Bool| answered());
        // SAFETY: as in `microphone`. AVFoundation copies the block, so it outlives this call.
        unsafe {
            if let Some(audio) = AVMediaTypeAudio {
                AVCaptureDevice::requestAccessForMediaType_completionHandler(audio, &handler);
            }
        }
    }

    pub fn accessibility() -> Permission {
        /// The last answer about access to all apps, and when we got it.
        static ALL_APPS: Mutex<Option<(bool, Instant)>> = Mutex::new(None);
        let mut all_apps = ALL_APPS.lock().expect("no code panics while holding this");
        // SAFETY: takes no arguments and only reads this process's status.
        if !unsafe { AXIsProcessTrusted() } {
            *all_apps = None;
            return Permission::Denied;
        }
        if !has_app_choice() {
            return Permission::Granted;
        }
        // Going from all apps to some takes removing Yapadoo from the list first, so only a no needs asking again.
        let known = all_apps.filter(|(yes, at)| *yes || at.elapsed() < Duration::from_secs(1));
        let (yes, _) = *all_apps.insert(known.unwrap_or_else(|| (ask(CHECK), Instant::now())));
        if yes { Permission::Granted } else { Permission::Partial }
    }

    pub fn open_sound_settings() {
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.sound")
            .spawn();
    }

    pub fn request_accessibility() {
        if has_app_choice() {
            // Puts Yapadoo in the list that the + button shows.
            ask(REQUEST);
        }
        open("Privacy_Accessibility");
    }

    fn open(pane: &str) {
        let url = format!("x-apple.systempreferences:com.apple.preference.security?{pane}");
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
}

pub use system::*;
