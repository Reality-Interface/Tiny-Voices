//! Speech recognition engine built directly atop `dkaraush/tinyasr` (API v10).
//!
//! Coordinates:
//! - Model pack loading, RAM caching, thread pool sizing, and idle unloading (`runtime`)
//! - Confidence-gated TinyLID spoken language identification (`language_id`)
//! - Live streaming dictation with non-duplicated partial updates and EOU/TinyPar (`live`)
//! - Offline batch file transcription and TXT/SRT/VTT/JSON export (`batch`)

pub mod batch;
pub mod language_id;
pub mod live;
pub mod runtime;

pub use batch::{BatchProgress, BatchTranscriptResult, transcribe_pcm_file};
pub use language_id::{
    LanguageDecision, LanguageDetector, format_srt_timestamp, format_vtt_timestamp,
};
pub use live::{LiveDictationSession, LiveStepUpdate};
pub use runtime::{LoadedModels, ModelRuntime, recommended_threads};
