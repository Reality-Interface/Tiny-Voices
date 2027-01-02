//! Full-context offline audio file transcription and TXT/SRT/VTT/JSON export.

use crate::language_id::{format_srt_timestamp, format_vtt_timestamp};
use crate::runtime::ModelRuntime;
use model_manager::ModelManager;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tiny_voices_core::{CoreError, RecognitionMode, Result, TranscriptWord, join_words};
use tinyasr::Transcription;

/// Streaming progress update emitted during file transcription.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchProgress {
    pub file_id: String,
    pub progress: f32,
    pub words_so_far: usize,
}

/// Complete offline file transcription output with word timings and latency stats.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchTranscriptResult {
    pub language: String,
    pub language_confidence: Option<f32>,
    pub raw_text: String,
    pub words: Vec<TranscriptWord>,
    pub audio_duration_ms: u64,
    pub inference_ms: u64,
    pub real_time_factor: f32,
}

/// Transcribes mono 16 kHz PCM audio using TinyASR's full-context sliding-window `Transcription`.
#[allow(clippy::too_many_arguments)]
pub fn transcribe_pcm_file<F>(
    runtime: &ModelRuntime,
    manager: &ModelManager,
    pcm_16k: &[f32],
    manual_language: Option<&str>,
    candidate_languages: &[String],
    mode: RecognitionMode,
    threads: usize,
    use_tinypar: bool,
    bias_phrases: &[String],
    cancel_flag: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<BatchTranscriptResult>
where
    F: FnMut(f32, usize),
{
    let t0 = Instant::now();
    let audio_duration_ms = ((pcm_16k.len() as u64) * 1000) / 16_000;

    let (lang, confidence) =
        if let Some(explicit) = manual_language.filter(|s| !s.trim().is_empty()) {
            (explicit.trim().to_string(), None)
        } else {
            let installed = manager.installed_language_codes();
            let mut candidates: Vec<&str> = candidate_languages
                .iter()
                .filter(|c| {
                    installed
                        .iter()
                        .any(|inst| crate::language_id::same_base_or_exact(inst, c))
                })
                .map(String::as_str)
                .collect();
            if candidates.is_empty() {
                candidates = installed.iter().map(String::as_str).collect();
            }
            if candidates.len() == 1 {
                (candidates[0].to_string(), None)
            } else {
                let lid = runtime.load_lid(manager, threads)?;
                if let Some(ref lid_model) = lid {
                    if let Some((det, p)) = lid_model.detect(pcm_16k, &candidates) {
                        (det, Some(p))
                    } else {
                        (
                            candidates.first().copied().unwrap_or("en").to_string(),
                            Some(0.0),
                        )
                    }
                } else {
                    (
                        candidates.first().copied().unwrap_or("en").to_string(),
                        None,
                    )
                }
            }
        };

    let loaded = runtime.load_for_language(manager, &lang, threads, use_tinypar)?;
    let beam = match mode {
        RecognitionMode::Fast => 1,
        RecognitionMode::Accurate => tinyasr::DEFAULT_BEAM,
    };

    let mut tx = Transcription::new(&loaded.models, &lang, beam)
        .map_err(|e| CoreError::SpeechEngine(format!("file transcription init failed: {e}")))?;
    if !bias_phrases.is_empty() {
        let refs: Vec<&str> = bias_phrases.iter().map(String::as_str).collect();
        tx.set_context_phrases(&refs, tinyasr::DEFAULT_CONTEXT_SCORE);
    }

    let total_secs = (pcm_16k.len() as f32 / 16_000.0).max(0.001);
    let mut words = Vec::new();

    for chunk in pcm_16k.chunks(16_000 * 5) {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(CoreError::SpeechEngine(
                "file transcription cancelled".into(),
            ));
        }
        tx.push(chunk);
        while let Some(piece) = tx.next() {
            words.extend(piece.into_iter().map(|w| TranscriptWord {
                text: w.text,
                start: w.start,
                end: w.end,
                join: w.join,
            }));
            on_progress((tx.position() / total_secs).clamp(0.0, 0.99), words.len());
        }
    }

    tx.finish();
    for piece in tx {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(CoreError::SpeechEngine(
                "file transcription cancelled".into(),
            ));
        }
        words.extend(piece.into_iter().map(|w| TranscriptWord {
            text: w.text,
            start: w.start,
            end: w.end,
            join: w.join,
        }));
    }
    on_progress(1.0, words.len());

    let inference_ms = t0.elapsed().as_millis() as u64;
    let real_time_factor = if audio_duration_ms > 0 {
        inference_ms as f32 / audio_duration_ms as f32
    } else {
        0.0
    };
    let raw_text = join_words(&words);

    Ok(BatchTranscriptResult {
        language: lang,
        language_confidence: confidence,
        raw_text,
        words,
        audio_duration_ms,
        inference_ms,
        real_time_factor,
    })
}

/// Formats timestamped words as SubRip (`.srt`) subtitles grouped into readable cues.
#[must_use]
pub fn export_srt(words: &[TranscriptWord]) -> String {
    export_cues(words, true)
}

/// Formats timestamped words as WebVTT (`.vtt`) subtitles.
#[must_use]
pub fn export_vtt(words: &[TranscriptWord]) -> String {
    format!("WEBVTT\n\n{}", export_cues(words, false))
}

fn export_cues(words: &[TranscriptWord], is_srt: bool) -> String {
    if words.is_empty() {
        return String::new();
    }
    let mut cues = Vec::new();
    let mut cur_words: Vec<TranscriptWord> = Vec::new();

    for w in words {
        if w.text.trim().is_empty() {
            continue;
        }
        let gap = cur_words
            .last()
            .is_some_and(|prev| (w.start - prev.end) > 0.85);
        if (cur_words.len() >= 10 || gap) && !cur_words.is_empty() {
            cues.push(std::mem::take(&mut cur_words));
        }
        cur_words.push(w.clone());
        if w.text.ends_with(['.', '?', '!']) && cur_words.len() >= 4 {
            cues.push(std::mem::take(&mut cur_words));
        }
    }
    if !cur_words.is_empty() {
        cues.push(cur_words);
    }

    let mut out = String::new();
    for (idx, cue) in cues.into_iter().enumerate() {
        let start = cue.first().map_or(0.0, |w| w.start);
        let end = cue.last().map_or(start + 0.5, |w| w.end.max(w.start + 0.1));
        let text = join_words(&cue);
        if is_srt {
            out.push_str(&format!(
                "{}\n{} --> {}\n{}\n\n",
                idx + 1,
                format_srt_timestamp(start),
                format_srt_timestamp(end),
                text
            ));
        } else {
            out.push_str(&format!(
                "{} --> {}\n{}\n\n",
                format_vtt_timestamp(start),
                format_vtt_timestamp(end),
                text
            ));
        }
    }
    out
}
