//! Focus-safe 240x52 floating recording overlay management (with expandable cohesive dropdown).

use platform::PlatformBackend;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, LogicalSize, Manager, Size, WebviewWindow};
#[cfg(not(target_os = "windows"))]
use tauri::{LogicalPosition, Position};
#[cfg(target_os = "windows")]
use tauri::{PhysicalPosition, Position};
use tiny_voices_core::{DictationState, ForegroundContext};

const OVERLAY_WIDTH: i32 = 240;
const OVERLAY_HEIGHT: i32 = 52;
const EXPANDED_MAX_HEIGHT: f64 = 320.0;

static OVERLAY_VISIBLE: AtomicBool = AtomicBool::new(false);
static OVERLAY_EXPANDED: AtomicBool = AtomicBool::new(false);
static OVERLAY_SEARCH_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Applies native non-activating / always-on-top window flags to the `overlay` window.
pub fn init_overlay(app: &AppHandle, platform: &dyn PlatformBackend) {
    let Some(win) = app.get_webview_window("overlay") else {
        return;
    };
    OVERLAY_VISIBLE.store(false, Ordering::Release);
    OVERLAY_EXPANDED.store(false, Ordering::Release);
    OVERLAY_SEARCH_ACTIVE.store(false, Ordering::Release);
    let _ = win.set_size(Size::Logical(LogicalSize::new(
        f64::from(OVERLAY_WIDTH),
        f64::from(OVERLAY_HEIGHT),
    )));
    apply_platform_flags(&win, platform);
    let _ = win.hide();
}

/// Synchronizes overlay visibility and multi-monitor position strictly on visibility transitions
/// so 25 Hz audio meter updates never fight UI dropdowns or trigger OS window churn.
pub fn sync_overlay_for_state(
    app: &AppHandle,
    platform: &dyn PlatformBackend,
    state: DictationState,
) {
    let should_show = state.shows_overlay();
    let was_visible = OVERLAY_VISIBLE.load(Ordering::Acquire);
    if should_show == was_visible {
        return;
    }

    let Some(win) = app.get_webview_window("overlay") else {
        return;
    };

    if should_show {
        OVERLAY_VISIBLE.store(true, Ordering::Release);
        OVERLAY_EXPANDED.store(false, Ordering::Release);
        OVERLAY_SEARCH_ACTIVE.store(false, Ordering::Release);
        place_overlay_window(&win, platform, f64::from(OVERLAY_HEIGHT));
        apply_platform_flags(&win, platform);
        let _ = win.show();
    } else {
        OVERLAY_VISIBLE.store(false, Ordering::Release);
        OVERLAY_EXPANDED.store(false, Ordering::Release);
        OVERLAY_SEARCH_ACTIVE.store(false, Ordering::Release);
        let _ = win.hide();
        let _ = win.set_size(Size::Logical(LogicalSize::new(
            f64::from(OVERLAY_WIDTH),
            f64::from(OVERLAY_HEIGHT),
        )));
    }
}

/// Expands or collapses the floating overlay upward while keeping the bottom 240x52 pill pinned cleanly.
pub fn set_overlay_expanded(
    app: &AppHandle,
    platform: &dyn PlatformBackend,
    expanded: bool,
    requested_height: f64,
) {
    let Some(win) = app.get_webview_window("overlay") else {
        return;
    };
    let target_h = if expanded {
        requested_height.clamp(f64::from(OVERLAY_HEIGHT), EXPANDED_MAX_HEIGHT)
    } else {
        f64::from(OVERLAY_HEIGHT)
    };
    OVERLAY_EXPANDED.store(expanded, Ordering::Release);
    if !expanded {
        OVERLAY_SEARCH_ACTIVE.store(false, Ordering::Release);
        apply_platform_flags(&win, platform);
    }
    place_overlay_window(&win, platform, target_h);
}

/// Allows keyboard input exclusively while the user interacts with the overlay's language search box,
/// then restores non-activating `WS_EX_NOACTIVATE` and hands focus back cleanly to the target window.
pub fn set_overlay_search_focus(
    app: &AppHandle,
    platform: &dyn PlatformBackend,
    target: Option<&ForegroundContext>,
    interactive: bool,
) {
    let Some(win) = app.get_webview_window("overlay") else {
        return;
    };
    let prev = OVERLAY_SEARCH_ACTIVE.swap(interactive, Ordering::AcqRel);
    #[cfg(target_os = "windows")]
    if let Ok(hwnd) = win.hwnd() {
        // SAFETY: `hwnd.0` is the live Win32 window handle owned by Tauri's `overlay` webview.
        unsafe {
            let _ = platform.set_overlay_focusable(hwnd.0 as isize, interactive);
        }
    }
    #[cfg(target_os = "macos")]
    if let Ok(ns_win) = win.ns_window() {
        // SAFETY: `ns_win` is the live AppKit NSWindow pointer owned by Tauri's `overlay` webview.
        unsafe {
            let _ = platform.set_overlay_focusable(ns_win as isize, interactive);
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let _ = (&win, platform);

    if interactive {
        let _ = win.set_focus();
    } else if prev && let Some(fg) = target {
        let _ = platform.focus_target_process(fg);
    }
}

fn place_overlay_window(win: &WebviewWindow, platform: &dyn PlatformBackend, height_logical: f64) {
    let _ = win.set_size(Size::Logical(LogicalSize::new(
        f64::from(OVERLAY_WIDTH),
        height_logical,
    )));
    let extra_logical = (height_logical - f64::from(OVERLAY_HEIGHT)).max(0.0);

    #[cfg(target_os = "windows")]
    {
        let scale = win.scale_factor().unwrap_or(1.0);
        let phys_w = (f64::from(OVERLAY_WIDTH) * scale).round() as i32;
        let phys_base_h = (f64::from(OVERLAY_HEIGHT) * scale).round() as i32;
        let phys_extra_h = (extra_logical * scale).round() as i32;
        let (x, base_y) = platform.default_overlay_position(phys_w, phys_base_h);
        let y = (base_y - phys_extra_h).max(8);
        let _ = win.set_position(Position::Physical(PhysicalPosition::new(x, y)));
    }
    #[cfg(not(target_os = "windows"))]
    {
        let (x, base_y) = platform.default_overlay_position(OVERLAY_WIDTH, OVERLAY_HEIGHT);
        let y = (f64::from(base_y) - extra_logical).round().max(8.0);
        let _ = win.set_position(Position::Logical(LogicalPosition::new(f64::from(x), y)));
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
