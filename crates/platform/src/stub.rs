//! Fallback platform stub for non-Windows/non-macOS CI tooling environments.

use crate::clipboard::copy_text;
use crate::{InsertionOutcome, PlatformBackend};
use tiny_voices_core::{ForegroundContext, PermissionStatus, Result};

/// Fallback platform backend supporting clipboard operations when compiled off-target.
pub struct StubPlatform;

impl PlatformBackend for StubPlatform {
    fn permission_status(&self) -> PermissionStatus {
        PermissionStatus {
            microphone: "unknown".into(),
            accessibility: "not_required".into(),
            platform: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            os_version: "unsupported".into(),
        }
    }

    fn active_foreground(&self) -> Result<ForegroundContext> {
        Ok(ForegroundContext {
            app_identifier: String::new(),
            app_name: "Unknown".into(),
            window_title: String::new(),
            process_id: 0,
            is_elevated: false,
            is_protected_field: false,
        })
    }

    fn insert_text(
        &self,
        text: &str,
        _expected_target: Option<&ForegroundContext>,
        _preserve_clipboard: bool,
        _copy_only: bool,
    ) -> Result<InsertionOutcome> {
        copy_text(text)?;
        Ok(InsertionOutcome::CopiedOnly)
    }

    fn undo_last_insertion(&self) -> Result<()> {
        Ok(())
    }

    unsafe fn configure_overlay_window(&self, _raw_handle: isize) -> Result<()> {
        Ok(())
    }

    unsafe fn set_overlay_focusable(&self, _raw_handle: isize, _focusable: bool) -> Result<()> {
        Ok(())
    }

    fn focus_target_process(&self, _target: &ForegroundContext) -> Result<()> {
        Ok(())
    }

    fn default_overlay_position(&self, _width: i32, _height: i32) -> (i32, i32) {
        (400, 600)
    }
}
