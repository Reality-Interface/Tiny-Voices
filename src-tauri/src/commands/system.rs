//! Settings, audio devices, OS permissions, diagnostics, benchmarks, and privacy commands.

use crate::shortcuts::register_primary_shortcut;
use crate::state::AppState;
use audio_engine::list_input_devices;
use benchmark::{BenchmarkReport, benchmark_diagnostic_load};
use serde::{Deserialize, Serialize};
use speech_engine::ModelRuntime;
use storage::PrivacyStorageInfo;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_autostart::ManagerExt;
use tiny_voices_core::{AppSettings, AudioDeviceInfo, ForegroundContext, PermissionStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub tinyasr_version: u32,
    pub model_loaded: bool,
    pub has_vad: bool,
    pub has_lid: bool,
    pub has_para: bool,
    pub installed_packs: usize,
    pub recommended_threads: usize,
}

#[tauri::command]
pub fn get_settings(app: AppHandle, state: State<'_, AppState>) -> Result<AppSettings, String> {
    let mut settings = state.storage.load_settings().map_err(|e| e.to_string())?;
    if let Ok(os_enabled) = app.autolaunch().is_enabled()
        && os_enabled != settings.start_at_login
    {
        settings.start_at_login = os_enabled;
        let _ = state.storage.save_settings(&settings);
    }
    Ok(settings)
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev = state.storage.load_settings().map_err(|e| e.to_string())?;
    if prev.shortcut_dictate != settings.shortcut_dictate
        && let Err(err) = register_primary_shortcut(&app, &settings.shortcut_dictate)
    {
        // Re-restore previous shortcut if the new shortcut conflicts.
        let _ = register_primary_shortcut(&app, &prev.shortcut_dictate);
        return Err(err.to_string());
    }

    if prev.start_at_login != settings.start_at_login {
        let manager = app.autolaunch();
        let res = if settings.start_at_login {
            manager.enable()
        } else {
            manager.disable()
        };
        if let Err(err) = res {
            return Err(format!("could not update OS start-at-login setting: {err}"));
        }
    }

    if settings.local_api_enabled && settings.local_api_token.trim().is_empty() {
        settings.local_api_token = crate::local_api::generate_api_token();
    }

    state.runtime.set_low_memory(settings.low_memory_mode);
    state
        .storage
        .save_settings(&settings)
        .map_err(|e| e.to_string())?;

    if prev.local_api_enabled != settings.local_api_enabled
        || prev.local_api_port != settings.local_api_port
    {
        crate::local_api::sync_local_api_server(
            &app,
            settings.local_api_enabled,
            settings.local_api_port,
        );
    }

    let _ = app.emit("tiny-voices://settings-updated", &settings);
    Ok(settings)
}

#[tauri::command]
pub fn rotate_local_api_token(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    let mut settings = state.storage.load_settings().map_err(|e| e.to_string())?;
    settings.local_api_token = crate::local_api::generate_api_token();
    state
        .storage
        .save_settings(&settings)
        .map_err(|e| e.to_string())?;
    let _ = app.emit("tiny-voices://settings-updated", &settings);
    Ok(settings)
}

#[tauri::command]
pub async fn list_microphones() -> Result<Vec<AudioDeviceInfo>, String> {
    let devices = tauri::async_runtime::spawn_blocking(list_input_devices)
        .await
        .map_err(|e| format!("microphone enumeration worker failed: {e}"))?
        .map_err(|e| {
            tracing::warn!("list_microphones failed: {e}");
            e.to_string()
        })?;
    tracing::info!(
        "list_microphones enumerated {} input device(s)",
        devices.len()
    );
    Ok(devices)
}

#[tauri::command]
pub async fn get_permission_status(state: State<'_, AppState>) -> Result<PermissionStatus, String> {
    let platform = std::sync::Arc::clone(&state.platform);
    let status = tauri::async_runtime::spawn_blocking(move || platform.permission_status())
        .await
        .map_err(|e| format!("permission status check failed: {e}"))?;
    tracing::info!(
        "get_permission_status -> mic={} ax={} platform={} arch={}",
        status.microphone,
        status.accessibility,
        status.platform,
        status.arch
    );
    Ok(status)
}

#[tauri::command]
pub async fn get_foreground_app(state: State<'_, AppState>) -> Result<ForegroundContext, String> {
    let platform = std::sync::Arc::clone(&state.platform);
    tauri::async_runtime::spawn_blocking(move || platform.active_foreground())
        .await
        .map_err(|e| format!("foreground window check failed: {e}"))?
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_engine_status(state: State<'_, AppState>) -> Result<EngineStatus, String> {
    let mgr = std::sync::Arc::clone(&state.model_manager);
    let runtime = std::sync::Arc::clone(&state.runtime);
    tauri::async_runtime::spawn_blocking(move || {
        let stats = mgr.storage_stats();
        EngineStatus {
            tinyasr_version: stats.tinyasr_version,
            model_loaded: runtime.is_asr_loaded(),
            has_vad: stats.has_vad,
            has_lid: stats.has_lid,
            has_para: stats.has_para,
            installed_packs: stats.installed_packs,
            recommended_threads: speech_engine::recommended_threads(),
        }
    })
    .await
    .map_err(|e| format!("engine status check failed: {e}"))
}

#[tauri::command]
pub fn get_privacy_storage_info(state: State<'_, AppState>) -> Result<PrivacyStorageInfo, String> {
    let model_bytes = state.model_manager.storage_stats().total_bytes;
    state
        .storage
        .privacy_info(model_bytes)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_all_user_data(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    state
        .storage
        .delete_all_user_data()
        .map_err(|e| e.to_string())?;
    let fresh = AppSettings::default();
    state
        .storage
        .save_settings(&fresh)
        .map_err(|e| e.to_string())?;
    crate::local_api::sync_local_api_server(&app, false, fresh.local_api_port);
    let _ = app.emit("tiny-voices://settings-updated", &fresh);
    Ok(fresh)
}

#[tauri::command]
pub async fn run_diagnostic_benchmark(
    state: State<'_, AppState>,
    language: Option<String>,
) -> Result<BenchmarkReport, String> {
    let settings = state.storage.load_settings().map_err(|e| e.to_string())?;
    let lang = language
        .or(settings.manual_language)
        .or(settings.last_confident_language)
        .unwrap_or_else(|| "en".into());
    let threads = ModelRuntime::resolve_threads(settings.cpu_threads, settings.battery_saver_mode);
    let mgr = std::sync::Arc::clone(&state.model_manager);
    let runtime = std::sync::Arc::clone(&state.runtime);

    tauri::async_runtime::spawn_blocking(move || {
        benchmark_diagnostic_load(&mgr, &runtime, &lang, threads).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("benchmark worker error: {e}"))?
}

/// Opens one of a fixed set of curated project URLs in the user's default browser without shell expansion.
#[tauri::command]
pub fn open_verified_link(link_id: String) -> Result<(), String> {
    let url = match link_id.as_str() {
        "website" => "https://www.gowthamsridhar.com/",
        "repository" => "https://github.com/Reality-Interface/Tiny-Voices",
        "sponsor" => "https://github.com/sponsors/Reality-Interface",
        _ => return Err("unknown verified external link".into()),
    };

    #[cfg(target_os = "windows")]
    let res = std::process::Command::new("explorer.exe").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let res = std::process::Command::new("/usr/bin/open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let res = std::process::Command::new("xdg-open").arg(url).spawn();

    res.map(|_| ())
        .map_err(|e| format!("failed launching browser for verified link: {e}"))
}
