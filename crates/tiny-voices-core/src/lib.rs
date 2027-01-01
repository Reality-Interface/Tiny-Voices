//! Shared domain models, dictation state machine, error types, and configuration contracts
//! for **Tiny Voices**.
//!
//! All workspace crates depend on `tiny-voices-core` so that IPC DTOs, processing modes,
//! language metadata, and state transitions remain strongly typed and strictly consistent
//! between the backend engine and the Svelte UI.

pub mod error;
pub mod state;
pub mod types;

pub use error::{CoreError, Result};
pub use state::{DictationState, DictationTransition};
pub use types::*;
