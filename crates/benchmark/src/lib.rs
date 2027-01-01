//! Reproducible speech recognition benchmark harness measuring load latency,
//! inference time, real-time factor (RTF), Word Error Rate (WER), and Character Error Rate (CER).

pub mod metrics;

use audio_engine::decode_audio_file;
use model_manager::ModelManager;
use serde::{Deserialize, Serialize};
use speech_engine::{ModelRuntime, transcribe_pcm_file};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use tiny_voices_core::{RecognitionMode, Result};

pub use metrics::{ErrorRates, compute_error_rates};

/// Benchmark report emitted by [`benchmark_audio_file`] and [`benchmark_synthetic`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkReport {
    pub language: String,
    pub mode: RecognitionMode,
    pub threads: usize,
    pub model_load_ms: u64,
    pub inference_ms: u64,
    pub audio_duration_ms: u64,
    pub real_time_factor: f32,
    pub transcript: String,
    pub wer: Option<f32>,
    pub cer: Option<f32>,
}

/// Benchmarks real audio file decoding, model loading, and full-context TinyASR transcription.
pub fn benchmark_audio_file(
    app_data_dir: &Path,
    audio_path: &Path,
    lang: &str,
    reference_text: Option<&str>,
    mode: RecognitionMode,
    threads: usize,
) -> Result<BenchmarkReport> {
    let manager = ModelManager::new(app_data_dir)?;
    let runtime = ModelRuntime::new();
    let decoded = decode_audio_file(audio_path)?;

    let t_load = Instant::now();
    let _ = runtime.load_for_language(&manager, lang, threads, false)?;
    let model_load_ms = t_load.elapsed().as_millis() as u64;

    let cancel = Arc::new(AtomicBool::new(false));
    let res = transcribe_pcm_file(
        &runtime,
        &manager,
        &decoded.samples_16khz,
        Some(lang),
        &[],
        mode,
        threads,
        false,
        &[],
        cancel,
        |_, _| {},
    )?;

    let rates = reference_text.map(|r| compute_error_rates(r, &res.raw_text));

    Ok(BenchmarkReport {
        language: res.language,
        mode,
        threads,
        model_load_ms,
        inference_ms: res.inference_ms,
        audio_duration_ms: res.audio_duration_ms,
        real_time_factor: res.real_time_factor,
        transcript: res.raw_text,
        wer: rates.as_ref().map(|r| r.wer),
        cer: rates.as_ref().map(|r| r.cer),
    })
}

/// Benchmarks local model loading + 3-second quiet-buffer latency directly from Settings diagnostics.
pub fn benchmark_diagnostic_load(
    manager: &ModelManager,
    runtime: &ModelRuntime,
    lang: &str,
    threads: usize,
) -> Result<BenchmarkReport> {
    runtime.unload_all();
    let t_load = Instant::now();
    let _ = runtime.load_for_language(manager, lang, threads, true)?;
    let model_load_ms = t_load.elapsed().as_millis() as u64;

    let pcm = vec![0.0f32; 16_000 * 3];
    let cancel = Arc::new(AtomicBool::new(false));
    let res = transcribe_pcm_file(
        runtime,
        manager,
        &pcm,
        Some(lang),
        &[],
        RecognitionMode::Accurate,
        threads,
        true,
        &[],
        cancel,
        |_, _| {},
    )?;

    Ok(BenchmarkReport {
        language: res.language,
        mode: RecognitionMode::Accurate,
        threads,
        model_load_ms,
        inference_ms: res.inference_ms,
        audio_duration_ms: res.audio_duration_ms,
        real_time_factor: res.real_time_factor,
        transcript: res.raw_text,
        wer: None,
        cer: None,
    })
}
