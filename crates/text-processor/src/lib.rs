//! Deterministic, non-LLM text processing pipeline for Tiny Voices.
//!
//! Transformations run sequentially without rewriting intent or calling language models:
//! 1. Unicode NFC normalization & whitespace cleanup
//! 2. Spoken correction markers (`scratch that`)
//! 3. Optional isolated filler-word removal
//! 4. Spoken punctuation, newlines, paragraphs, and bullet/numbered list commands
//! 5. Optional developer formatting (casing commands, programming symbols, paths)
//! 6. Personal dictionary replacements & voice snippet expansion
//! 7. Duplicate punctuation cleanup & sentence capitalization

pub mod commands;
pub mod developer;
pub mod dictionary;
pub mod normalize;
pub mod snippets;

use std::collections::HashMap;
use tiny_voices_core::{DictionaryEntry, ProcessingMode, VoiceSnippet};
use unicode_normalization::UnicodeNormalization;

/// Configuration bundle driving deterministic text processing for one utterance or session.
#[derive(Debug, Clone)]
pub struct ProcessorConfig {
    pub mode: ProcessingMode,
    pub language: String,
    pub remove_fillers: bool,
    pub auto_capitalize: bool,
    pub developer_mode: bool,
    pub command_prefix: String,
    pub dictionary: Vec<DictionaryEntry>,
    pub snippets: Vec<VoiceSnippet>,
    pub template_vars: HashMap<String, String>,
}

impl Default for ProcessorConfig {
    fn default() -> Self {
        Self {
            mode: ProcessingMode::Clean,
            language: "en".to_string(),
            remove_fillers: false,
            auto_capitalize: true,
            developer_mode: false,
            command_prefix: "command".to_string(),
            dictionary: Vec::new(),
            snippets: Vec::new(),
            template_vars: HashMap::new(),
        }
    }
}

/// Action detected when the user speaks a non-textual voice control command (e.g. `undo dictation`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceAction {
    None,
    UndoLastInsertion,
}

/// Output produced by [`TextProcessor::process`], retaining original raw speech text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessedOutput {
    pub raw_text: String,
    pub processed_text: String,
    pub action: VoiceAction,
    pub matched_snippet: Option<String>,
}

/// Stateless deterministic transcript processor.
pub struct TextProcessor;

impl TextProcessor {
    /// Runs the configured pipeline on `raw_input`, returning both raw and processed strings.
    #[must_use]
    pub fn process(raw_input: &str, cfg: &ProcessorConfig) -> ProcessedOutput {
        let raw_nfc: String = raw_input.nfc().collect();
        if cfg.mode == ProcessingMode::Raw {
            return ProcessedOutput {
                raw_text: raw_nfc.clone(),
                processed_text: raw_nfc,
                action: VoiceAction::None,
                matched_snippet: None,
            };
        }

        if snippets::is_undo_command(&raw_nfc, &cfg.command_prefix) {
            return ProcessedOutput {
                raw_text: raw_nfc,
                processed_text: String::new(),
                action: VoiceAction::UndoLastInsertion,
                matched_snippet: None,
            };
        }

        let mut text = normalize::normalize_whitespace(&raw_nfc);
        text = commands::apply_scratch_markers(&text);

        if cfg.remove_fillers {
            text = commands::strip_isolated_fillers(&text);
        }

        text = commands::apply_spoken_formatting(&text);

        if cfg.developer_mode {
            text = developer::apply_developer_formatting(&text);
        }

        if cfg.mode == ProcessingMode::Custom {
            text = dictionary::apply_replacements(&text, &cfg.dictionary, &cfg.language);
        }

        let (expanded, snippet_name) = snippets::expand_snippets(
            &text,
            &cfg.snippets,
            &cfg.command_prefix,
            &cfg.template_vars,
        );
        text = expanded;

        if snippet_name.is_none() {
            text = normalize::clean_punctuation(&text);
            if cfg.auto_capitalize {
                text = normalize::capitalize_sentences(&text);
            }
            text = normalize::normalize_whitespace_preserve_newlines(&text);
        }

        ProcessedOutput {
            raw_text: raw_nfc,
            processed_text: text,
            action: VoiceAction::None,
            matched_snippet: snippet_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_mode_preserves_input_verbatim() {
        let cfg = ProcessorConfig {
            mode: ProcessingMode::Raw,
            ..Default::default()
        };
        let out = TextProcessor::process("um hello comma world", &cfg);
        assert_eq!(out.processed_text, "um hello comma world");
    }

    #[test]
    fn clean_mode_handles_punctuation_and_scratch_that() {
        let cfg = ProcessorConfig {
            mode: ProcessingMode::Clean,
            remove_fillers: true,
            ..Default::default()
        };
        let out = TextProcessor::process(
            "um let us meet at five scratch that at six comma please new paragraph thanks",
            &cfg,
        );
        assert_eq!(out.processed_text, "Let us meet at six, please\n\nThanks");
    }

    #[test]
    fn supports_unicode_scripts_without_corruption() {
        let cfg = ProcessorConfig::default();
        let out = TextProcessor::process("привет  мир,,   как дела?", &cfg);
        assert_eq!(out.processed_text, "Привет мир, как дела?");
    }
}
