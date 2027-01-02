//! Spoken language identification via TinyLID following upstream `INTEGRATION.md` thresholds.
//!
//! TinyASR takes exactly one language code per session. When auto-detection is active:
//! - Candidates are strictly limited to languages the user enabled/downloaded.
//! - Cumulative audio is re-checked at 1 s, 2 s, 5 s, 10 s, and 20 s of speech.
//! - Confidence gates follow upstream recommendations: 0.85 (1s), 0.75 (2s), 0.60 (>=5s), 0.40 (finish).

use tinyasr::lid::Model as LidModel;

/// Minimum speech seconds required for each progressive TinyLID re-check.
const CHECKPOINT_SECONDS: &[f32] = &[1.0, 2.0, 5.0, 10.0, 20.0];

/// Decision returned by [`LanguageDetector::evaluate`].
#[derive(Debug, Clone)]
pub struct LanguageDecision {
    pub language: String,
    pub confidence: f32,
    pub confident_enough_to_remember: bool,
    pub changed_from_active: bool,
}

/// Progressive spoken-language detector state for one live recording session.
pub struct LanguageDetector {
    candidates: Vec<String>,
    fallback: String,
    active_language: String,
    last_confidence: f32,
    next_checkpoint_idx: usize,
    locked_manual: bool,
}

impl LanguageDetector {
    /// Initializes a language detector from user favorites, installed codes, and optional manual override.
    #[must_use]
    pub fn new(
        manual_override: Option<&str>,
        favorites: &[String],
        installed_codes: &[String],
        last_confident: Option<&str>,
    ) -> Self {
        if let Some(manual) = manual_override.map(str::trim).filter(|s| !s.is_empty()) {
            return Self {
                candidates: vec![manual.to_string()],
                fallback: manual.to_string(),
                active_language: manual.to_string(),
                last_confidence: 1.0,
                next_checkpoint_idx: CHECKPOINT_SECONDS.len(),
                locked_manual: true,
            };
        }

        // Collect unique candidate codes restricted to installed/favorite languages (never expand silently).
        let candidates = build_candidate_list(favorites, installed_codes);

        let fallback = last_confident
            .filter(|lc| candidates.iter().any(|c| c.eq_ignore_ascii_case(lc)))
            .map_or_else(|| candidates[0].clone(), str::to_string);

        Self {
            active_language: fallback.clone(),
            fallback,
            candidates,
            last_confidence: 0.0,
            next_checkpoint_idx: 0,
            locked_manual: false,
        }
    }

    /// Returns the currently active recognition language code.
    #[must_use]
    pub fn active_language(&self) -> &str {
        &self.active_language
    }

    /// Returns the latest TinyLID probability score (`0.0..=1.0`), if checked.
    #[must_use]
    pub const fn last_confidence(&self) -> f32 {
        self.last_confidence
    }

    /// Locks the active language explicitly (e.g., manual popup/dropdown switch during a session).
    pub fn set_manual_language(&mut self, lang: &str) {
        let trimmed = lang.trim();
        if trimmed.is_empty() {
            return;
        }
        self.active_language = trimmed.to_string();
        self.fallback = trimmed.to_string();
        self.last_confidence = 1.0;
        self.next_checkpoint_idx = CHECKPOINT_SECONDS.len();
        self.locked_manual = true;
    }

    /// Re-enables progressive TinyLID auto-detection mid-session across favorite/installed languages.
    pub fn unlock_auto(&mut self, favorites: &[String], installed_codes: &[String]) {
        self.candidates = build_candidate_list(favorites, installed_codes);
        if self.candidates.is_empty() {
            self.candidates.push(self.active_language.clone());
        }
        self.fallback = self.active_language.clone();
        self.last_confidence = 0.0;
        self.next_checkpoint_idx = 0;
        self.locked_manual = false;
    }

    /// Evaluates progressive checkpoints during live recording when enough speech has accumulated.
    pub fn maybe_check_live(
        &mut self,
        lid: Option<&LidModel>,
        buffered_audio_16khz: &[f32],
    ) -> Option<LanguageDecision> {
        if self.locked_manual || self.candidates.len() <= 1 {
            return None;
        }
        let lid = lid?;
        let threshold_secs = *CHECKPOINT_SECONDS.get(self.next_checkpoint_idx)?;

        // Measure actual speech duration via Silero VAD when attached to TinyLID.
        let speech_samples = lid
            .speech(buffered_audio_16khz)
            .map_or(buffered_audio_16khz.len(), |s| s.len());
        let speech_secs = speech_samples as f32 / 16_000.0;
        if speech_secs < threshold_secs {
            return None;
        }
        self.next_checkpoint_idx += 1;

        let refs: Vec<&str> = self.candidates.iter().map(String::as_str).collect();
        let (detected, prob) = lid.detect(buffered_audio_16khz, &refs)?;
        self.last_confidence = prob;

        let required_prob = min_probability_for_speech(speech_secs);
        if prob >= required_prob {
            let changed = !detected.eq_ignore_ascii_case(&self.active_language);
            self.active_language = detected.clone();
            return Some(LanguageDecision {
                language: detected,
                confidence: prob,
                confident_enough_to_remember: true,
                changed_from_active: changed,
            });
        }
        None
    }

    /// Final check executed when a recording stops if no high-confidence switch occurred yet.
    pub fn finalize(
        &mut self,
        lid: Option<&LidModel>,
        buffered_audio_16khz: &[f32],
    ) -> LanguageDecision {
        if self.locked_manual || self.candidates.len() <= 1 {
            return LanguageDecision {
                language: self.active_language.clone(),
                confidence: 1.0,
                confident_enough_to_remember: self.locked_manual,
                changed_from_active: false,
            };
        }

        if let Some(lid) = lid {
            let refs: Vec<&str> = self.candidates.iter().map(String::as_str).collect();
            if let Some((detected, prob)) = lid.detect(buffered_audio_16khz, &refs) {
                self.last_confidence = prob;
                if prob >= 0.40 {
                    let changed = !detected.eq_ignore_ascii_case(&self.active_language);
                    self.active_language = detected.clone();
                    return LanguageDecision {
                        language: detected,
                        confidence: prob,
                        confident_enough_to_remember: prob >= 0.60,
                        changed_from_active: changed,
                    };
                }
            }
        }

        let changed = !self.fallback.eq_ignore_ascii_case(&self.active_language);
        self.active_language = self.fallback.clone();
        LanguageDecision {
            language: self.fallback.clone(),
            confidence: self.last_confidence,
            confident_enough_to_remember: false,
            changed_from_active: changed,
        }
    }
}

/// Upstream confidence threshold curve from TinyASR `INTEGRATION.md`.
#[must_use]
pub fn min_probability_for_speech(speech_secs: f32) -> f32 {
    if speech_secs < 2.0 {
        0.85
    } else if speech_secs < 5.0 {
        0.75
    } else {
        0.60
    }
}

/// Matches two language codes ignoring case, separators, or script variant differences.
#[must_use]
pub fn same_base_or_exact(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim().replace('_', "-").to_ascii_lowercase();
    let na = norm(a);
    let nb = norm(b);
    na == nb || na.split('-').next() == nb.split('-').next()
}

/// Formats seconds as SRT timestamp (`HH:MM:SS,mmm`).
#[must_use]
pub fn format_srt_timestamp(seconds: f32) -> String {
    let ms_total = (seconds.max(0.0) * 1000.0).round() as u64;
    let ms = ms_total % 1000;
    let s = (ms_total / 1000) % 60;
    let m = (ms_total / 60_000) % 60;
    let h = ms_total / 3_600_000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

/// Formats seconds as WebVTT timestamp (`HH:MM:SS.mmm`).
#[must_use]
pub fn format_vtt_timestamp(seconds: f32) -> String {
    let ms_total = (seconds.max(0.0) * 1000.0).round() as u64;
    let ms = ms_total % 1000;
    let s = (ms_total / 1000) % 60;
    let m = (ms_total / 60_000) % 60;
    let h = ms_total / 3_600_000;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

fn build_candidate_list(favorites: &[String], installed_codes: &[String]) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    for code in favorites {
        if installed_codes.iter().any(|c| same_base_or_exact(c, code))
            && !candidates.iter().any(|c| c.eq_ignore_ascii_case(code))
        {
            candidates.push(code.clone());
        }
    }
    if candidates.is_empty() {
        for code in installed_codes {
            if !candidates.iter().any(|c| c.eq_ignore_ascii_case(code)) {
                candidates.push(code.clone());
            }
        }
    }
    if candidates.is_empty() {
        candidates.push("en".to_string());
    }
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_candidate_whitelist_and_manual_lock() {
        let det = LanguageDetector::new(
            None,
            &["en".into(), "fr".into()],
            &["en".into(), "ru".into(), "uk".into()],
            Some("en"),
        );
        assert_eq!(det.candidates, vec!["en".to_string()]);
        assert_eq!(det.active_language(), "en");

        let mut manual = LanguageDetector::new(
            Some("ru"),
            &["en".into()],
            &["en".into(), "ru".into()],
            None,
        );
        assert_eq!(manual.active_language(), "ru");
        assert!(manual.locked_manual);

        manual.unlock_auto(&["en".into(), "ru".into()], &["en".into(), "ru".into()]);
        assert!(!manual.locked_manual);
        assert_eq!(manual.candidates, vec!["en".to_string(), "ru".to_string()]);
    }

    #[test]
    fn formats_subtitle_timestamps_accurately() {
        assert_eq!(format_srt_timestamp(65.432), "00:01:05,432");
        assert_eq!(format_vtt_timestamp(3661.5), "01:01:01.500");
    }
}
