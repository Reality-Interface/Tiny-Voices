//! Lock-free bounded microphone capture session backed by CPAL and `ringbuf`.
//!
//! No heap allocations, locks, disk I/O, or speech inference occur inside the real-time
//! audio thread callback. Dropping [`CaptureHandle`] immediately closes and releases the hardware stream.

use crate::devices::find_input_device;
use crate::resample::{StreamingResampler, downmix_interleaved_to_mono};
use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, Stream, StreamConfig};
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::{HeapCons, HeapProd, HeapRb};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tiny_voices_core::{CoreError, Result};

/// Summary metrics for one drained 16 kHz capture batch.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioChunkStats {
    pub rms: f32,
    pub peak: f32,
    pub clipped: bool,
}

/// Active capture handle; dropping it halts capture and releases OS microphone resources.
pub struct CaptureHandle {
    _stream: Stream,
    consumer: HeapCons<f32>,
    resampler: StreamingResampler,
    channels: usize,
    scratch_interleaved: Vec<f32>,
    scratch_mono: Vec<f32>,
    disconnected: Arc<AtomicBool>,
    pub device_name: String,
    pub sample_rate: u32,
}

/// Factory struct for opening a real-time microphone capture stream.
pub struct CaptureSession;

impl CaptureSession {
    /// Opens the selected (or default) microphone and starts streaming into a bounded 16-second ring buffer.
    pub fn start(device_id: Option<&str>) -> Result<CaptureHandle> {
        let device = find_input_device(device_id)?;
        let device_name = device.name().unwrap_or_else(|_| "Microphone".into());
        let supported = device.default_input_config().map_err(|e| {
            CoreError::AudioDevice(format!("cannot read config for '{device_name}': {e}"))
        })?;

        let sample_rate = supported.sample_rate().0;
        let channels = supported.channels() as usize;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();

        // Bounded SPSC ring buffer holding ~16 seconds of raw interleaved samples to tolerate mid-session model loads cleanly.
        let capacity = (sample_rate as usize) * channels.max(1) * 16;
        let rb = HeapRb::<f32>::new(capacity.max(8192));
        let (producer, consumer) = rb.split();

        let disconnected = Arc::new(AtomicBool::new(false));
        let err_flag = Arc::clone(&disconnected);
        let err_cb = move |err: cpal::StreamError| {
            tracing::warn!("microphone stream error: {err}");
            err_flag.store(true, Ordering::Release);
        };

        let stream = match sample_format {
            SampleFormat::F32 => build_typed_stream::<f32>(&device, &config, producer, err_cb)?,
            SampleFormat::I16 => build_typed_stream::<i16>(&device, &config, producer, err_cb)?,
            SampleFormat::U16 => build_typed_stream::<u16>(&device, &config, producer, err_cb)?,
            SampleFormat::I32 => build_typed_stream::<i32>(&device, &config, producer, err_cb)?,
            other => {
                return Err(CoreError::AudioDevice(format!(
                    "unsupported sample format {other:?}"
                )));
            }
        };

        stream.play().map_err(|e| {
            CoreError::AudioDevice(format!("failed to start microphone stream: {e}"))
        })?;

        Ok(CaptureHandle {
            _stream: stream,
            consumer,
            resampler: StreamingResampler::new(sample_rate)?,
            channels,
            scratch_interleaved: Vec::with_capacity(4096),
            scratch_mono: Vec::with_capacity(2048),
            disconnected,
            device_name,
            sample_rate,
        })
    }
}

fn build_typed_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    mut producer: HeapProd<f32>,
    err_cb: impl FnMut(cpal::StreamError) + Send + 'static,
) -> Result<Stream>
where
    T: cpal::Sample + cpal::SizedSample,
    f32: FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                // Zero allocations inside real-time audio callback; drop oldest tail only if consumer stalls.
                for &sample in data {
                    let v: f32 = sample.to_sample();
                    let _ = producer.try_push(v);
                }
            },
            err_cb,
            None,
        )
        .map_err(|e| CoreError::AudioDevice(format!("failed to open input stream: {e}")))
}

impl CaptureHandle {
    /// Returns `true` if CPAL signaled device disconnection or stream error.
    #[must_use]
    pub fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }

    /// Drains newly captured audio from the ring buffer, downmixes to mono, and resamples to 16 kHz.
    pub fn drain_16khz(&mut self) -> Result<(Vec<f32>, AudioChunkStats)> {
        self.scratch_interleaved.clear();
        while let Some(s) = self.consumer.try_pop() {
            self.scratch_interleaved.push(s);
            if self.scratch_interleaved.len() >= 65_536 {
                break;
            }
        }
        // Align to whole interleaved frames.
        let rem = self.scratch_interleaved.len() % self.channels.max(1);
        if rem != 0 {
            let keep = self.scratch_interleaved.len() - rem;
            self.scratch_interleaved.truncate(keep);
        }
        if self.scratch_interleaved.is_empty() {
            return Ok((Vec::new(), AudioChunkStats::default()));
        }

        downmix_interleaved_to_mono(
            &self.scratch_interleaved,
            self.channels,
            &mut self.scratch_mono,
        );
        let stats = compute_stats(&self.scratch_mono);
        let out_16k = self.resampler.push(&self.scratch_mono)?;
        Ok((out_16k, stats))
    }

    /// Drains remaining audio and flushes the resampler tail when stopping dictation.
    pub fn finish_16khz(&mut self) -> Result<Vec<f32>> {
        let (mut tail, _) = self.drain_16khz()?;
        tail.extend(self.resampler.flush()?);
        Ok(tail)
    }
}

/// Computes normalized RMS, peak, and clipping signal over mono samples.
#[must_use]
pub fn compute_stats(samples: &[f32]) -> AudioChunkStats {
    if samples.is_empty() {
        return AudioChunkStats::default();
    }
    let mut sq_sum = 0.0f64;
    let mut peak = 0.0f32;
    let mut clipped = false;
    for &s in samples {
        let abs = s.abs();
        if abs > peak {
            peak = abs;
        }
        if abs >= 0.995 {
            clipped = true;
        }
        sq_sum += (s as f64) * (s as f64);
    }
    let rms = ((sq_sum / samples.len() as f64).sqrt() as f32).clamp(0.0, 1.0);
    AudioChunkStats { rms, peak, clipped }
}
