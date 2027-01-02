//! Tiny Voices Tauri v2 application entry setup.

pub mod commands;
pub mod local_api;
pub mod overlay;
pub mod shortcuts;
pub mod state;
pub mod tray;
pub mod worker;

use crate::overlay::init_overlay;
use crate::shortcuts::register_primary_shortcut;
use crate::state::AppState;
use crate::tray::{focus_main_window, init_tray};
use std::time::Duration;
use tauri::Manager;

/// Launches the Tiny Voices desktop application, single-instance guard, system tray,
/// global shortcuts, non-activating overlay, and typed IPC endpoints.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter("tiny_voices=info")
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if !argv.iter().any(|arg| arg == "--autostart") {
                focus_main_window(app);
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed resolving app data directory");
            let state = AppState::initialize(app_data_dir)
                .expect("failed initializing Tiny Voices backend");
            let settings = state.storage.load_settings().unwrap_or_default();
            let runtime = std::sync::Arc::clone(&state.runtime);
            let storage = std::sync::Arc::clone(&state.storage);
            let platform_ref = std::sync::Arc::clone(&state.platform);
            let model_manager = std::sync::Arc::clone(&state.model_manager);

            // Manage application state BEFORE creating any WebView window so early IPC calls
            // from frontend `onMount` can never race backend state initialization.
            app.manage(state);

            let launched_at_login = std::env::args().any(|arg| arg == "--autostart");
            let start_hidden = launched_at_login && settings.onboarding_completed;
            let window_configs = app.config().app.windows.clone();
            for win_cfg in &window_configs {
                let mut builder = tauri::WebviewWindowBuilder::from_config(app.handle(), win_cfg)?;
                if win_cfg.label == "main" && start_hidden {
                    builder = builder.visible(false);
                }
                builder.build()?;
            }

            init_overlay(app.handle(), platform_ref.as_ref());
            init_tray(app.handle())?;

            if let Err(err) = register_primary_shortcut(app.handle(), &settings.shortcut_dictate) {
                tracing::warn!("initial global shortcut conflict: {err}");
            }

            if settings.local_api_enabled {
                crate::local_api::sync_local_api_server(
                    app.handle(),
                    true,
                    settings.local_api_port,
                );
            }

            if settings.preload_models && !settings.low_memory_mode {
                let preload_lang = settings
                    .manual_language
                    .clone()
                    .or_else(|| settings.last_confident_language.clone())
                    .unwrap_or_else(|| "en".into());
                let preload_threads = speech_engine::ModelRuntime::resolve_threads(
                    settings.cpu_threads,
                    settings.battery_saver_mode,
                );
                let use_tinypar = settings.use_tinypar;
                let preload_rt = std::sync::Arc::clone(&runtime);
                std::thread::Builder::new()
                    .name("tv-model-preload".into())
                    .spawn(move || {
                        if let Err(err) = preload_rt.load_for_language(
                            &model_manager,
                            &preload_lang,
                            preload_threads,
                            use_tinypar,
                        ) {
                            tracing::warn!("background model preload skipped: {err}");
                        }
                    })
                    .ok();
            }

            // Lightweight idle memory watchdog: releases ~120 MiB ASR model when inactive beyond configured threshold.
            std::thread::Builder::new()
                .name("tv-idle-unload".into())
                .spawn(move || {
                    loop {
                        std::thread::sleep(Duration::from_secs(30));
                        if !runtime.is_asr_loaded() {
                            continue;
                        }
                        if let Ok(s) = storage.load_settings()
                            && !s.preload_models
                            && s.idle_unload_seconds > 0
                            && runtime.idle_seconds() >= s.idle_unload_seconds as u64
                        {
                            runtime.unload_all();
                        }
                    }
                })
                .ok();

            Ok(())
        })
        .on_window_event(|window, event| {
            // Keep tray utility alive when closing the main window if user expects background shortcut operation.
            if window.label() == "main"
                && let tauri::WindowEvent::CloseRequested { api, .. } = event
            {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::dictation::get_dictation_snapshot,
            commands::dictation::start_dictation,
            commands::dictation::stop_dictation,
            commands::dictation::cancel_dictation,
            commands::dictation::confirm_review_insert,
            commands::dictation::copy_last_transcript,
            commands::dictation::switch_live_language,
            commands::dictation::dismiss_dictation_overlay,
            commands::dictation::set_overlay_expanded,
            commands::dictation::set_overlay_search_focus,
            commands::dictation::undo_last_dictation,
            commands::models::list_language_packs,
            commands::models::refresh_model_catalog,
            commands::models::download_language_pack,
            commands::models::cancel_model_download,
            commands::models::import_offline_model_pack,
            commands::models::remove_language_pack,
            commands::models::verify_language_pack,
            commands::models::get_model_storage_stats,
            commands::library::list_dictionary,
            commands::library::upsert_dictionary_entry,
            commands::library::delete_dictionary_entry,
            commands::library::export_dictionary,
            commands::library::import_dictionary,
            commands::library::list_snippets,
            commands::library::upsert_snippet,
            commands::library::delete_snippet,
            commands::library::list_profiles,
            commands::library::upsert_profile,
            commands::library::delete_profile,
            commands::library::list_history,
            commands::library::update_history_text,
            commands::library::delete_history_item,
            commands::files::transcribe_audio_file,
            commands::files::cancel_file_transcription,
            commands::files::export_transcript_format,
            commands::files::save_exported_transcript,
            commands::system::get_settings,
            commands::system::update_settings,
            commands::system::rotate_local_api_token,
            commands::system::list_microphones,
            commands::system::get_permission_status,
            commands::system::get_foreground_app,
            commands::system::get_engine_status,
            commands::system::get_privacy_storage_info,
            commands::system::delete_all_user_data,
            commands::system::run_diagnostic_benchmark,
            commands::system::open_verified_link,
        ])
        .run(tauri::generate_context!())
        .expect("error running Tiny Voices");
}
