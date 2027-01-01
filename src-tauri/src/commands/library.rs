//! Dictionary, voice snippets, application profiles, and opt-in transcript history IPC commands.

use crate::state::AppState;
use tauri::State;
use tiny_voices_core::{AppProfile, DictionaryEntry, TranscriptRecord, VoiceSnippet};

#[tauri::command]
pub fn list_dictionary(state: State<'_, AppState>) -> Result<Vec<DictionaryEntry>, String> {
    state.storage.list_dictionary().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_dictionary_entry(
    state: State<'_, AppState>,
    entry: DictionaryEntry,
) -> Result<DictionaryEntry, String> {
    state
        .storage
        .upsert_dictionary_entry(&entry)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_dictionary_entry(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state
        .storage
        .delete_dictionary_entry(id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_dictionary(state: State<'_, AppState>, format: String) -> Result<String, String> {
    if format.eq_ignore_ascii_case("csv") {
        state
            .storage
            .export_dictionary_csv()
            .map_err(|e| e.to_string())
    } else {
        state
            .storage
            .export_dictionary_json()
            .map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn import_dictionary(
    state: State<'_, AppState>,
    content: String,
    format: String,
) -> Result<usize, String> {
    state
        .storage
        .import_dictionary(&content, format.eq_ignore_ascii_case("csv"))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_snippets(state: State<'_, AppState>) -> Result<Vec<VoiceSnippet>, String> {
    state.storage.list_snippets().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_snippet(
    state: State<'_, AppState>,
    snippet: VoiceSnippet,
) -> Result<VoiceSnippet, String> {
    state
        .storage
        .upsert_snippet(&snippet)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_snippet(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.storage.delete_snippet(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Result<Vec<AppProfile>, String> {
    state.storage.list_profiles().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_profile(
    state: State<'_, AppState>,
    profile: AppProfile,
) -> Result<AppProfile, String> {
    state
        .storage
        .upsert_profile(&profile)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.storage.delete_profile(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_history(
    state: State<'_, AppState>,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<TranscriptRecord>, String> {
    state
        .storage
        .list_history(query.as_deref(), limit.unwrap_or(100))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_history_text(
    state: State<'_, AppState>,
    id: String,
    processed_text: String,
) -> Result<(), String> {
    state
        .storage
        .update_history_text(&id, &processed_text)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_history_item(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state
        .storage
        .delete_history_item(&id)
        .map_err(|e| e.to_string())
}
