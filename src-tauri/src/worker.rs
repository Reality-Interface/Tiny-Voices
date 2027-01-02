//! Dedicated background worker driving live CPAL capture, TinyASR streaming,
//! deterministic text processing, and focus-safe OS insertion.

use crate::shortcuts::bind_cancel_shortcut_active;
use crate::state::{DictationInner, emit_snapshot, schedule_idle_reset};
use audio_engine::{CaptureSession, CueKind, play_cue_async};
use jiff::Timestamp;
use model_manager::ModelManager;
use platform::{InsertionOutcome, PlatformBackend};
use speech_engine::{LanguageDetector, LiveDictationSession, ModelRuntime};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use storage::Storage;
use tauri::AppHandle;
use text_processor::{ProcessorConfig, TextProcessor, VoiceAction};
use tiny_voices_core::{
    ActivationMode, AppProfile, AppSettings, DictationSnapshot, DictationState, ForegroundContext,
    InsertionBehavior, RecognitionMode, TranscriptRecord,
};
use uuid::Uuid;

pub(crate) struct WorkerCtx {
    pub app: AppHandle,
    pub storage: Arc<Storage>,
    pub model_manager: Arc<ModelManager>,
    pub runtime: Arc<ModelRuntime>,
    pub platform: Arc<dyn PlatformBackend>,
    pub dictation: Arc<Mutex<DictationInner>>,
    pub settings: AppSettings,
    pub profile: Option<AppProfile>,
    pub foreground: Option<ForegroundContext>,
    pub stop_flag: Arc<AtomicBool>,
    pub cancel_flag: Arc<AtomicBool>,
    pub force_language: Arc<Mutex<Option<String>>>,
}

/// Runs live dictation until stopped or cancelled, cleaning up mic hardware and audio buffers on exit.
pub(crate) fn run_dictation_worker(ctx: WorkerCtx) {
    let settings = &ctx.settings;
    let threads = ModelRuntime::resolve_threads(settings.cpu_threads, settings.battery_saver_mode);
    let rec_mode = if settings.battery_saver_mode {
        RecognitionMode::Fast
    } else {
        settings.recognition_mode
    };
    let proc_mode = ctx
        .profile
        .as_ref()
        .and_then(|p| p.processing_mode)
        .unwrap_or(settings.processing_mode);
    let insert_mode = ctx
        .profile
        .as_ref()
        .and_then(|p| p.insertion_behavior)
        .unwrap_or(settings.insertion_behavior);
    let dev_mode = ctx
        .profile
        .as_ref()
        .and_then(|p| p.developer_mode)
        .unwrap_or(settings.developer_mode);

    let manual_lang = ctx
        .profile
        .as_ref()
        .and_then(|p| p.language_override.clone())
        .or_else(|| settings.manual_language.clone());

    let installed = ctx.model_manager.installed_language_codes();
    let detector = LanguageDetector::new(
        manual_lang.as_deref(),
        &settings.favorite_languages,
        &installed,
        settings.last_confident_language.as_deref(),
    );

    let dict_entries = ctx.storage.list_dictionary().unwrap_or_default();
    let snippets = ctx.storage.list_snippets().unwrap_or_default();
    let bias_phrases: Vec<String> = if settings.privacy_mode {
        Vec::new()
    } else {
        dict_entries
            .iter()
            .filter(|e| e.enable_context_biasing && !e.phrase.trim().is_empty())
            .map(|e| e.phrase.trim().to_string())
            .collect()
    };

    let lid_opt = if manual_lang.is_none() && installed.len() > 1 {
        ctx.runtime
            .load_lid(&ctx.model_manager, threads)
            .ok()
            .flatten()
    } else {
        None
    };

    let mut live = match LiveDictationSession::start(
        &ctx.runtime,
        &ctx.model_manager,
        detector,
        rec_mode,
        threads,
        settings.use_tinypar,
        bias_phrases,
    ) {
        Ok(s) => s,
        Err(err) => {
            fail_worker(&ctx, err.to_string());
            return;
        }
    };

    let mut capture = match CaptureSession::start(settings.selected_mic_id.as_deref()) {
        Ok(c) => c,
        Err(err) => {
            fail_worker(&ctx, err.to_string());
            return;
        }
    };

    if settings.audio_cues_enabled {
        play_cue_async(CueKind::Start);
    }

    update_snapshot(&ctx, |snap| {
        snap.state = DictationState::Listening;
        snap.detected_language = Some(live.language().to_string());
    });

    let start_instant = Instant::now();
    let mut live_inserted_len = 0usize;
    let mut last_speech_at = Instant::now();

    while !ctx.stop_flag.load(Ordering::Acquire) {
        if capture.is_disconnected() {
            fail_worker(&ctx, "Microphone disconnected during dictation".into());
            return;
        }

        if let Ok(mut fl) = ctx.force_language.lock()
            && let Some(new_lang) = fl.take()
        {
            if let Err(err) = live.switch_manual_language(
                &new_lang,
                &ctx.runtime,
                &ctx.model_manager,
                threads,
                settings.use_tinypar,
            ) {
                fail_worker(&ctx, err.to_string());
                return;
            }
            update_snapshot(&ctx, |snap| {
                snap.detected_language = Some(new_lang);
                snap.language_confidence = Some(1.0);
            });
        }

        let (pcm_16k, stats) = match capture.drain_16khz() {
            Ok(v) => v,
            Err(err) => {
                fail_worker(&ctx, err.to_string());
                return;
            }
        };

        if !pcm_16k.is_empty() {
            match live.push_audio(
                &pcm_16k,
                &ctx.runtime,
                &ctx.model_manager,
                lid_opt.as_deref(),
                threads,
                settings.use_tinypar,
            ) {
                Ok(step) => {
                    if step.speech_detected || stats.rms > 0.02 {
                        last_speech_at = Instant::now();
                    }
                    let proc_cfg = ProcessorConfig {
                        mode: proc_mode,
                        language: step.language.clone(),
                        remove_fillers: settings.remove_fillers,
                        auto_capitalize: settings.auto_capitalize,
                        developer_mode: dev_mode,
                        command_prefix: settings.command_prefix.clone(),
                        dictionary: dict_entries.clone(),
                        snippets: snippets.clone(),
                        template_vars: HashMap::new(),
                    };

                    if insert_mode == InsertionBehavior::LiveInsert
                        && !step.newly_committed_text.is_empty()
                    {
                        let chunk = TextProcessor::process(&step.newly_committed_text, &proc_cfg);
                        if !chunk.processed_text.is_empty() {
                            let to_type = if live_inserted_len > 0 {
                                format!(" {}", chunk.processed_text)
                            } else {
                                chunk.processed_text.clone()
                            };
                            let _ = ctx.platform.insert_text(
                                &to_type,
                                ctx.foreground.as_ref(),
                                settings.preserve_clipboard,
                                false,
                            );
                            live_inserted_len += to_type.len();
                        }
                    }

                    let preview_processed = if step.all_committed_text.is_empty() {
                        String::new()
                    } else {
                        TextProcessor::process(&step.all_committed_text, &proc_cfg).processed_text
                    };

                    update_snapshot(&ctx, |snap| {
                        snap.state = if step.speech_detected || stats.rms > 0.02 {
                            DictationState::SpeechDetected
                        } else {
                            DictationState::Listening
                        };
                        snap.rms_level = stats.rms;
                        snap.duration_ms = start_instant.elapsed().as_millis() as u64;
                        snap.detected_language = Some(step.language);
                        if step.language_confidence.is_some() {
                            snap.language_confidence = step.language_confidence;
                        }
                        snap.committed_text = step.all_committed_text;
                        snap.partial_text = step.partial_text;
                        snap.processed_text = preview_processed;
                    });
                }
                Err(err) => {
                    fail_worker(&ctx, err.to_string());
                    return;
                }
            }
        } else {
            update_snapshot(&ctx, |snap| {
                snap.duration_ms = start_instant.elapsed().as_millis() as u64;
            });
        }

        if settings.activation_mode == ActivationMode::HandsFree
            && last_speech_at.elapsed().as_millis() as u64
                > (settings.vad_silence_timeout_ms.max(1200) as u64 * 2)
            && !ctx.dictation.lock().is_ok_and(|g| {
                g.snapshot.committed_text.is_empty() && g.snapshot.partial_text.is_empty()
            })
        {
            ctx.stop_flag.store(true, Ordering::Release);
        }

        thread::sleep(Duration::from_millis(40));
    }

    if ctx.cancel_flag.load(Ordering::Acquire) {
        drop(capture);
        drop(live);
        if settings.audio_cues_enabled {
            play_cue_async(CueKind::Stop);
        }
        return;
    }

    update_snapshot(&ctx, |snap| {
        snap.state = DictationState::Processing;
        snap.rms_level = 0.0;
    });

    let tail = capture.finish_16khz().unwrap_or_default();
    drop(capture);

    if settings.audio_cues_enabled {
        play_cue_async(CueKind::Stop);
    }

    let finalize_t0 = Instant::now();
    if !tail.is_empty() {
        let _ = live.push_audio(
            &tail,
            &ctx.runtime,
            &ctx.model_manager,
            lid_opt.as_deref(),
            threads,
            settings.use_tinypar,
        );
    }
    let audio_dur_ms = live.duration_ms().max(1);

    let (final_step, remember_lang) = match live.finish(
        &ctx.runtime,
        &ctx.model_manager,
        lid_opt.as_deref(),
        threads,
        settings.use_tinypar,
        settings.second_pass_on_stop,
    ) {
        Ok(res) => res,
        Err(err) => {
            fail_worker(&ctx, err.to_string());
            return;
        }
    };

    if settings.low_memory_mode {
        ctx.runtime.unload_lid();
    }

    if remember_lang && let Ok(mut s) = ctx.storage.load_settings() {
        s.last_confident_language = Some(final_step.language.clone());
        let _ = ctx.storage.save_settings(&s);
    }

    let latency_ms = finalize_t0.elapsed().as_millis() as u64;
    let rtf = latency_ms as f32 / audio_dur_ms as f32;

    let proc_cfg = ProcessorConfig {
        mode: proc_mode,
        language: final_step.language.clone(),
        remove_fillers: settings.remove_fillers,
        auto_capitalize: settings.auto_capitalize,
        developer_mode: dev_mode,
        command_prefix: settings.command_prefix.clone(),
        dictionary: dict_entries,
        snippets,
        template_vars: HashMap::new(),
    };
    let processed = TextProcessor::process(&final_step.all_committed_text, &proc_cfg);

    if processed.action == VoiceAction::UndoLastInsertion {
        let _ = ctx.platform.undo_last_insertion();
        update_snapshot(&ctx, |snap| {
            snap.state = DictationState::Completed;
            snap.processed_text = "Undid last dictation".into();
        });
        schedule_idle_reset(&ctx.app, &ctx.platform, &ctx.dictation, 1000);
        return;
    }

    if processed.processed_text.trim().is_empty() {
        update_snapshot(&ctx, |snap| {
            snap.state = DictationState::Idle;
            snap.partial_text.clear();
        });
        return;
    }

    if settings.history_enabled && !settings.privacy_mode {
        let rec = TranscriptRecord {
            id: Uuid::new_v4().to_string(),
            created_at: Timestamp::now().to_string(),
            source: "dictation".into(),
            language: final_step.language.clone(),
            raw_text: processed.raw_text.clone(),
            processed_text: processed.processed_text.clone(),
            words: final_step.words.clone(),
            duration_ms: audio_dur_ms,
            latency_ms,
            real_time_factor: rtf,
            target_app: ctx.foreground.as_ref().map(|f| f.app_name.clone()),
            audio_path: None,
        };
        let _ = ctx.storage.insert_history(&rec);
    }

    if insert_mode == InsertionBehavior::LiveInsert && live_inserted_len > 0 {
        update_snapshot(&ctx, |snap| {
            snap.state = DictationState::Completed;
            snap.committed_text = processed.raw_text;
            snap.processed_text = processed.processed_text;
            snap.partial_text.clear();
            snap.latency_ms = Some(latency_ms);
            snap.real_time_factor = Some(rtf);
        });
        schedule_idle_reset(&ctx.app, &ctx.platform, &ctx.dictation, 1200);
        return;
    }

    if insert_mode == InsertionBehavior::ReviewBeforeInsert {
        update_snapshot(&ctx, |snap| {
            snap.state = DictationState::ReadyToInsert;
            snap.committed_text = processed.raw_text;
            snap.processed_text = processed.processed_text;
            snap.partial_text.clear();
            snap.latency_ms = Some(latency_ms);
            snap.real_time_factor = Some(rtf);
        });
        return;
    }

    let copy_only = insert_mode == InsertionBehavior::CopyOnly;
    let outcome = ctx.platform.insert_text(
        &processed.processed_text,
        ctx.foreground.as_ref(),
        settings.preserve_clipboard,
        copy_only,
    );

    let (next_state, err_msg) = match outcome {
        Ok(InsertionOutcome::DivertedFocusChanged(msg))
        | Ok(InsertionOutcome::BlockedProtectedOrElevated(msg)) => {
            (DictationState::ReadyToInsert, Some(msg))
        }
        Ok(InsertionOutcome::MissingAccessibilityPermission) => (
            DictationState::ReadyToInsert,
            Some("Accessibility permission missing; transcript copied to clipboard".into()),
        ),
        Ok(_) => (DictationState::Completed, None),
        Err(e) => (DictationState::Error, Some(e.to_string())),
    };

    update_snapshot(&ctx, |snap| {
        snap.state = next_state;
        snap.committed_text = processed.raw_text;
        snap.processed_text = processed.processed_text;
        snap.partial_text.clear();
        snap.error_message = err_msg;
        snap.latency_ms = Some(latency_ms);
        snap.real_time_factor = Some(rtf);
    });

    if next_state == DictationState::Completed {
        schedule_idle_reset(&ctx.app, &ctx.platform, &ctx.dictation, 1300);
    }
}

fn update_snapshot(ctx: &WorkerCtx, mutate: impl FnOnce(&mut DictationSnapshot)) {
    let snap = {
        let Ok(mut inner) = ctx.dictation.lock() else {
            return;
        };
        mutate(&mut inner.snapshot);
        inner.snapshot.clone()
    };
    emit_snapshot(&ctx.app, &ctx.platform, &snap);
}

fn fail_worker(ctx: &WorkerCtx, message: String) {
    if ctx.settings.audio_cues_enabled {
        play_cue_async(CueKind::Error);
    }
    let key = ctx.settings.shortcut_cancel.clone();
    bind_cancel_shortcut_active(&ctx.app, &key, false);
    update_snapshot(ctx, |snap| {
        snap.state = DictationState::Error;
        snap.error_message = Some(message);
        snap.rms_level = 0.0;
    });
}
