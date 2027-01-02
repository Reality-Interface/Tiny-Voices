//! Dictation lifecycle IPC commands.

use crate::state::AppState;
use tauri::{AppHandle, State};
use tiny_voices_core::DictationSnapshot;

#[tauri::command]
pub fn get_dictation_snapshot(state: State<'_, AppState>) -> DictationSnapshot {
    state.current_snapshot()
}

#[tauri::command]
pub fn start_dictation(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DictationSnapshot, String> {
    state.start_dictation(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop_dictation(app: AppHandle) -> Result<DictationSnapshot, String> {
    let app_c = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager;
        app_c
            .state::<AppState>()
            .stop_and_finalize(&app_c)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("stop worker failed: {e}"))?
}

#[tauri::command]
pub fn cancel_dictation(app: AppHandle, state: State<'_, AppState>) {
    state.cancel_dictation(&app);
}

#[tauri::command]
pub fn set_overlay_expanded(
    app: AppHandle,
    state: State<'_, AppState>,
    expanded: bool,
    height: Option<f64>,
) {
    crate::overlay::set_overlay_expanded(
        &app,
        state.platform.as_ref(),
        expanded,
        height.unwrap_or(236.0),
    );
}

#[tauri::command]
pub fn set_overlay_search_focus(app: AppHandle, state: State<'_, AppState>, interactive: bool) {
    let target = state.last_target();
    crate::overlay::set_overlay_search_focus(
        &app,
        state.platform.as_ref(),
        target.as_ref(),
        interactive,
    );
}

#[tauri::command]
pub fn confirm_review_insert(
    app: AppHandle,
    state: State<'_, AppState>,
    text_override: Option<String>,
) -> Result<(), String> {
    state
        .confirm_review_insert(&app, text_override)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn copy_last_transcript(state: State<'_, AppState>) -> Result<(), String> {
    state.copy_last_transcript().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn switch_live_language(
    app: AppHandle,
    state: State<'_, AppState>,
    language: String,
) -> Result<(), String> {
    state
        .switch_live_language(&app, &language)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn dismiss_dictation_overlay(app: AppHandle, state: State<'_, AppState>) {
    state.reset_to_idle(&app);
}

#[tauri::command]
pub fn undo_last_dictation(state: State<'_, AppState>) -> Result<(), String> {
    state
        .platform
        .undo_last_insertion()
        .map_err(|e| e.to_string())
}
