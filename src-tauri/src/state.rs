//! Central application state and live dictation session coordinator.

use crate::overlay::sync_overlay_for_state;
use crate::shortcuts::bind_cancel_shortcut_active;
use crate::tray::update_tray_tooltip;
use crate::worker::{WorkerCtx, run_dictation_worker};
use model_manager::ModelManager;
use platform::{InsertionOutcome, PlatformBackend, clipboard::copy_text, current_platform};
use speech_engine::ModelRuntime;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use storage::Storage;
use tauri::{AppHandle, Emitter};
use tiny_voices_core::{
    AppProfile, CoreError, DictationSnapshot, DictationState, ForegroundContext, Result,
    TranscriptWord,
};

pub(crate) enum LanguageCommand {
    Manual(String),
    Auto,
}

pub(crate) struct ActiveRun {
    stop_flag: Arc<AtomicBool>,
    cancel_flag: Arc<AtomicBool>,
    force_language: Arc<Mutex<Option<LanguageCommand>>>,
    worker: Option<JoinHandle<()>>,
}

pub(crate) struct DictationInner {
    pub snapshot: DictationSnapshot,
    pub active: Option<ActiveRun>,
    pub last_target: Option<ForegroundContext>,
    pub last_words: Vec<TranscriptWord>,
}

/// Shared Tauri-managed backend state coordinating audio, TinyASR, storage, and native OS integration.
pub struct AppState {
    pub app_data_dir: PathBuf,
    pub storage: Arc<Storage>,
    pub model_manager: Arc<ModelManager>,
    pub runtime: Arc<ModelRuntime>,
    pub platform: Arc<dyn PlatformBackend>,
    dictation: Arc<Mutex<DictationInner>>,
    pub download_cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
    pub file_cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
    pub local_api_stop: Mutex<Option<Arc<AtomicBool>>>,
}

impl AppState {
    /// Initializes persistent storage, model manager, runtime cache, and platform backend.
    pub fn initialize(app_data_dir: PathBuf) -> Result<Self> {
        let storage = Arc::new(Storage::open(&app_data_dir)?);
        let model_manager = Arc::new(ModelManager::new(&app_data_dir)?);
        let runtime = Arc::new(ModelRuntime::new());
        let platform: Arc<dyn PlatformBackend> = Arc::from(current_platform());

        if let Ok(settings) = storage.load_settings() {
            let _ = storage.purge_expired_history(settings.history_retention_days);
            runtime.set_low_memory(settings.low_memory_mode);
        }

        let initial_snapshot = DictationSnapshot {
            state: DictationState::Idle,
            detected_language: None,
            language_confidence: None,
            partial_text: String::new(),
            committed_text: String::new(),
            processed_text: String::new(),
            rms_level: 0.0,
            duration_ms: 0,
            target_app_name: None,
            error_message: None,
            real_time_factor: None,
            latency_ms: None,
        };

        Ok(Self {
            app_data_dir,
            storage,
            model_manager,
            runtime,
            platform,
            dictation: Arc::new(Mutex::new(DictationInner {
                snapshot: initial_snapshot,
                active: None,
                last_target: None,
                last_words: Vec::new(),
            })),
            download_cancels: Mutex::new(HashMap::new()),
            file_cancels: Mutex::new(HashMap::new()),
            local_api_stop: Mutex::new(None),
        })
    }

    /// Returns a cloned snapshot of current dictation state and transcripts.
    #[must_use]
    pub fn current_snapshot(&self) -> DictationSnapshot {
        self.dictation
            .lock()
            .map(|g| g.snapshot.clone())
            .unwrap_or_else(|_| DictationSnapshot {
                state: DictationState::Error,
                detected_language: None,
                language_confidence: None,
                partial_text: String::new(),
                committed_text: String::new(),
                processed_text: String::new(),
                rms_level: 0.0,
                duration_ms: 0,
                target_app_name: None,
                error_message: Some("internal state lock unavailable".into()),
                real_time_factor: None,
                latency_ms: None,
            })
    }

    /// Starts live microphone dictation in a dedicated background worker thread.
    pub fn start_dictation(&self, app: &AppHandle) -> Result<DictationSnapshot> {
        let settings = self.storage.load_settings()?;
        let profiles = self.storage.list_profiles()?;
        let foreground = self.platform.active_foreground().ok();

        if let Some(ref fg) = foreground {
            if let Some(prof) = find_matching_profile(&profiles, fg)
                && prof.excluded
            {
                return Err(CoreError::Platform(format!(
                    "{} is on your privacy exclusion list",
                    fg.app_name
                )));
            }
            if fg.is_protected_field {
                return Err(CoreError::Platform(
                    "Protected password/secure input field focused; dictation paused for safety"
                        .into(),
                ));
            }
        }

        let matched_profile = foreground
            .as_ref()
            .and_then(|fg| find_matching_profile(&profiles, fg).cloned());

        let stop_flag = Arc::new(AtomicBool::new(false));
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let force_language = Arc::new(Mutex::new(None));

        {
            let mut inner = self
                .dictation
                .lock()
                .map_err(|_| CoreError::SpeechEngine("state lock poisoned".into()))?;
            if inner.snapshot.state.is_active() {
                return Ok(inner.snapshot.clone());
            }
            inner.snapshot = DictationSnapshot {
                state: DictationState::LoadingModel,
                detected_language: settings
                    .manual_language
                    .clone()
                    .or_else(|| settings.last_confident_language.clone()),
                language_confidence: None,
                partial_text: String::new(),
                committed_text: String::new(),
                processed_text: String::new(),
                rms_level: 0.0,
                duration_ms: 0,
                target_app_name: foreground.as_ref().map(|f| f.app_name.clone()),
                error_message: None,
                real_time_factor: None,
                latency_ms: None,
            };
            inner.last_target = foreground.clone();
            inner.last_words.clear();
            inner.active = Some(ActiveRun {
                stop_flag: Arc::clone(&stop_flag),
                cancel_flag: Arc::clone(&cancel_flag),
                force_language: Arc::clone(&force_language),
                worker: None,
            });
        }

        emit_snapshot(app, &self.platform, &self.current_snapshot());
        bind_cancel_shortcut_active(app, &settings.shortcut_cancel, true);

        let ctx = WorkerCtx {
            app: app.clone(),
            storage: Arc::clone(&self.storage),
            model_manager: Arc::clone(&self.model_manager),
            runtime: Arc::clone(&self.runtime),
            platform: Arc::clone(&self.platform),
            dictation: Arc::clone(&self.dictation),
            settings,
            profile: matched_profile,
            foreground,
            stop_flag,
            cancel_flag,
            force_language,
        };

        let handle = thread::Builder::new()
            .name("tv-dictation-worker".into())
            .spawn(move || run_dictation_worker(ctx))
            .map_err(|e| CoreError::SpeechEngine(format!("failed spawning worker: {e}")))?;

        if let Ok(mut inner) = self.dictation.lock()
            && let Some(ref mut run) = inner.active
        {
            run.worker = Some(handle);
        }

        Ok(self.current_snapshot())
    }

    /// Signals the active dictation worker to flush trailing audio, finalize, and insert/review.
    pub fn stop_and_finalize(&self, app: &AppHandle) -> Result<DictationSnapshot> {
        let cancel_key = self
            .storage
            .load_settings()
            .map(|s| s.shortcut_cancel)
            .unwrap_or_else(|_| "Escape".into());
        bind_cancel_shortcut_active(app, &cancel_key, false);

        let worker_opt = {
            let mut inner = self
                .dictation
                .lock()
                .map_err(|_| CoreError::SpeechEngine("state lock poisoned".into()))?;
            if let Some(ref mut run) = inner.active {
                run.stop_flag.store(true, Ordering::Release);
                run.worker.take()
            } else {
                None
            }
        };

        if let Some(handle) = worker_opt {
            let _ = handle.join();
        }
        Ok(self.current_snapshot())
    }

    /// Immediately aborts active dictation, releases microphone, and discards session audio.
    pub fn cancel_dictation(&self, app: &AppHandle) {
        let cancel_key = self
            .storage
            .load_settings()
            .map(|s| s.shortcut_cancel)
            .unwrap_or_else(|_| "Escape".into());
        bind_cancel_shortcut_active(app, &cancel_key, false);

        let worker_opt = {
            let Ok(mut inner) = self.dictation.lock() else {
                return;
            };
            if let Some(ref mut run) = inner.active {
                run.cancel_flag.store(true, Ordering::Release);
                run.stop_flag.store(true, Ordering::Release);
                run.worker.take()
            } else {
                None
            }
        };
        if let Some(handle) = worker_opt {
            let _ = handle.join();
        }

        if let Ok(mut inner) = self.dictation.lock() {
            inner.snapshot.state = DictationState::Idle;
            inner.snapshot.partial_text.clear();
            inner.snapshot.rms_level = 0.0;
            inner.active = None;
        }
        emit_snapshot(app, &self.platform, &self.current_snapshot());
    }

    /// Switches active recognition language (persisted to SQLite and signaled cleanly to any live worker).
    pub fn switch_live_language(&self, app: &AppHandle, lang: &str) -> Result<()> {
        let trimmed = lang.trim();
        let next_manual = if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
            None
        } else {
            if self
                .model_manager
                .find_installed_model_for_language(trimmed)
                .is_none()
            {
                return Err(CoreError::Model(format!(
                    "no installed language pack covers '{trimmed}'; install one in Language Packs"
                )));
            }
            Some(trimmed.to_string())
        };

        if let Ok(mut settings) = self.storage.load_settings() {
            settings.manual_language = next_manual.clone();
            if let Some(ref code) = next_manual {
                let fav = model_manager::primary_favorite_code(code);
                if !settings
                    .favorite_languages
                    .iter()
                    .any(|f| f.eq_ignore_ascii_case(&fav))
                {
                    settings.favorite_languages.push(fav);
                }
                settings.last_confident_language = Some(code.clone());
            }
            self.storage.save_settings(&settings)?;
            let _ = app.emit("tiny-voices://settings-updated", &settings);
        }

        let cmd = match next_manual.clone() {
            Some(code) => LanguageCommand::Manual(code),
            None => LanguageCommand::Auto,
        };

        let mut switched_live = false;
        if let Ok(mut inner) = self.dictation.lock() {
            if let Some(ref run) = inner.active
                && let Ok(mut g) = run.force_language.lock()
            {
                *g = Some(cmd);
                switched_live = true;
            }
            if let Some(code) = next_manual {
                inner.snapshot.detected_language = Some(code);
                inner.snapshot.language_confidence = switched_live.then_some(1.0);
            } else if switched_live {
                inner.snapshot.language_confidence = None;
            }
        }
        if switched_live {
            emit_snapshot(app, &self.platform, &self.current_snapshot());
        }
        Ok(())
    }

    /// Returns a cloned snapshot of the foreground window captured for the current/latest dictation.
    #[must_use]
    pub fn last_target(&self) -> Option<ForegroundContext> {
        self.dictation
            .lock()
            .ok()
            .and_then(|g| g.last_target.clone())
    }

    /// Inserts reviewed text when the session paused in `ReadyToInsert` mode.
    pub fn confirm_review_insert(
        &self,
        app: &AppHandle,
        text_override: Option<String>,
    ) -> Result<()> {
        let (text, target, preserve_clip) = {
            let inner = self
                .dictation
                .lock()
                .map_err(|_| CoreError::SpeechEngine("state lock poisoned".into()))?;
            let txt = text_override.unwrap_or_else(|| inner.snapshot.processed_text.clone());
            let preserve = self
                .storage
                .load_settings()
                .map(|s| s.preserve_clipboard)
                .unwrap_or(true);
            (txt, inner.last_target.clone(), preserve)
        };

        let outcome = self
            .platform
            .insert_text(&text, target.as_ref(), preserve_clip, false)?;

        if let Ok(mut inner) = self.dictation.lock() {
            inner.snapshot.processed_text = text;
            inner.snapshot.state = match outcome {
                InsertionOutcome::DivertedFocusChanged(msg)
                | InsertionOutcome::BlockedProtectedOrElevated(msg) => {
                    inner.snapshot.error_message = Some(msg);
                    DictationState::ReadyToInsert
                }
                InsertionOutcome::MissingAccessibilityPermission => {
                    inner.snapshot.error_message = Some(
                        "Grant Accessibility permission to insert directly; transcript copied to clipboard"
                            .into(),
                    );
                    DictationState::ReadyToInsert
                }
                _ => DictationState::Completed,
            };
        }
        emit_snapshot(app, &self.platform, &self.current_snapshot());
        schedule_idle_reset(app, &self.platform, &self.dictation, 1400);
        Ok(())
    }

    /// Copies the most recent processed transcript to the clipboard.
    pub fn copy_last_transcript(&self) -> Result<()> {
        let snap = self.current_snapshot();
        let text = if !snap.processed_text.is_empty() {
            snap.processed_text
        } else {
            snap.committed_text
        };
        if text.is_empty() {
            return Err(CoreError::InvalidInput(
                "no recent transcript to copy".into(),
            ));
        }
        copy_text(&text)
    }

    /// Dismisses review/error banner and returns widget cleanly to Idle.
    pub fn reset_to_idle(&self, app: &AppHandle) {
        if let Ok(mut inner) = self.dictation.lock() {
            inner.snapshot.state = DictationState::Idle;
            inner.snapshot.error_message = None;
        }
        emit_snapshot(app, &self.platform, &self.current_snapshot());
    }
}

fn find_matching_profile<'a>(
    profiles: &'a [AppProfile],
    fg: &ForegroundContext,
) -> Option<&'a AppProfile> {
    profiles.iter().find(|p| {
        !p.app_identifier.trim().is_empty()
            && (p.app_identifier.eq_ignore_ascii_case(&fg.app_identifier)
                || p.app_identifier.eq_ignore_ascii_case(&fg.app_name))
    })
}

pub(crate) fn schedule_idle_reset(
    app: &AppHandle,
    platform: &Arc<dyn PlatformBackend>,
    dictation: &Arc<Mutex<DictationInner>>,
    delay_ms: u64,
) {
    let app_c = app.clone();
    let plat_c = Arc::clone(platform);
    let dict_c = Arc::clone(dictation);
    thread::Builder::new()
        .name("tv-overlay-hide".into())
        .spawn(move || {
            thread::sleep(Duration::from_millis(delay_ms));
            let snap = {
                let Ok(mut inner) = dict_c.lock() else {
                    return;
                };
                if inner.snapshot.state != DictationState::Completed {
                    return;
                }
                inner.snapshot.state = DictationState::Idle;
                inner.active = None;
                inner.snapshot.clone()
            };
            emit_snapshot(&app_c, &plat_c, &snap);
        })
        .ok();
}

pub fn emit_snapshot(
    app: &AppHandle,
    platform: &Arc<dyn PlatformBackend>,
    snap: &DictationSnapshot,
) {
    sync_overlay_for_state(app, platform.as_ref(), snap.state);
    update_tray_tooltip(app, snap.state);
    let _ = app.emit("tiny-voices://dictation-state", snap);
}
