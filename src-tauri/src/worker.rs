//! Dedicated background worker driving live CPAL capture, TinyASR streaming,
//! deterministic text processing, and focus-safe OS insertion.

use crate::shortcuts::bind_cancel_shortcut_active;
use crate::state::{DictationInner, LanguageCommand, emit_snapshot, schedule_idle_reset};
use audio_engine::{CaptureSession, CueKind, play_cue_async};
use jiff::Timestamp;
use model_manager::ModelManager;
use platform::{InsertionOutcome, PlatformBackend};
use speech_engine::{LanguageDetector, LiveDictationSession, LoadedModels, ModelRuntime};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use storage::Storage;
use tauri::AppHandle;
use text_processor::{ProcessorConfig, TextProcessor, VoiceAction};
use tiny_voices_core::{
    ActivationMode, AppProfile, AppSettings, DictationSnapshot, DictationState, ForegroundContext,
    InsertionBehavior, RecognitionMode, Result as CoreResult, TranscriptRecord,
};
use uuid::Uuid;

struct PendingModelSwap {
    seq: u64,
    target_lang: String,
    rx: mpsc::Receiver<CoreResult<Arc<LoadedModels>>>,
}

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
    pub force_language: Arc<Mutex<Option<LanguageCommand>>>,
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

    let mut lid_opt = if manual_lang.is_none() && installed.len() > 1 {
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
    let mut switch_seq: u64 = 0;
    let mut pending_swap: Option<PendingModelSwap> = None;

    while !ctx.stop_flag.load(Ordering::Acquire) {
        if capture.is_disconnected() {
            fail_worker(&ctx, "Microphone disconnected during dictation".into());
            return;
        }

        // Check if an in-flight asynchronous model load completed without pausing capture.
        if let Some(ref swap) = pending_swap
            && let Ok(load_res) = swap.rx.try_recv()
        {
            let completed_seq = swap.seq;
            let next_lang = swap.target_lang.clone();
            pending_swap = None;
            if completed_seq == switch_seq {
                match load_res {
                    Ok(loaded) => {
                        if let Err(err) = live.apply_manual_language_loaded(&next_lang, loaded) {
                            update_snapshot(&ctx, |snap| {
                                snap.error_message = Some(err.to_string());
                            });
                        } else {
                            let step = live.preview_snapshot(Some(1.0));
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
                            let preview_processed = if step.all_committed_text.is_empty() {
                                String::new()
                            } else {
                                TextProcessor::process(&step.all_committed_text, &proc_cfg)
                                    .processed_text
                            };
                            update_snapshot(&ctx, |snap| {
                                snap.error_message = None;
                                snap.detected_language = Some(next_lang);
                                snap.language_confidence = Some(1.0);
                                snap.committed_text = step.all_committed_text;
                                snap.partial_text = step.partial_text;
                                snap.processed_text = preview_processed;
                            });
                        }
                    }
                    Err(err) => {
                        update_snapshot(&ctx, |snap| {
                            snap.error_message = Some(err.to_string());
                        });
                    }
                }
            }
        }

        if let Ok(mut fl) = ctx.force_language.lock()
            && let Some(cmd) = fl.take()
        {
            switch_seq += 1;
            match cmd {
                LanguageCommand::Auto => {
                    pending_swap = None;
                    let latest_favs = ctx
                        .storage
                        .load_settings()
                        .map(|s| s.favorite_languages)
                        .unwrap_or_else(|_| settings.favorite_languages.clone());
                    let latest_installed = ctx.model_manager.installed_language_codes();
                    if lid_opt.is_none() && latest_installed.len() > 1 {
                        lid_opt = ctx
                            .runtime
                            .load_lid(&ctx.model_manager, threads)
                            .ok()
                            .flatten();
                    }
                    live.switch_to_auto(&latest_favs, &latest_installed);
                    update_snapshot(&ctx, |snap| {
                        snap.error_message = None;
                        snap.language_confidence = None;
                    });
                }
                LanguageCommand::Manual(new_lang) => {
                    if let Some(warm) = ctx.runtime.cached_for_language(
                        &ctx.model_manager,
                        &new_lang,
                        settings.use_tinypar,
                    ) {
                        pending_swap = None;
                        if let Err(err) = live.apply_manual_language_loaded(&new_lang, warm) {
                            update_snapshot(&ctx, |snap| {
                                snap.error_message = Some(err.to_string());
                            });
                        } else {
                            let step = live.preview_snapshot(Some(1.0));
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
                            let preview_processed = if step.all_committed_text.is_empty() {
                                String::new()
                            } else {
                                TextProcessor::process(&step.all_committed_text, &proc_cfg)
                                    .processed_text
                            };
                            update_snapshot(&ctx, |snap| {
                                snap.error_message = None;
                                snap.detected_language = Some(new_lang);
                                snap.language_confidence = Some(1.0);
                                snap.committed_text = step.all_committed_text;
                                snap.partial_text = step.partial_text;
                                snap.processed_text = preview_processed;
                            });
                        }
                    } else {
                        // Load uncached `.tzf` model pack on a helper thread so mic draining & timer never freeze.
                        let (tx, rx) = mpsc::channel();
                        let rt = Arc::clone(&ctx.runtime);
                        let mgr = Arc::clone(&ctx.model_manager);
                        let lang_clone = new_lang.clone();
                        let use_tp = settings.use_tinypar;
                        thread::Builder::new()
                            .name("tv-lang-loader".into())
                            .spawn(move || {
                                let res = rt.load_for_language(&mgr, &lang_clone, threads, use_tp);
                                let _ = tx.send(res);
                            })
                            .ok();
                        pending_swap = Some(PendingModelSwap {
                            seq: switch_seq,
                            target_lang: new_lang,
                            rx,
                        });
                    }
                }
            }
        }

        let (pcm_16k, stats) = match capture.drain_16khz() {
            Ok(v) => v,
            Err(err) => {
                fail_worker(&ctx, err.to_string());
                return;
            }
        };

        if pending_swap.is_some() {
            live.record_deferred_audio(&pcm_16k);
            if stats.rms > 0.02 {
                last_speech_at = Instant::now();
            }
            update_snapshot(&ctx, |snap| {
                snap.rms_level = stats.rms;
                snap.duration_ms = start_instant.elapsed().as_millis() as u64;
            });
            thread::sleep(Duration::from_millis(40));
            continue;
        }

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
        drop(pending_swap);
        drop(capture);
        drop(live);
        if settings.audio_cues_enabled {
            play_cue_async(CueKind::Stop);
        }
        return;
    }

    if let Some(swap) = pending_swap.take()
        && let Ok(Ok(loaded)) = swap.rx.recv_timeout(Duration::from_secs(3))
    {
        let _ = live.apply_manual_language_loaded(&swap.target_lang, loaded);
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
