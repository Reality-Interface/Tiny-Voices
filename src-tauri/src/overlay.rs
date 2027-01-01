//! Focus-safe 240x52 floating recording overlay management.

use platform::PlatformBackend;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Position, Size, WebviewWindow};
use tiny_voices_core::DictationState;

const OVERLAY_WIDTH: i32 = 240;
const OVERLAY_HEIGHT: i32 = 52;

/// Applies native non-activating / always-on-top window flags to the `overlay` window.
pub fn init_overlay(app: &AppHandle, platform: &dyn PlatformBackend) {
    let Some(win) = app.get_webview_window("overlay") else {
        return;
    };
    let _ = win.set_size(Size::Logical(LogicalSize::new(
        OVERLAY_WIDTH as f64,
        OVERLAY_HEIGHT as f64,
    )));
    apply_platform_flags(&win, platform);
    let _ = win.hide();
}

/// Synchronizes overlay visibility and multi-monitor position with the active [`DictationState`].
pub fn sync_overlay_for_state(
    app: &AppHandle,
    platform: &dyn PlatformBackend,
    state: DictationState,
) {
    let Some(win) = app.get_webview_window("overlay") else {
        return;
    };
    if state.shows_overlay() {
        let (x, y) = platform.default_overlay_position(OVERLAY_WIDTH, OVERLAY_HEIGHT);
        let _ = win.set_position(Position::Logical(LogicalPosition::new(x as f64, y as f64)));
        apply_platform_flags(&win, platform);
        let _ = win.show();
    } else {
        let _ = win.hide();
    }
}

fn apply_platform_flags(win: &WebviewWindow, platform: &dyn PlatformBackend) {
    #[cfg(target_os = "windows")]
    if let Ok(hwnd) = win.hwnd() {
        // SAFETY: `hwnd.0` is the live Win32 window handle owned by Tauri's `overlay` webview.
        unsafe {
            let _ = platform.configure_overlay_window(hwnd.0 as isize);
        }
    }

    #[cfg(target_os = "macos")]
    if let Ok(ns_win) = win.ns_window() {
        // SAFETY: `ns_win` is the live AppKit NSWindow pointer owned by Tauri's `overlay` webview.
        unsafe {
            let _ = platform.configure_overlay_window(ns_win as isize);
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let _ = (win, platform);
}
