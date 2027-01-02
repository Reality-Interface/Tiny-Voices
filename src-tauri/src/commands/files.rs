//! Offline audio file batch transcription and TXT/SRT/VTT/JSON export commands.

use crate::state::AppState;
use audio_engine::decode_audio_file;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use speech_engine::batch::{BatchProgress, export_srt, export_vtt};
use speech_engine::{ModelRuntime, transcribe_pcm_file};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, State};
use text_processor::{ProcessorConfig, TextProcessor};
use tiny_voices_core::{RecognitionMode, TranscriptRecord, TranscriptWord};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileTranscriptionOutput {
    pub record: TranscriptRecord,
    pub txt: String,
    pub srt: String,
    pub vtt: String,
    pub json: String,
}

#[tauri::command]
pub async fn transcribe_audio_file(
    app: AppHandle,
    state: State<'_, AppState>,
    job_id: String,
    file_path: String,
    language_override: Option<String>,
) -> Result<FileTranscriptionOutput, String> {
    let settings = state.storage.load_settings().map_err(|e| e.to_string())?;
    let dict = state.storage.list_dictionary().unwrap_or_default();
    let snippets = state.storage.list_snippets().unwrap_or_default();

    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = state.file_cancels.lock() {
        map.insert(job_id.clone(), Arc::clone(&cancel));
    }

    let mgr = Arc::clone(&state.model_manager);
    let runtime = Arc::clone(&state.runtime);
    let storage = Arc::clone(&state.storage);
    let jid = job_id.clone();
    let app_c = app.clone();

    let res =
        tauri::async_runtime::spawn_blocking(move || -> Result<FileTranscriptionOutput, String> {
            let path = PathBuf::from(&file_path);
            let decoded = decode_audio_file(&path).map_err(|e| e.to_string())?;
            let threads =
                ModelRuntime::resolve_threads(settings.cpu_threads, settings.battery_saver_mode);
            let mode = if settings.battery_saver_mode {
                RecognitionMode::Fast
            } else {
                settings.recognition_mode
            };
            let bias: Vec<String> = if settings.privacy_mode {
                Vec::new()
            } else {
                dict.iter()
                    .filter(|e| e.enable_context_biasing && !e.phrase.trim().is_empty())
                    .map(|e| e.phrase.trim().to_string())
                    .collect()
            };

            let batch = transcribe_pcm_file(
                &runtime,
                &mgr,
                &decoded.samples_16khz,
                language_override.as_deref(),
                &settings.favorite_languages,
                mode,
                threads,
                settings.use_tinypar,
                &bias,
                cancel,
                |progress, words_so_far| {
                    let _ = app_c.emit(
                        "tiny-voices://file-progress",
                        &BatchProgress {
                            file_id: jid.clone(),
                            progress,
                            words_so_far,
                        },
                    );
                },
            )
            .map_err(|e| e.to_string())?;

            let proc_cfg = ProcessorConfig {
                mode: settings.processing_mode,
                language: batch.language.clone(),
                remove_fillers: settings.remove_fillers,
                auto_capitalize: settings.auto_capitalize,
                developer_mode: settings.developer_mode,
                command_prefix: settings.command_prefix.clone(),
                dictionary: dict,
                snippets,
                template_vars: HashMap::new(),
            };
            let processed = TextProcessor::process(&batch.raw_text, &proc_cfg);

            let record = TranscriptRecord {
                id: jid.clone(),
                created_at: Timestamp::now().to_string(),
                source: "file".into(),
                language: batch.language,
                raw_text: processed.raw_text.clone(),
                processed_text: processed.processed_text.clone(),
                words: batch.words.clone(),
                duration_ms: batch.audio_duration_ms,
                latency_ms: batch.inference_ms,
                real_time_factor: batch.real_time_factor,
                target_app: path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(str::to_string),
                audio_path: Some(file_path),
            };

            if settings.history_enabled && !settings.privacy_mode {
                let _ = storage.insert_history(&record);
            }

            let srt = export_srt(&batch.words);
            let vtt = export_vtt(&batch.words);
            let json = serde_json::to_string_pretty(&record).unwrap_or_default();
            Ok(FileTranscriptionOutput {
                txt: record.processed_text.clone(),
                record,
                srt,
                vtt,
                json,
            })
        })
        .await
        .map_err(|e| format!("transcription worker failed: {e}"))?;

    if let Ok(mut map) = state.file_cancels.lock() {
        map.remove(&job_id);
    }
    res
}

#[tauri::command]
pub fn cancel_file_transcription(state: State<'_, AppState>, job_id: String) {
    if let Ok(map) = state.file_cancels.lock()
        && let Some(flag) = map.get(&job_id)
    {
        flag.store(true, Ordering::Release);
    }
}

#[tauri::command]
pub fn export_transcript_format(
    processed_text: String,
    words: Vec<TranscriptWord>,
    format: String,
) -> String {
    match format.to_lowercase().as_str() {
        "srt" => export_srt(&words),
        "vtt" => export_vtt(&words),
        "json" => serde_json::to_string_pretty(&serde_json::json!({
            "text": processed_text,
            "words": words,
        }))
        .unwrap_or_default(),
        _ => processed_text,
    }
}

#[tauri::command]
pub async fn save_exported_transcript(
    app: AppHandle,
    default_name: String,
    extension: String,
    content: String,
) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;

    let ext = extension
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "txt" | "srt" | "vtt" | "json") {
        return Err("unsupported export format".into());
    }

    let safe_name = PathBuf::from(&default_name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("transcript")
        .to_string();

    let picked = app
        .dialog()
        .file()
        .set_file_name(format!("{safe_name}.{ext}"))
        .add_filter(ext.to_uppercase(), &[ext.as_str()])
        .blocking_save_file();

    let Some(file_path) = picked else {
        return Ok(false);
    };
    let path = file_path
        .into_path()
        .map_err(|e| format!("invalid export path: {e}"))?;
    std::fs::write(&path, content).map_err(|e| format!("failed saving export file: {e}"))?;
    Ok(true)
}
