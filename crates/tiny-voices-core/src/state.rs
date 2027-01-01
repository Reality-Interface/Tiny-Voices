//! Explicit finite state machine governing the live dictation lifecycle.

use serde::{Deserialize, Serialize};

/// Discrete recording and overlay states shared across the backend coordinator, system tray,
/// and compact 240×52 floating recording widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DictationState {
    /// Engine is idle; microphone hardware is closed and the floating overlay is hidden.
    Idle,
    /// Loading TinyASR / Silero VAD / TinyLID packs into RAM before capturing.
    LoadingModel,
    /// Microphone stream is active; awaiting speech onset.
    Listening,
    /// Silero VAD detected active speech; streaming partials are updating.
    SpeechDetected,
    /// Capture stopped; finalizing trailing frames, optional second-pass polish, and text rules.
    Processing,
    /// Transcript is ready for user review or manual copy (e.g. review mode or focus changed).
    ReadyToInsert,
    /// Finalized text was safely inserted or copied cleanly.
    Completed,
    /// Session encountered a recoverable error (microphone unplugged, missing model, etc.).
    Error,
}

impl DictationState {
    /// Returns `true` when the microphone hardware or active recognition pipeline is engaged.
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(
            self,
            Self::LoadingModel | Self::Listening | Self::SpeechDetected | Self::Processing
        )
    }

    /// Returns `true` when the floating overlay widget should be visible on screen.
    #[must_use]
    pub const fn shows_overlay(self) -> bool {
        !matches!(self, Self::Idle)
    }

    /// Validates whether transitioning from `self` to `next` is legal in the dictation lifecycle.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        use DictationState::{
            Completed, Error, Idle, Listening, LoadingModel, Processing, ReadyToInsert,
            SpeechDetected,
        };
        match (self, next) {
            (a, b) if a as u8 == b as u8 => true,
            (Idle, LoadingModel | Listening | Error) => true,
            (LoadingModel, Listening | Idle | Error) => true,
            (Listening, SpeechDetected | Processing | Idle | Error) => true,
            (SpeechDetected, Listening | Processing | Idle | Error) => true,
            (Processing, ReadyToInsert | Completed | Idle | Error) => true,
            (ReadyToInsert, Completed | Idle | Error | LoadingModel | Listening) => true,
            (Completed | Error, Idle | LoadingModel | Listening) => true,
            _ => false,
        }
    }
}

/// Recorded transition result including previous and new states for diagnostics and event emission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictationTransition {
    pub from: DictationState,
    pub to: DictationState,
}

impl DictationState {
    /// Attempts a checked state transition, returning an error string if invalid.
    pub fn transition(&mut self, next: Self) -> Result<DictationTransition, String> {
        if !self.can_transition_to(next) {
            return Err(format!(
                "invalid dictation state transition: {:?} -> {:?}",
                self, next
            ));
        }
        let prev = *self;
        *self = next;
        Ok(DictationTransition {
            from: prev,
            to: next,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DictationState;

    #[test]
    fn validates_happy_path_and_blocks_impossible_jumps() {
        let mut s = DictationState::Idle;
        assert!(!s.shows_overlay());
        assert!(s.transition(DictationState::LoadingModel).is_ok());
        assert!(s.is_active());
        assert!(s.transition(DictationState::Listening).is_ok());
        assert!(s.transition(DictationState::SpeechDetected).is_ok());
        assert!(s.transition(DictationState::Processing).is_ok());
        assert!(s.transition(DictationState::Completed).is_ok());
        assert!(!s.is_active());
        assert!(s.transition(DictationState::Idle).is_ok());
        assert!(!s.shows_overlay());
        assert!(
            DictationState::Idle
                .transition(DictationState::Processing)
                .is_err()
        );
    }
}
