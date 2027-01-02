//! Core configuration, speech, dictionary, snippet, profile, and IPC payload DTOs.

use serde::{Deserialize, Serialize};

/// Recognition speed vs. accuracy preset controlling TinyASR beam width and CPU load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecognitionMode {
    /// Fast mode: greedy decoding (`beam = 1`) and `low_cpu = true` on live sessions.
    Fast,
    /// Accurate mode: beam width 4 full-context re-decodes and optional second-pass polish.
    #[default]
    Accurate,
}

/// Deterministic post-recognition text formatting mode (no LLMs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessingMode {
    /// Emits TinyASR text as-is without cleanup or replacement rules.
    Raw,
    /// Safe whitespace normalization, duplicate punctuation cleanup, optional filler removal, and spoken punctuation.
    #[default]
    Clean,
    /// Applies `Clean` plus user dictionary replacements, custom regex/literal rules, and developer formatting.
    Custom,
}

/// Behavior when dictation triggers while another application is focused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InsertionBehavior {
    /// Insert finalized text automatically via OS input / clipboard fallback.
    #[default]
    AutoInsert,
    /// Insert finalized sentences progressively as they commit (`Event::Commit`), with strict safety checks.
    LiveInsert,
    /// Hold transcript in the review drawer / widget for inspection before inserting.
    ReviewBeforeInsert,
    /// Copy finalized text to the clipboard without typing or pasting into the target window.
    CopyOnly,
}

/// Activation behavior for the global dictation shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivationMode {
    /// Hold shortcut to speak, release to finalize.
    PushToTalk,
    /// Press once to start, press again (or hit silence timeout in hands-free) to finalize.
    #[default]
    Toggle,
    /// Hands-free session until explicit stop or extended pause.
    HandsFree,
}

/// Application theme preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
    HighContrast,
}

/// Single recognized word emitted by TinyASR with absolute session timestamps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptWord {
    pub text: String,
    pub start: f32,
    pub end: f32,
    /// When `true`, no space precedes this unit (e.g., CJK characters, Khmer syllables, TinyPar newlines).
    pub join: bool,
}

/// Joins TinyASR word units respecting `join` spacing rules into a single UTF-8 string.
#[must_use]
pub fn join_words(words: &[TranscriptWord]) -> String {
    let mut out = String::new();
    for word in words {
        if !out.is_empty() && !word.join && !out.ends_with('\n') && !word.text.starts_with('\n') {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}

/// Live overlay and main window snapshot pushed over typed Tauri events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictationSnapshot {
    pub state: super::DictationState,
    pub detected_language: Option<String>,
    pub language_confidence: Option<f32>,
    pub partial_text: String,
    pub committed_text: String,
    pub processed_text: String,
    pub rms_level: f32,
    pub duration_ms: u64,
    pub target_app_name: Option<String>,
    pub error_message: Option<String>,
    pub real_time_factor: Option<f32>,
    pub latency_ms: Option<u64>,
}

/// Audio input device descriptor exposed to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Persistent application settings stored atomically in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub onboarding_completed: bool,
    pub onboarding_step: u8,
    pub selected_mic_id: Option<String>,
    pub activation_mode: ActivationMode,
    pub recognition_mode: RecognitionMode,
    pub processing_mode: ProcessingMode,
    pub insertion_behavior: InsertionBehavior,
    /// `None` enables TinyLID auto-detection across `favorite_languages`; `Some(code)` forces one language.
    pub manual_language: Option<String>,
    pub last_confident_language: Option<String>,
    pub favorite_languages: Vec<String>,
    pub shortcut_dictate: String,
    pub shortcut_cancel: String,
    pub cpu_threads: u32,
    pub vad_sensitivity: f32,
    pub vad_silence_timeout_ms: u32,
    pub vad_speech_padding_ms: u32,
    pub use_tinypar: bool,
    pub second_pass_on_stop: bool,
    pub remove_fillers: bool,
    pub auto_capitalize: bool,
    pub developer_mode: bool,
    pub command_prefix: String,
    pub preserve_clipboard: bool,
    pub start_at_login: bool,
    pub history_enabled: bool,
    pub history_retention_days: u32,
    pub privacy_mode: bool,
    pub strict_offline_mode: bool,
    pub preload_models: bool,
    pub idle_unload_seconds: u32,
    pub low_memory_mode: bool,
    pub battery_saver_mode: bool,
    pub audio_cues_enabled: bool,
    pub reduced_motion: bool,
    pub theme: ThemeMode,
    pub transcript_font_size: u8,
    #[serde(default = "default_ui_locale")]
    pub ui_locale: String,
    #[serde(default = "default_ui_scale_percent")]
    pub ui_scale_percent: u16,
    #[serde(default)]
    pub local_api_enabled: bool,
    #[serde(default = "default_local_api_port")]
    pub local_api_port: u16,
    #[serde(default)]
    pub local_api_token: String,
}

fn default_ui_locale() -> String {
    "en".to_string()
}

const fn default_ui_scale_percent() -> u16 {
    115
}

const fn default_local_api_port() -> u16 {
    48215
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            onboarding_step: 0,
            selected_mic_id: None,
            activation_mode: ActivationMode::Toggle,
            recognition_mode: RecognitionMode::Accurate,
            processing_mode: ProcessingMode::Clean,
            insertion_behavior: InsertionBehavior::AutoInsert,
            manual_language: None,
            last_confident_language: Some("en".to_string()),
            favorite_languages: vec!["en".to_string()],
            shortcut_dictate: "CmdOrCtrl+Shift+Space".to_string(),
            shortcut_cancel: "Escape".to_string(),
            cpu_threads: 0, // 0 = auto detect physical/fast cores
            vad_sensitivity: 0.5,
            vad_silence_timeout_ms: 1600,
            vad_speech_padding_ms: 240,
            use_tinypar: true,
            second_pass_on_stop: true,
            remove_fillers: false,
            auto_capitalize: true,
            developer_mode: false,
            command_prefix: "command".to_string(),
            preserve_clipboard: true,
            start_at_login: false,
            history_enabled: false,
            history_retention_days: 30,
            privacy_mode: false,
            strict_offline_mode: false,
            preload_models: false,
            idle_unload_seconds: 120,
            low_memory_mode: false,
            battery_saver_mode: false,
            audio_cues_enabled: true,
            reduced_motion: false,
            theme: ThemeMode::System,
            transcript_font_size: 18,
            ui_locale: default_ui_locale(),
            ui_scale_percent: default_ui_scale_percent(),
            local_api_enabled: false,
            local_api_port: default_local_api_port(),
            local_api_token: String::new(),
        }
    }
}

/// Custom personal dictionary term supporting biasing and/or deterministic replacement.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictionaryEntry {
    pub id: i64,
    pub phrase: String,
    pub replacement: String,
    pub language_code: Option<String>,
    pub case_sensitive: bool,
    pub enable_context_biasing: bool,
    pub enable_post_replace: bool,
    pub notes: String,
}

/// Reusable voice-triggered expansion template (safe text/placeholders only).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceSnippet {
    pub id: i64,
    pub trigger: String,
    pub expansion: String,
    pub requires_command_prefix: bool,
    pub enabled: bool,
    pub description: String,
}

/// Application category for per-app dictation profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileCategory {
    #[default]
    Custom,
    Email,
    Messaging,
    CodeEditor,
    Browser,
    Documents,
}

/// Per-application formatting and language overrides matched by bundle ID or process name.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppProfile {
    pub id: i64,
    pub name: String,
    pub category: ProfileCategory,
    /// Process executable name on Windows (e.g. `Code.exe`) or bundle ID on macOS (e.g. `com.microsoft.VSCode`).
    pub app_identifier: String,
    pub language_override: Option<String>,
    pub processing_mode: Option<ProcessingMode>,
    pub insertion_behavior: Option<InsertionBehavior>,
    pub developer_mode: Option<bool>,
    pub excluded: bool,
}

/// Stored dictation or studio transcript entry (persisted only when history is enabled and privacy mode is off).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptRecord {
    pub id: String,
    pub created_at: String,
    pub source: String, // "dictation" | "file"
    pub language: String,
    pub raw_text: String,
    pub processed_text: String,
    pub words: Vec<TranscriptWord>,
    pub duration_ms: u64,
    pub latency_ms: u64,
    pub real_time_factor: f32,
    pub target_app: Option<String>,
    pub audio_path: Option<String>,
}

/// Foreground window identity captured before and verified at text insertion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForegroundContext {
    pub app_identifier: String,
    pub app_name: String,
    pub window_title: String,
    pub process_id: u32,
    pub is_elevated: bool,
    pub is_protected_field: bool,
}

/// Native OS permission state reported to onboarding and settings diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionStatus {
    pub microphone: String,    // "granted" | "denied" | "prompt" | "unknown"
    pub accessibility: String, // "granted" | "denied" | "not_required"
    pub platform: String,
    pub arch: String,
    pub os_version: String,
}
