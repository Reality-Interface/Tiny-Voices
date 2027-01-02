//! Live streaming dictation coordinator over `tinyasr::Session` and `tinyasr::Transcription`.
//!
//! Guarantees:
//! - Partial transcripts (`open` + `tail`) remain ephemeral and never contaminate committed words.
//! - `Event::Commit` appends finalized words cleanly without duplication.
//! - `Event::Replace` replaces committed words when TinyPar formats long transcripts.
//! - Language changes via TinyLID or instant user selection replay buffered session audio cleanly.

use crate::language_id::LanguageDetector;
use crate::runtime::{LoadedModels, ModelRuntime};
use model_manager::ModelManager;
use std::sync::Arc;
use tiny_voices_core::{CoreError, RecognitionMode, Result, TranscriptWord, join_words};
use tinyasr::{Event, Options, Session, Transcription, Word};

/// Incremental state delta emitted after feeding an audio chunk or finalizing a session.
#[derive(Debug, Clone)]
pub struct LiveStepUpdate {
    pub newly_committed_text: String,
    pub all_committed_text: String,
    pub partial_text: String,
    pub speech_detected: bool,
    pub end_of_utterance: bool,
    pub language: String,
    pub language_confidence: Option<f32>,
    pub words: Vec<TranscriptWord>,
}

/// Threshold below which a language switch replays existing utterance audio; above it,
/// prior committed text is preserved cleanly and the new language starts streaming seamlessly.
const SHORT_UTTERANCE_REPLAY_SAMPLES: usize = 16_000 * 10;

/// Active live dictation session holding buffered session PCM for language replay or second-pass polish.
///
/// `inner` (`Session<'static>`) borrows `models` and is always dropped explicitly first inside `Drop`.
pub struct LiveDictationSession {
    inner: Option<Session<'static>>,
    models: Arc<LoadedModels>,
    detector: LanguageDetector,
    recognition_mode: RecognitionMode,
    bias_phrases: Vec<String>,
    buffered_16k: Vec<f32>,
    segment_start_sample: usize,
    prefix_word_count: usize,
    committed_words: Vec<TranscriptWord>,
    current_partial: String,
    speech_detected: bool,
}

impl Drop for LiveDictationSession {
    fn drop(&mut self) {
        self.inner.take();
        // Scrub any retained raw PCM microphone audio on cancellation, error, or completion.
        self.buffered_16k.fill(0.0);
        self.buffered_16k.clear();
    }
}

impl LiveDictationSession {
    /// Starts a live recognition session for the initial active/fallback language.
    pub fn start(
        runtime: &ModelRuntime,
        manager: &ModelManager,
        detector: LanguageDetector,
        recognition_mode: RecognitionMode,
        threads: usize,
        use_tinypar: bool,
        bias_phrases: Vec<String>,
    ) -> Result<Self> {
        let lang = detector.active_language().to_string();
        let loaded = runtime.load_for_language(manager, &lang, threads, use_tinypar)?;
        let session = create_session(&loaded, &lang, recognition_mode, &bias_phrases)?;

        Ok(Self {
            inner: Some(session),
            models: loaded,
            detector,
            recognition_mode,
            bias_phrases,
            buffered_16k: Vec::with_capacity(16_000 * 15),
            segment_start_sample: 0,
            prefix_word_count: 0,
            committed_words: Vec::new(),
            current_partial: String::new(),
            speech_detected: false,
        })
    }
}

impl LiveDictationSession {
    /// Returns the currently active recognition language code.
    #[must_use]
    pub fn language(&self) -> &str {
        self.detector.active_language()
    }

    /// Returns total duration of buffered session audio in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u64 {
        ((self.buffered_16k.len() as u64) * 1000) / 16_000
    }

    /// Feeds a 16 kHz mono chunk, runs progressive TinyLID checks, and updates committed/partial transcripts.
    pub fn push_audio(
        &mut self,
        pcm_16k: &[f32],
        runtime: &ModelRuntime,
        manager: &ModelManager,
        lid: Option<&tinyasr::lid::Model>,
        threads: usize,
        use_tinypar: bool,
    ) -> Result<LiveStepUpdate> {
        runtime.touch();
        if !pcm_16k.is_empty() {
            self.buffered_16k.extend_from_slice(pcm_16k);
            // Simple energy gate paired with TinyASR's internal Silero VAD output events.
            if pcm_16k.iter().any(|&s| s.abs() > 0.015) {
                self.speech_detected = true;
            }
        }

        let active_slice = &self.buffered_16k[self.segment_start_sample..];
        if let Some(decision) = self.detector.maybe_check_live(lid, active_slice)
            && decision.changed_from_active
        {
            self.switch_language_and_replay(
                &decision.language,
                runtime,
                manager,
                threads,
                use_tinypar,
            )?;
            return Ok(self.current_snapshot(String::new(), false, Some(decision.confidence)));
        }

        let events = match self.inner.as_mut() {
            Some(sess) if !pcm_16k.is_empty() => sess.push(pcm_16k),
            _ => Vec::new(),
        };

        let (newly_committed, eou) = self.apply_events(events);
        Ok(self.current_snapshot(newly_committed, eou, None))
    }

    /// Buffers raw PCM while an asynchronous background model swap is in flight so capture never stalls.
    pub fn record_deferred_audio(&mut self, pcm_16k: &[f32]) {
        if !pcm_16k.is_empty() {
            self.buffered_16k.extend_from_slice(pcm_16k);
            if pcm_16k.iter().any(|&s| s.abs() > 0.015) {
                self.speech_detected = true;
            }
        }
    }

    /// Manually switches recognition language mid-session using a preloaded/warm bundle without blocking audio capture.
    pub fn apply_manual_language_loaded(
        &mut self,
        new_lang: &str,
        loaded: Arc<LoadedModels>,
    ) -> Result<()> {
        self.detector.set_manual_language(new_lang);
        self.apply_loaded_switch(new_lang, loaded)
    }

    /// Re-enables TinyLID auto-detection mid-session without stopping the active capture stream.
    pub fn switch_to_auto(&mut self, favorites: &[String], installed_codes: &[String]) {
        self.detector.unlock_auto(favorites, installed_codes);
    }

    /// Returns committed + partial preview text snapshot cleanly without requiring audio input.
    #[must_use]
    pub fn preview_snapshot(&self, confidence: Option<f32>) -> LiveStepUpdate {
        self.current_snapshot(String::new(), false, confidence)
    }

    /// Manually switches recognition language mid-session, locking out TinyLID auto-reverts.
    pub fn switch_manual_language(
        &mut self,
        new_lang: &str,
        runtime: &ModelRuntime,
        manager: &ModelManager,
        threads: usize,
        use_tinypar: bool,
    ) -> Result<()> {
        self.detector.set_manual_language(new_lang);
        self.switch_language_and_replay(new_lang, runtime, manager, threads, use_tinypar)
    }

    /// Switches recognition language mid-session using cached or freshly loaded models.
    pub fn switch_language_and_replay(
        &mut self,
        new_lang: &str,
        runtime: &ModelRuntime,
        manager: &ModelManager,
        threads: usize,
        use_tinypar: bool,
    ) -> Result<()> {
        let loaded = runtime.load_for_language(manager, new_lang, threads, use_tinypar)?;
        self.apply_loaded_switch(new_lang, loaded)
    }

    fn apply_loaded_switch(&mut self, new_lang: &str, loaded: Arc<LoadedModels>) -> Result<()> {
        let replay_short = self
            .buffered_16k
            .len()
            .saturating_sub(self.segment_start_sample)
            <= SHORT_UTTERANCE_REPLAY_SAMPLES;

        if !replay_short {
            // Preserve committed prior-language text rather than freezing CPU to replay minutes of audio.
            if let Some(mut prev) = self.inner.take() {
                let tail_events = prev.finish();
                let _ = self.apply_events(tail_events);
            }
            self.current_partial.clear();
            self.segment_start_sample = self.buffered_16k.len();
            self.prefix_word_count = self.committed_words.len();
            let new_sess =
                create_session(&loaded, new_lang, self.recognition_mode, &self.bias_phrases)?;
            self.models = loaded;
            self.inner = Some(new_sess);
            return Ok(());
        }

        self.inner.take();
        let mut new_sess =
            create_session(&loaded, new_lang, self.recognition_mode, &self.bias_phrases)?;

        self.models = loaded;
        self.committed_words.truncate(self.prefix_word_count);
        self.current_partial.clear();

        // Replay existing short segment audio in 320 ms blocks so streaming state mirrors real capture.
        let mut offset = self.segment_start_sample;
        while offset < self.buffered_16k.len() {
            let end = (offset + 5120).min(self.buffered_16k.len());
            let evs = new_sess.push(&self.buffered_16k[offset..end]);
            self.apply_events(evs);
            offset = end;
        }
        self.inner = Some(new_sess);
        Ok(())
    }

    /// Finishes the live stream, flushes pending audio, runs optional second-pass polish,
    /// and returns final words and text. Session audio is wiped immediately on completion.
    pub fn finish(
        mut self,
        runtime: &ModelRuntime,
        manager: &ModelManager,
        lid: Option<&tinyasr::lid::Model>,
        threads: usize,
        use_tinypar: bool,
        run_second_pass: bool,
    ) -> Result<(LiveStepUpdate, bool)> {
        runtime.touch();
        let active_slice = &self.buffered_16k[self.segment_start_sample..];
        let final_decision = self.detector.finalize(lid, active_slice);
        if final_decision.changed_from_active {
            let _ = self.switch_language_and_replay(
                &final_decision.language,
                runtime,
                manager,
                threads,
                use_tinypar,
            );
        }

        let final_events = match self.inner.take() {
            Some(mut sess) => sess.finish(),
            None => Vec::new(),
        };
        let (newly_committed, eou) = self.apply_events(final_events);
        self.current_partial.clear();

        // Optional full-context second-pass polish using `tinyasr::Transcription` on the current active segment.
        let segment_audio = &self.buffered_16k[self.segment_start_sample..];
        if run_second_pass
            && !segment_audio.is_empty()
            && self.recognition_mode == RecognitionMode::Accurate
            && let Ok(mut tx) =
                Transcription::new(&self.models.models, self.detector.active_language(), 4)
        {
            if !self.bias_phrases.is_empty() {
                let refs: Vec<&str> = self.bias_phrases.iter().map(String::as_str).collect();
                tx.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
            }
            tx.push(segment_audio);
            tx.finish();
            let mut polished = Vec::new();
            for block in tx {
                polished.extend(block.into_iter().map(map_word));
            }
            if !polished.is_empty() {
                self.committed_words.truncate(self.prefix_word_count);
                self.committed_words.extend(polished);
            }
        }

        // Explicitly scrub buffered session audio immediately following transcription.
        self.buffered_16k.fill(0.0);
        self.buffered_16k.clear();

        let update = self.current_snapshot(newly_committed, eou, Some(final_decision.confidence));
        Ok((update, final_decision.confident_enough_to_remember))
    }

    fn apply_events(&mut self, events: Vec<Event>) -> (String, bool) {
        let mut newly = Vec::new();
        let mut eou = false;

        for ev in events {
            match ev {
                Event::Commit(words) => {
                    let mapped: Vec<TranscriptWord> = words.into_iter().map(map_word).collect();
                    if !mapped.is_empty() {
                        self.speech_detected = true;
                        newly.extend(mapped.clone());
                        self.committed_words.extend(mapped);
                    }
                }
                Event::Replace(words) => {
                    let mapped: Vec<TranscriptWord> = words.into_iter().map(map_word).collect();
                    if !mapped.is_empty() {
                        self.committed_words = mapped;
                    }
                }
                Event::Partial { open, tail } => {
                    let mut combined: Vec<TranscriptWord> =
                        open.into_iter().map(map_word).collect();
                    combined.extend(tail.into_iter().map(map_word));
                    if !combined.is_empty() {
                        self.speech_detected = true;
                    }
                    self.current_partial = join_words(&combined);
                }
                Event::Eou { p, .. } => {
                    if p > 0.5 {
                        eou = true;
                    }
                }
            }
        }

        (join_words(&newly), eou)
    }

    fn current_snapshot(
        &self,
        newly_committed_text: String,
        end_of_utterance: bool,
        language_confidence: Option<f32>,
    ) -> LiveStepUpdate {
        LiveStepUpdate {
            newly_committed_text,
            all_committed_text: join_words(&self.committed_words),
            partial_text: self.current_partial.clone(),
            speech_detected: self.speech_detected,
            end_of_utterance,
            language: self.detector.active_language().to_string(),
            language_confidence,
            words: self.committed_words.clone(),
        }
    }
}

fn create_session(
    loaded: &LoadedModels,
    lang: &str,
    mode: RecognitionMode,
    bias_phrases: &[String],
) -> Result<Session<'static>> {
    let opts = match mode {
        RecognitionMode::Fast => Options {
            beam: 1,
            low_cpu: true,
            ..Options::default()
        },
        RecognitionMode::Accurate => Options {
            beam: tinyasr::DEFAULT_BEAM,
            low_cpu: false,
            ..Options::default()
        },
    };

    // SAFETY: `Arc<LoadedModels>` is stored inside `LiveDictationSession` and explicitly outlives `Session`.
    let static_models: &'static tinyasr::Models =
        unsafe { &*(&loaded.models as *const tinyasr::Models) };
    let mut sess = Session::new(static_models, lang, opts)
        .map_err(|e| CoreError::SpeechEngine(format!("failed creating TinyASR session: {e}")))?;

    if !bias_phrases.is_empty() {
        let refs: Vec<&str> = bias_phrases.iter().map(String::as_str).collect();
        sess.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
    }

    Ok(sess)
}

fn map_word(w: Word) -> TranscriptWord {
    TranscriptWord {
        text: w.text,
        start: w.start,
        end: w.end,
        join: w.join,
    }
}
