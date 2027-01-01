//! Global hotkey registration with Push-to-Talk, Toggle, conflict detection,
//! and active-only Cancel (`Escape`) binding so normal apps are never interfered with while idle.

use crate::state::AppState;
use std::str::FromStr;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tiny_voices_core::{ActivationMode, CoreError, Result};

/// Registers the primary dictation shortcut (`PushToTalk` or `Toggle` / `HandsFree`)
/// and reports OS registration failures cleanly (e.g. shortcut already owned by another app).
pub fn register_primary_shortcut(app: &AppHandle, shortcut_str: &str) -> Result<()> {
    let shortcut = Shortcut::from_str(shortcut_str.trim())
        .map_err(|e| CoreError::InvalidInput(format!("invalid shortcut '{shortcut_str}': {e}")))?;

    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    manager
        .on_shortcut(shortcut, |app_handle, _sc, event| {
            let app_clone = app_handle.clone();
            let key_state = event.state();
            // Dispatch asynchronously so low-level Windows hooks and macOS event taps never block.
            tauri::async_runtime::spawn(async move {
                let st = app_clone.state::<AppState>();
                let mode = st
                    .storage
                    .load_settings()
                    .map(|s| s.activation_mode)
                    .unwrap_or(ActivationMode::Toggle);

                match (mode, key_state) {
                    (ActivationMode::PushToTalk, ShortcutState::Pressed) => {
                        if !st.current_snapshot().state.is_active() {
                            let _ = st.start_dictation(&app_clone);
                        }
                    }
                    (ActivationMode::PushToTalk, ShortcutState::Released) => {
                        if st.current_snapshot().state.is_active() {
                            let _ = st.stop_and_finalize(&app_clone);
                        }
                    }
                    (_, ShortcutState::Pressed) => {
                        if st.current_snapshot().state.is_active() {
                            let _ = st.stop_and_finalize(&app_clone);
                        } else {
                            let _ = st.start_dictation(&app_clone);
                        }
                    }
                    _ => {}
                }
            });
        })
        .map_err(|e| {
            CoreError::InvalidInput(format!(
                "could not register global shortcut '{shortcut_str}' (may conflict with OS or another app): {e}"
            ))
        })?;

    Ok(())
}

/// Temporarily binds the cancel shortcut (e.g. `Escape`) ONLY while dictation is active.
pub fn bind_cancel_shortcut_active(app: &AppHandle, cancel_str: &str, enable: bool) {
    let Ok(shortcut) = Shortcut::from_str(cancel_str.trim()) else {
        return;
    };
    let manager = app.global_shortcut();
    if enable {
        let _ = manager.on_shortcut(shortcut, |app_handle, _sc, event| {
            if event.state() == ShortcutState::Pressed {
                let app_clone = app_handle.clone();
                tauri::async_runtime::spawn(async move {
                    let st = app_clone.state::<AppState>();
                    if st.current_snapshot().state.is_active() {
                        st.cancel_dictation(&app_clone);
                    }
                });
            }
        });
    } else {
        let _ = manager.unregister(shortcut);
    }
}
