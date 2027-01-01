//! Personal dictionary post-transcription deterministic replacement rules.

use tiny_voices_core::DictionaryEntry;

/// Applies matching personal dictionary post-replacements sorted longest-phrase-first
/// and filtered by active language when `entry.language_code` is specified.
#[must_use]
pub fn apply_replacements(
    input: &str,
    entries: &[DictionaryEntry],
    active_language: &str,
) -> String {
    let mut applicable: Vec<&DictionaryEntry> = entries
        .iter()
        .filter(|e| e.enable_post_replace && !e.phrase.trim().is_empty())
        .filter(|e| match &e.language_code {
            Some(lang) if !lang.trim().is_empty() => {
                lang.eq_ignore_ascii_case(active_language)
                    || active_language
                        .split(['-', '_'])
                        .next()
                        .is_some_and(|base| base.eq_ignore_ascii_case(lang))
            }
            _ => true,
        })
        .collect();

    applicable.sort_by_key(|a| std::cmp::Reverse(a.phrase.len()));

    let mut out = input.to_string();
    for entry in applicable {
        out = replace_whole_phrase(
            &out,
            entry.phrase.trim(),
            entry.replacement.trim(),
            entry.case_sensitive,
        );
    }
    out
}

fn replace_whole_phrase(
    haystack: &str,
    phrase: &str,
    replacement: &str,
    case_sensitive: bool,
) -> String {
    if phrase.is_empty() {
        return haystack.to_string();
    }
    let search_hay = if case_sensitive {
        haystack.to_string()
    } else {
        haystack.to_lowercase()
    };
    let search_needle = if case_sensitive {
        phrase.to_string()
    } else {
        phrase.to_lowercase()
    };

    // Guard against Unicode lowercase byte-length shifts: fall back safely if byte lengths diverge.
    if search_hay.len() != haystack.len() {
        return if case_sensitive {
            haystack.replace(phrase, replacement)
        } else {
            haystack.to_string()
        };
    }

    let mut out = String::with_capacity(haystack.len());
    let mut cursor = 0;

    while let Some(rel) = search_hay[cursor..].find(&search_needle) {
        let abs = cursor + rel;
        let end = abs + search_needle.len();
        let left_ok = abs == 0
            || haystack[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| !c.is_alphanumeric());
        let right_ok = end >= haystack.len()
            || haystack[end..]
                .chars()
                .next()
                .is_some_and(|c| !c.is_alphanumeric());

        if left_ok && right_ok {
            out.push_str(&haystack[cursor..abs]);
            out.push_str(replacement);
            cursor = end;
        } else {
            let step = haystack[abs..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&haystack[cursor..abs + step]);
            cursor = abs + step;
        }
    }
    out.push_str(&haystack[cursor..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_longest_match_and_language_scope() {
        let entries = vec![
            DictionaryEntry {
                id: 1,
                phrase: "tiny voices".into(),
                replacement: "Tiny Voices".into(),
                language_code: Some("en".into()),
                case_sensitive: false,
                enable_context_biasing: true,
                enable_post_replace: true,
                notes: String::new(),
            },
            DictionaryEntry {
                id: 2,
                phrase: "whisper".into(),
                replacement: "TinyASR".into(),
                language_code: Some("fr".into()),
                case_sensitive: false,
                enable_context_biasing: false,
                enable_post_replace: true,
                notes: String::new(),
            },
        ];
        assert_eq!(
            apply_replacements("use tiny voices whisper", &entries, "en-US"),
            "use Tiny Voices whisper"
        );
    }
}
