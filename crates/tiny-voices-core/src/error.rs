//! Shared error definitions across Tiny Voices crates.

use thiserror::Error;

/// Top-level error enum returned across workspace subsystems and mapped cleanly to IPC responses.
#[derive(Debug, Error)]
pub enum CoreError {
    /// No active or compatible microphone device was found or opened.
    #[error("microphone unavailable: {0}")]
    AudioDevice(String),

    /// An upstream TinyASR, TinyLID, Silero VAD, or TinyPar runtime failure.
    #[error("speech engine error: {0}")]
    SpeechEngine(String),

    /// Missing, corrupted, incompatible, or unverified model artifact.
    #[error("model error: {0}")]
    Model(String),

    /// SQLite persistence or migration failure.
    #[error("storage error: {0}")]
    Storage(String),

    /// Native OS permission missing, protected field detected, or insertion rejected.
    #[error("platform integration error: {0}")]
    Platform(String),

    /// Network disabled (strict offline mode) or HTTPS transfer failure.
    #[error("network error: {0}")]
    Network(String),

    /// Invalid user setting, shortcut syntax, or transition request.
    #[error("invalid configuration or state: {0}")]
    InvalidInput(String),
}

/// Convenience result alias for Tiny Voices subsystems.
pub type Result<T> = std::result::Result<T, CoreError>;
