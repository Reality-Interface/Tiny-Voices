//! Mono downmixing and streaming/batch resampling to TinyASR's 16 kHz mono `f32` format.

use crate::TARGET_SAMPLE_RATE;
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use tiny_voices_core::{CoreError, Result};

/// Downmixes interleaved multi-channel PCM samples into mono `f32` in `[-1.0, 1.0]`.
pub fn downmix_interleaved_to_mono(interleaved: &[f32], channels: usize, out: &mut Vec<f32>) {
    out.clear();
    if channels <= 1 {
        out.extend(interleaved.iter().map(|&s| s.clamp(-1.0, 1.0)));
        return;
    }
    let inv = 1.0 / channels as f32;
    out.reserve(interleaved.len() / channels);
    for frame in interleaved.chunks_exact(channels) {
        let sum: f32 = frame.iter().sum();
        out.push((sum * inv).clamp(-1.0, 1.0));
    }
}

/// Streaming mono resampler converting arbitrary hardware sample rates into 16 kHz `f32` frames.
pub struct StreamingResampler {
    source_rate: u32,
    inner: Option<SincFixedIn<f32>>,
    pending: Vec<f32>,
    chunk_size: usize,
}

impl StreamingResampler {
    /// Creates a new resampler from `source_rate` Hz to [`TARGET_SAMPLE_RATE`] (16 kHz).
    pub fn new(source_rate: u32) -> Result<Self> {
        if source_rate == 0 {
            return Err(CoreError::AudioDevice("invalid sample rate 0 Hz".into()));
        }
        if source_rate == TARGET_SAMPLE_RATE {
            return Ok(Self {
                source_rate,
                inner: None,
                pending: Vec::new(),
                chunk_size: 1024,
            });
        }

        let ratio = TARGET_SAMPLE_RATE as f64 / source_rate as f64;
        let chunk_size = (source_rate as usize / 25).max(256); // ~40 ms input chunk
        let params = SincInterpolationParameters {
            sinc_len: 64,
            f_cutoff: 0.92,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 128,
            window: WindowFunction::BlackmanHarris2,
        };
        let resampler = SincFixedIn::<f32>::new(ratio, 1.1, params, chunk_size, 1)
            .map_err(|e| CoreError::AudioDevice(format!("failed to create resampler: {e}")))?;

        Ok(Self {
            source_rate,
            inner: Some(resampler),
            pending: Vec::with_capacity(chunk_size * 2),
            chunk_size,
        })
    }

    /// Returns the hardware sample rate this resampler accepts.
    #[must_use]
    pub const fn source_rate(&self) -> u32 {
        self.source_rate
    }

    /// Feeds mono samples at `source_rate` and returns resampled 16 kHz samples.
    pub fn push(&mut self, mono_samples: &[f32]) -> Result<Vec<f32>> {
        let Some(ref mut inner) = self.inner else {
            return Ok(mono_samples.to_vec());
        };
        self.pending.extend_from_slice(mono_samples);
        let mut output = Vec::new();

        while self.pending.len() >= self.chunk_size {
            let block: Vec<f32> = self.pending.drain(..self.chunk_size).collect();
            let res = inner
                .process(&[&block], None)
                .map_err(|e| CoreError::AudioDevice(format!("resampling error: {e}")))?;
            if let Some(ch0) = res.first() {
                output.extend(ch0.iter().map(|&s| s.clamp(-1.0, 1.0)));
            }
        }
        Ok(output)
    }

    /// Flushes remaining buffered tail samples by zero-padding to one input chunk.
    pub fn flush(&mut self) -> Result<Vec<f32>> {
        let Some(ref mut inner) = self.inner else {
            return Ok(std::mem::take(&mut self.pending));
        };
        if self.pending.is_empty() {
            return Ok(Vec::new());
        }
        let valid_ratio = self.pending.len() as f64 / self.chunk_size as f64;
        self.pending.resize(self.chunk_size, 0.0);
        let block = std::mem::take(&mut self.pending);
        let res = inner
            .process(&[&block], None)
            .map_err(|e| CoreError::AudioDevice(format!("resampler flush error: {e}")))?;
        let mut out = res.into_iter().next().unwrap_or_default();
        let keep = ((out.len() as f64 * valid_ratio).ceil() as usize).min(out.len());
        out.truncate(keep);
        for s in &mut out {
            *s = s.clamp(-1.0, 1.0);
        }
        Ok(out)
    }
}

/// Convenience helper for resampling a full mono clip in one batch (used by file decoding).
pub fn resample_mono_batch(mono_samples: &[f32], source_rate: u32) -> Result<Vec<f32>> {
    if source_rate == TARGET_SAMPLE_RATE || mono_samples.is_empty() {
        return Ok(mono_samples.to_vec());
    }
    let mut resampler = StreamingResampler::new(source_rate)?;
    let mut out = resampler.push(mono_samples)?;
    out.extend(resampler.flush()?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_48khz_sine_to_16khz_with_expected_length() {
        let input: Vec<f32> = (0..48_000)
            .map(|i| (i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 48_000.0).sin() * 0.5)
            .collect();
        let out = resample_mono_batch(&input, 48_000).unwrap();
        assert!((out.len() as i64 - 16_000).abs() < 400, "len={}", out.len());
    }

    #[test]
    fn downmixes_stereo_cleanly() {
        let mut mono = Vec::new();
        downmix_interleaved_to_mono(&[0.5, -0.5, 0.8, 0.4], 2, &mut mono);
        assert_eq!(mono.len(), 2);
        assert!(mono[0].abs() < 1e-6);
        assert!((mono[1] - 0.6).abs() < 1e-6);
    }
}
