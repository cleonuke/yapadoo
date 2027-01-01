//! What each system does its own way with windows.

use slint::winit_030::winit::window::{Window, WindowAttributes};

/// How far the overlay is from the bottom of the screen.
const MARGIN: f64 = 24.0;

/// Left, top, width and height.
#[cfg(not(target_os = "macos"))]
type Area = (f64, f64, f64, f64);

/// Where a window of this size goes: centered at the bottom of an area. All in pixels.
#[cfg(not(target_os = "macos"))]
fn bottom(window: &Window, (left, top, width, height): Area, scale: f64) {
    use slint::winit_030::winit::dpi::PhysicalPosition;
    let size = window.outer_size();
    let x = left + (width - f64::from(size.width)) / 2.0;
    let y = top + height - f64::from(size.height) - MARGIN * scale;
    window.set_outer_position(PhysicalPosition::new(x, y));
}

pub use system::*;

#[cfg(target_os = "linux")]
mod system {
    use std::process::Command;
    use std::sync::LazyLock;

    use slint::winit_030::winit::platform::x11::{WindowAttributesExtX11 as _, WindowType};
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
    use x11rb::rust_connection::RustConnection;

    use super::*;

    pub fn main_attributes(attributes: WindowAttributes) -> WindowAttributes {
        attributes.with_name("yapadoo-desktop", "yapadoo-desktop")
    }

    /// The window manager leaves it alone, so it never gets the focus and is on every workspace.
    pub fn overlay_attributes(attributes: WindowAttributes) -> WindowAttributes {
        attributes
            .with_name("yapadoo-desktop", "yapadoo-desktop")
            .with_override_redirect(true)
            .with_x11_window_type(vec![WindowType::Notification])
    }

    pub fn show_overlay(window: &Window) {
        if let Some((pointer, work)) = ask() {
            let inside = |(x, y): (f64, f64), at: (f64, f64), size: (f64, f64)| {
                (at.0..at.0 + size.0).contains(&x) && (at.1..at.1 + size.1).contains(&y)
            };
            let mut monitors = window.available_monitors().map(|monitor| {
                let (at, size) = (monitor.position(), monitor.size());
                let at = (f64::from(at.x), f64::from(at.y));
                (at, (f64::from(size.width), f64::from(size.height)), monitor.scale_factor())
            });
            if let Some((at, size, scale)) = monitors.find(|(at, size, _)| inside(pointer, *at, *size)) {
                // X11 only knows one work area for all monitors together.
                let (left, top) = (at.0.max(work.0), at.1.max(work.1));
                let right = (at.0 + size.0).min(work.0 + work.2);
                let low = (at.1 + size.1).min(work.1 + work.3);
                bottom(window, (left, top, right - left, low - top), scale);
            }
        }
        window.set_visible(true);
    }

    pub fn hide_overlay(window: &Window) {
        window.set_visible(false);
    }

    /// Where the pointer is, and the part of the screen that panels leave free.
    fn ask() -> Option<((f64, f64), Area)> {
        static X11: LazyLock<Option<(RustConnection, usize)>> = LazyLock::new(|| x11rb::connect(None).ok());
        let (x11, screen) = X11.as_ref()?;
        let screen = &x11.setup().roots[*screen];
        let pointer = x11.query_pointer(screen.root).ok()?.reply().ok()?;
        let atom = x11.intern_atom(false, b"_NET_WORKAREA").ok()?.reply().ok()?.atom;
        let areas = x11
            .get_property(false, screen.root, atom, AtomEnum::CARDINAL, 0, 4)
            .ok()?
            .reply()
            .ok()?;
        let area: Vec<f64> = areas.value32().into_iter().flatten().map(f64::from).collect();
        let whole = (0.0, 0.0, f64::from(screen.width_in_pixels), f64::from(screen.height_in_pixels));
        let work = <[f64; 4]>::try_from(area).map_or(whole, |[x, y, width, height]| (x, y, width, height));
        Some(((f64::from(pointer.root_x), f64::from(pointer.root_y)), work))
    }

    /// Whether the user asked for less movement on the screen.
    pub fn prefers_still() -> bool {
        static ANSWER: LazyLock<bool> = LazyLock::new(|| {
            let answer = Command::new("gsettings")
                .args(["get", "org.gnome.desktop.interface", "enable-animations"])
                .output();
            answer.is_ok_and(|answer| answer.stdout.starts_with(b"false"))
        });
        *ANSWER
    }

    pub fn show_in_dock(_: bool) {}
    pub fn on_reopen(_: impl Fn() + 'static) {}
}

#[cfg(windows)]
mod system {
    use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows as _;
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetCursorPos, GetWindowLongPtrW, HWND_TOPMOST, SPI_GETCLIENTAREAANIMATION, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };

    use super::*;

    pub fn main_attributes(attributes: WindowAttributes) -> WindowAttributes {
        attributes
    }

    pub fn overlay_attributes(attributes: WindowAttributes) -> WindowAttributes {
        attributes.with_active(false).with_skip_taskbar(true).with_undecorated_shadow(false)
    }

    fn handle(window: &Window) -> Option<HWND> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
            _ => None,
        }
    }

    pub fn show_overlay(window: &Window) {
        let Some(handle) = handle(window) else { return };
        // SAFETY: the handle belongs to a window that lives as long as the borrow, and every pointer is to a local value
        // of the size that is passed along.
        unsafe {
            let mut pointer = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pointer);
            let zero = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let mut monitor = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                rcMonitor: zero,
                rcWork: zero,
                dwFlags: 0,
            };
            if GetMonitorInfoW(MonitorFromPoint(pointer, MONITOR_DEFAULTTOPRIMARY), &mut monitor) != 0 {
                let RECT {
                    left,
                    top,
                    right,
                    bottom: low,
                } = monitor.rcWork;
                let area = (left.into(), top.into(), (right - left).into(), (low - top).into());
                bottom(window, area, window.scale_factor());
            }
            // winit replaces these whenever it changes the window.
            let style = GetWindowLongPtrW(handle, GWL_EXSTYLE);
            SetWindowLongPtrW(handle, GWL_EXSTYLE, style | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize);
            SetWindowPos(handle, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
            ShowWindow(handle, SW_SHOWNOACTIVATE);
        }
    }

    pub fn hide_overlay(window: &Window) {
        if let Some(handle) = handle(window) {
            // SAFETY: as above.
            unsafe { ShowWindow(handle, SW_HIDE) };
        }
    }

    /// Whether the user asked for less movement on the screen.
    pub fn prefers_still() -> bool {
        let mut animations = 1;
        // SAFETY: this question is answered with a BOOL, which is what the pointer is to.
        let known = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animations).cast(), 0) };
        known != 0 && animations == 0
    }

    pub fn show_in_dock(_: bool) {}
    pub fn on_reopen(_: impl Fn() + 'static) {}
}

#[cfg(target_os = "macos")]
mod system {
    use objc2::rc::Retained;
    use objc2::{DefinedClass as _, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationPolicy, NSEvent, NSScreen, NSView, NSWindow, NSWindowCollectionBehavior, NSWorkspace,
    };
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSObject, NSObjectProtocol, NSPoint, NSPointInRect};
    use slint::winit_030::winit::platform::macos::WindowAttributesExtMacOS as _;
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};

    use super::*;

    /// The page continues under the window's buttons.
    pub fn main_attributes(attributes: WindowAttributes) -> WindowAttributes {
        attributes
            .with_titlebar_transparent(true)
            .with_title_hidden(true)
            .with_fullsize_content_view(true)
    }

    pub fn overlay_attributes(attributes: WindowAttributes) -> WindowAttributes {
        attributes.with_active(false).with_has_shadow(false)
    }

    fn native(window: &Window) -> Option<Retained<NSWindow>> {
        match window.window_handle().ok()?.as_raw() {
            // SAFETY: winit's handle points to the view of a window that is still open, and we're on the main thread.
            RawWindowHandle::AppKit(handle) => unsafe { handle.ns_view.cast::<NSView>().as_ref() }.window(),
            _ => None,
        }
    }

    pub fn show_overlay(window: &Window) {
        let (Some(window), Some(main)) = (native(window), MainThreadMarker::new()) else {
            return;
        };
        let pointer = NSEvent::mouseLocation();
        let screens = NSScreen::screens(main);
        let screen = screens.iter().find(|screen| NSPointInRect(pointer, screen.frame()));
        if let Some(screen) = screen.or_else(|| NSScreen::mainScreen(main)) {
            let (free, size) = (screen.visibleFrame(), window.frame().size);
            window.setFrameOrigin(NSPoint::new(
                free.origin.x + (free.size.width - size.width) / 2.0,
                free.origin.y + MARGIN,
            ));
        }
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        // Unlike showing it in the usual way, this leaves the keyboard with the window that has it.
        window.orderFrontRegardless();
    }

    pub fn hide_overlay(window: &Window) {
        if let Some(window) = native(window) {
            window.orderOut(None);
        }
    }

    /// Whether the user asked for less movement on the screen.
    pub fn prefers_still() -> bool {
        NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }

    /// Without a window, Yapadoo is only in the menu bar.
    pub fn show_in_dock(shown: bool) {
        if let Some(main) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main).setActivationPolicy(if shown {
                NSApplicationActivationPolicy::Regular
            } else {
                NSApplicationActivationPolicy::Accessory
            });
        }
    }

    struct Ivars {
        action: Box<dyn Fn()>,
    }

    define_class!(
        // SAFETY: NSObject has no rules for its subclasses, and this one doesn't implement Drop.
        #[unsafe(super = NSObject)]
        #[thread_kind = MainThreadOnly]
        #[ivars = Ivars]
        struct Reopened;

        unsafe impl NSObjectProtocol for Reopened {}

        impl Reopened {
            #[unsafe(method(reopened:reply:))]
            fn reopened(&self, _event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
                (self.ivars().action)();
            }
        }
    );

    /// Calls `action` when the user opens Yapadoo again while it runs, for example from the Dock.
    pub fn on_reopen(action: impl Fn() + 'static) {
        const CORE: u32 = u32::from_be_bytes(*b"aevt");
        const REOPEN: u32 = u32::from_be_bytes(*b"rapp");
        let Some(main) = MainThreadMarker::new() else { return };
        let target = Reopened::alloc(main).set_ivars(Ivars { action: Box::new(action) });
        // SAFETY: NSObject's init has this signature, the selector takes the two descriptors that the manager sends, and
        // the target is never freed.
        unsafe {
            let target: Retained<Reopened> = msg_send![super(target), init];
            let _: () = msg_send![
                &*NSAppleEventManager::sharedAppleEventManager(),
                setEventHandler: &*target,
                andSelector: sel!(reopened:reply:),
                forEventClass: CORE,
                andEventID: REOPEN,
            ];
            std::mem::forget(target);
        }
    }
}
