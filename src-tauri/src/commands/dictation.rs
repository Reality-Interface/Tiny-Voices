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
pub fn stop_dictation(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DictationSnapshot, String> {
    state.stop_and_finalize(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn cancel_dictation(app: AppHandle, state: State<'_, AppState>) {
    state.cancel_dictation(&app);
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
