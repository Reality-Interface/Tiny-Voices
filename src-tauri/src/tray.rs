//! Native Windows system tray and macOS menu-bar controls.

use crate::state::AppState;
use std::sync::atomic::{AtomicU8, Ordering};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tiny_voices_core::DictationState;

const TRAY_ID: &str = "tiny-voices-tray";
static LAST_TRAY_STATE: AtomicU8 = AtomicU8::new(u8::MAX);

/// Builds the tray/menu-bar icon and action menu for controlling dictation without opening the main window.
pub fn init_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_i = MenuItem::with_id(app, "show", "Open Tiny Voices", true, None::<&str>)?;
    let toggle_i = MenuItem::with_id(app, "toggle", "Start / Stop Dictation", true, None::<&str>)?;
    let copy_i = MenuItem::with_id(app, "copy_last", "Copy Last Transcript", true, None::<&str>)?;
    let privacy_i = MenuItem::with_id(
        app,
        "toggle_privacy",
        "Toggle Privacy Mode",
        true,
        None::<&str>,
    )?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit Tiny Voices", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_i, &toggle_i, &copy_i, &privacy_i, &quit_i])?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("Tiny Voices v0.1.0 — Idle (Offline)")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let state = app.state::<AppState>();
            match event.id().as_ref() {
                "show" => focus_main_window(app),
                "toggle" => {
                    let app_clone = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let st = app_clone.state::<AppState>();
                        let cur = st.current_snapshot().state;
                        if cur.is_active() {
                            let _ = st.stop_and_finalize(&app_clone);
                        } else {
                            let _ = st.start_dictation(&app_clone);
                        }
                    });
                }
                "copy_last" => {
                    let _ = state.copy_last_transcript();
                }
                "toggle_privacy" => {
                    if let Ok(mut settings) = state.storage.load_settings() {
                        settings.privacy_mode = !settings.privacy_mode;
                        let _ = state.storage.save_settings(&settings);
                        let _ = app.emit("tiny-voices://settings-updated", &settings);
                    }
                }
                "quit" => {
                    state.cancel_dictation(app);
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                focus_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Updates the tray tooltip cleanly only when dictation state transitions (avoids 25 Hz OS churn).
pub fn update_tray_tooltip(app: &AppHandle, state: DictationState) {
    let code = match state {
        DictationState::Idle => 0,
        DictationState::LoadingModel => 1,
        DictationState::Listening => 2,
        DictationState::SpeechDetected => 3,
        DictationState::Processing => 4,
        DictationState::ReadyToInsert => 5,
        DictationState::Completed => 6,
        DictationState::Error => 7,
    };
    if LAST_TRAY_STATE.swap(code, Ordering::AcqRel) == code {
        return;
    }
    let label = match state {
        DictationState::Idle => "Tiny Voices v0.1.0 — Idle (Offline)",
        DictationState::LoadingModel => "Tiny Voices v0.1.0 — Loading Speech Model…",
        DictationState::Listening => "Tiny Voices v0.1.0 — Listening…",
        DictationState::SpeechDetected => "Tiny Voices v0.1.0 — Transcribing Speech…",
        DictationState::Processing => "Tiny Voices v0.1.0 — Finalizing…",
        DictationState::ReadyToInsert => "Tiny Voices v0.1.0 — Ready for Review",
        DictationState::Completed => "Tiny Voices v0.1.0 — Inserted",
        DictationState::Error => "Tiny Voices v0.1.0 — Attention Required",
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(label));
    }
}

pub fn focus_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}
