//! Safe voice snippet expansion and spoken control-command detection.
//!
//! Snippets expand strictly into text using explicit safe date/time and user-defined
//! template variables. Arbitrary shell command execution is never permitted.

use jiff::ZonedDateTime;
use std::collections::HashMap;
use tiny_voices_core::VoiceSnippet;

/// Detects an explicit spoken undo-dictation command respecting optional command prefixing.
#[must_use]
pub fn is_undo_command(input: &str, command_prefix: &str) -> bool {
    let cleaned = input
        .trim()
        .trim_end_matches(['.', '!', '?'])
        .to_lowercase();
    if cleaned == "undo dictation" {
        return true;
    }
    let pfx = command_prefix.trim().to_lowercase();
    !pfx.is_empty() && cleaned == format!("{pfx} undo dictation")
}

/// Expands enabled snippets when triggered directly or via `command_prefix`.
#[must_use]
pub fn expand_snippets(
    input: &str,
    snippets: &[VoiceSnippet],
    command_prefix: &str,
    vars: &HashMap<String, String>,
) -> (String, Option<String>) {
    let normalized = input
        .trim()
        .trim_end_matches(['.', '!', '?'])
        .to_lowercase();
    let pfx = command_prefix.trim().to_lowercase();

    for snippet in snippets
        .iter()
        .filter(|s| s.enabled && !s.trigger.trim().is_empty())
    {
        let trig = snippet.trigger.trim().to_lowercase();
        let prefixed_trig = if pfx.is_empty() {
            trig.clone()
        } else {
            format!("{pfx} {trig}")
        };

        let matched = if snippet.requires_command_prefix {
            normalized == prefixed_trig
        } else {
            normalized == trig || normalized == prefixed_trig
        };

        if matched {
            return (
                resolve_placeholders(&snippet.expansion, vars),
                Some(snippet.trigger.clone()),
            );
        }
    }

    (input.to_string(), None)
}

/// Substitutes built-in temporal placeholders and user-configured template variables.
#[must_use]
pub fn resolve_placeholders(template: &str, vars: &HashMap<String, String>) -> String {
    let now = ZonedDateTime::now();
    let mut out = template
        .replace("{{date}}", &now.strftime("%Y-%m-%d").to_string())
        .replace("{{time}}", &now.strftime("%H:%M").to_string())
        .replace("{{datetime}}", &now.strftime("%Y-%m-%d %H:%M").to_string())
        .replace("{{weekday}}", &now.strftime("%A").to_string());

    for (key, val) in vars {
        out = out.replace(&format!("{{{{{key}}}}}"), val);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_prefixed_snippet_with_variables() {
        let snippets = vec![VoiceSnippet {
            id: 1,
            trigger: "my email".into(),
            expansion: "hello@tinyvoices.local on {{date}}".into(),
            requires_command_prefix: true,
            enabled: true,
            description: String::new(),
        }];
        let vars = HashMap::new();
        let (unchanged, m1) = expand_snippets("my email", &snippets, "voice", &vars);
        assert!(m1.is_none());
        assert_eq!(unchanged, "my email");

        let (expanded, m2) = expand_snippets("voice my email.", &snippets, "voice", &vars);
        assert_eq!(m2.as_deref(), Some("my email"));
        assert!(expanded.starts_with("hello@tinyvoices.local on 20"));
    }
}
