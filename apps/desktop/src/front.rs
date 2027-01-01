//! Which app the user is typing in, to write in the style chosen for it.

/// An app, by the ID that [`yapadoo_core::style::Group::of`] knows, and by the name people know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Front {
    pub id: String,
    pub name: String,
}

/// `None` if the system doesn't say, as on Wayland, or if it's Yapadoo itself.
pub fn app() -> Option<Front> {
    find().filter(|app| !app.id.is_empty() && !app.id.contains("yapadoo"))
}

#[cfg(target_os = "macos")]
fn find() -> Option<Front> {
    let app = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let id = app.bundleIdentifier()?.to_string();
    let name = app.localizedName().map_or_else(|| id.clone(), |name| name.to_string());
    Some(Front {
        id: id.to_lowercase(),
        name,
    })
}

#[cfg(target_os = "linux")]
fn find() -> Option<Front> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
    let (connection, screen) = x11rb::connect(None).ok()?;
    let root = connection.setup().roots[screen].root;
    let active = connection.intern_atom(true, b"_NET_ACTIVE_WINDOW").ok()?.reply().ok()?.atom;
    let window = connection
        .get_property(false, root, active, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?
        .value32()?
        .next()?;
    let class = connection
        .get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)
        .ok()?
        .reply()
        .ok()?
        .value;
    // The instance, then the class, each ending in a zero.
    let class = class.split(|byte| *byte == 0).nth(1)?;
    let class = String::from_utf8_lossy(class);
    Some(Front {
        id: class.to_lowercase(),
        name: readable(&class),
    })
}

/// "org.gnome.Geary" is Geary, and "google-chrome" Google Chrome.
#[cfg(any(target_os = "linux", windows, test))]
fn readable(id: &str) -> String {
    let last = if id.matches('.').count() > 1 {
        id.rsplit('.').next().unwrap_or(id)
    } else {
        id
    };
    last.split(['-', '_', ' '])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(letters)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(windows)]
fn find() -> Option<Front> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetForegroundWindow, GetWindowThreadProcessId};
    use windows_sys::core::BOOL;

    /// Looks for a window of another process than the one in `found`.
    unsafe extern "system" fn other(window: windows_sys::Win32::Foundation::HWND, found: isize) -> BOOL {
        let mut id = 0;
        // SAFETY: `found` is the pair below, which outlives the search.
        unsafe {
            let (frame, inside) = &mut *(found as *mut (u32, u32));
            GetWindowThreadProcessId(window, &mut id);
            if id != 0 && id != *frame {
                *inside = id;
            }
            BOOL::from(*inside == 0)
        }
    }

    // SAFETY: plain queries. The search runs while `processes` is alive.
    let path = unsafe {
        let window = GetForegroundWindow();
        let mut processes = (0u32, 0u32);
        GetWindowThreadProcessId(window, &mut processes.0);
        let path = program(processes.0)?;
        // Apps from the Microsoft Store are shown inside of a window of Windows.
        if path.to_lowercase().ends_with("\\applicationframehost.exe") {
            EnumChildWindows(window, Some(other), &raw mut processes as isize);
            program(processes.1)?
        } else {
            path
        }
    };
    let file = path.rsplit('\\').next()?;
    let id = file.to_lowercase().trim_end_matches(".exe").to_string();
    let name = description(&path).unwrap_or_else(|| readable(&id));
    Some(Front { id, name })
}

/// The path of a running program.
#[cfg(windows)]
fn program(process: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    // SAFETY: the buffer is as long as it says, and the handle is checked and closed once.
    let found = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return None;
        }
        let found = QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(handle);
        found
    };
    (found != 0).then(|| String::from_utf16_lossy(&path[..length as usize]))
}

/// What a program calls itself, such as "Google Chrome".
#[cfg(windows)]
fn description(path: &str) -> Option<String> {
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let path = wide(path);
    // SAFETY: every result is checked. `value` points into `data`, and is copied before that goes away.
    unsafe {
        let size = GetFileVersionInfoSizeW(path.as_ptr(), std::ptr::null_mut());
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let query = |name: &str| {
            let (mut value, mut length) = (std::ptr::null_mut(), 0);
            let found = VerQueryValueW(data.as_ptr().cast(), wide(name).as_ptr(), &mut value, &mut length);
            (found != 0 && !value.is_null() && length > 0).then_some((value, length as usize))
        };
        let (language, length) = query("\\VarFileInfo\\Translation")?;
        if length < 4 {
            return None;
        }
        let language = language.cast::<[u16; 2]>().read_unaligned();
        let (text, length) = query(&format!(
            "\\StringFileInfo\\{:04x}{:04x}\\FileDescription",
            language[0], language[1]
        ))?;
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(text.cast::<u16>(), length));
        let text = text.trim_end_matches('\0').trim();
        (!text.is_empty() && text.chars().count() <= 40).then(|| text.to_string())
    }
}

#[test]
fn names_apps_by_their_class() {
    for (class, name) in [
        ("org.gnome.Geary", "Geary"),
        ("google-chrome", "Google Chrome"),
        ("firefox", "Firefox"),
        ("Slack", "Slack"),
    ] {
        assert_eq!(readable(class), name);
    }
}
