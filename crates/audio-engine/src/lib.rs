//! Native microphone capture, lock-free ring buffering, streaming 16 kHz resampling,
//! pure-Rust audio file decoding, and lightweight acoustic status cues for Tiny Voices.
//!
//! All real-time CPAL audio callbacks avoid heap allocations, disk I/O, locks, and inference.

pub mod capture;
pub mod cues;
pub mod decode;
pub mod devices;
pub mod resample;

/// Required sample rate for TinyASR, TinyLID, and Silero VAD (`16_000 Hz`, mono `f32` in `[-1, 1]`).
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

pub use capture::{AudioChunkStats, CaptureHandle, CaptureSession};
pub use cues::{CueKind, play_cue_async};
pub use decode::{DecodedAudio, decode_audio_file, read_audio_duration_ms};
pub use devices::{find_input_device, list_input_devices};
pub use resample::{StreamingResampler, downmix_interleaved_to_mono, resample_mono_batch};
