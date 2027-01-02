//! Language pack & helper model management IPC commands.

use crate::state::AppState;
use model_manager::{LanguagePackInfo, ModelStorageStats};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub async fn list_language_packs(
    state: State<'_, AppState>,
) -> Result<Vec<LanguagePackInfo>, String> {
    let mgr = Arc::clone(&state.model_manager);
    tauri::async_runtime::spawn_blocking(move || mgr.list_packs())
        .await
        .map_err(|e| format!("failed listing language packs: {e}"))
}

#[tauri::command]
pub fn refresh_model_catalog(state: State<'_, AppState>) -> Result<Vec<LanguagePackInfo>, String> {
    let settings = state.storage.load_settings().map_err(|e| e.to_string())?;
    let offline = settings.strict_offline_mode || settings.privacy_mode;
    state
        .model_manager
        .refresh_catalog(offline)
        .map_err(|e| e.to_string())?;
    Ok(state.model_manager.list_packs())
}

#[tauri::command]
pub async fn download_language_pack(
    app: AppHandle,
    state: State<'_, AppState>,
    pack_id: String,
) -> Result<LanguagePackInfo, String> {
    let settings = state.storage.load_settings().map_err(|e| e.to_string())?;
    let offline = settings.strict_offline_mode || settings.privacy_mode;
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = state.download_cancels.lock() {
        map.insert(pack_id.clone(), Arc::clone(&cancel));
    }

    let mgr = Arc::clone(&state.model_manager);
    let pid = pack_id.clone();
    let app_c = app.clone();

    let res = tauri::async_runtime::spawn_blocking(move || {
        mgr.install_pack(&pid, offline, cancel, |prog| {
            let _ = app_c.emit("tiny-voices://model-download-progress", &prog);
        })
    })
    .await
    .map_err(|e| format!("download worker failed: {e}"))?;

    if let Ok(mut map) = state.download_cancels.lock() {
        map.remove(&pack_id);
    }
    let pack = res.map_err(|e| e.to_string())?;
    register_installed_pack_favorites(&app, &state, &pack);
    Ok(pack)
}

#[tauri::command]
pub fn cancel_model_download(state: State<'_, AppState>, pack_id: String) {
    if let Ok(map) = state.download_cancels.lock()
        && let Some(flag) = map.get(&pack_id)
    {
        flag.store(true, Ordering::Release);
    }
}

#[tauri::command]
pub fn import_offline_model_pack(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<LanguagePackInfo, String> {
    let pack = state
        .model_manager
        .import_offline_pack(&PathBuf::from(path))
        .map_err(|e| e.to_string())?;
    register_installed_pack_favorites(&app, &state, &pack);
    Ok(pack)
}

fn register_installed_pack_favorites(
    app: &AppHandle,
    state: &State<'_, AppState>,
    pack: &LanguagePackInfo,
) {
    if pack.is_helper || pack.languages.is_empty() {
        return;
    }
    let Ok(mut settings) = state.storage.load_settings() else {
        return;
    };
    let mut changed = false;
    for code in &pack.languages {
        let fav = model_manager::primary_favorite_code(code);
        if !settings
            .favorite_languages
            .iter()
            .any(|f| f.eq_ignore_ascii_case(&fav))
        {
            settings.favorite_languages.push(fav);
            changed = true;
        }
    }
    if changed && state.storage.save_settings(&settings).is_ok() {
        let _ = app.emit("tiny-voices://settings-updated", &settings);
    }
}

#[tauri::command]
pub fn remove_language_pack(state: State<'_, AppState>, pack_id: String) -> Result<(), String> {
    state.runtime.unload_all();
    state
        .model_manager
        .remove_pack(&pack_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn verify_language_pack(state: State<'_, AppState>, pack_id: String) -> Result<bool, String> {
    state
        .model_manager
        .verify_pack_integrity(&pack_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_model_storage_stats(state: State<'_, AppState>) -> ModelStorageStats {
    state.model_manager.storage_stats()
}
