//! Native OS integrations behind shared cross-platform abstractions.
//!
//! All `unsafe` Win32/COM and macOS AppKit/CoreGraphics/Accessibility calls live strictly
//! inside `platform::windows` and `platform::macos` behind documented safety invariants.

pub mod clipboard;

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub mod stub;
#[cfg(target_os = "windows")]
pub mod windows;

use tiny_voices_core::{ForegroundContext, PermissionStatus, Result};

/// Outcome of attempting to insert dictated text into the previously focused application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsertionOutcome {
    /// Text was typed directly into the target field via OS Unicode input events.
    InsertedViaKeystrokes,
    /// Text was inserted via clipboard paste (with optional clipboard restoration).
    InsertedViaClipboardPaste,
    /// Focus moved away from the original target app; text was preserved for manual copy.
    DivertedFocusChanged(String),
    /// Target field is protected/password/secure-input or elevated (UIPI); injection refused.
    BlockedProtectedOrElevated(String),
    /// OS Accessibility permission is missing (macOS).
    MissingAccessibilityPermission,
    /// Clipboard-only copy mode completed cleanly.
    CopiedOnly,
}

/// Shared trait implemented by Windows and macOS native integration backends.
pub trait PlatformBackend: Send + Sync {
    /// Queries microphone and accessibility permissions plus OS architecture metadata.
    fn permission_status(&self) -> PermissionStatus;

    /// Captures the currently focused foreground application and protected-field status.
    fn active_foreground(&self) -> Result<ForegroundContext>;

    /// Safely inserts `text` into the expected target application.
    /// Never bypasses UIPI, password/secure input fields, or presses Enter.
    fn insert_text(
        &self,
        text: &str,
        expected_target: Option<&ForegroundContext>,
        preserve_clipboard: bool,
        copy_only: bool,
    ) -> Result<InsertionOutcome>;

    /// Sends OS undo (`Ctrl+Z` / `Cmd+Z`) to reverse the most recent verified insertion.
    fn undo_last_insertion(&self) -> Result<()>;

    /// Applies non-activating, always-on-top, focus-safe window attributes to an overlay handle.
    ///
    /// # Safety
    /// Caller must pass a valid native window handle (`HWND` pointer on Windows, `NSWindow*` on macOS).
    unsafe fn configure_overlay_window(&self, raw_handle: isize) -> Result<()>;

    /// Temporarily permits or blocks keyboard focus on the overlay handle (e.g. while typing in its search box).
    ///
    /// # Safety
    /// Caller must pass a valid native window handle (`HWND` on Windows, `NSWindow*` on macOS).
    unsafe fn set_overlay_focusable(&self, raw_handle: isize, focusable: bool) -> Result<()>;

    /// Returns focus cleanly to the previously captured target window after temporary overlay interaction.
    fn focus_target_process(&self, target: &ForegroundContext) -> Result<()>;

    /// Computes `(x, y)` top-left logical coordinates placing the overlay centered near the bottom
    /// of the primary or cursor-active monitor work area without overlapping the taskbar/dock.
    fn default_overlay_position(&self, width: i32, height: i32) -> (i32, i32);
}

/// Returns the active native platform backend for the current OS.
#[must_use]
pub fn current_platform() -> Box<dyn PlatformBackend> {
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsPlatform)
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsPlatform)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Box::new(stub::StubPlatform)
    }
}
