//! Deterministic spoken punctuation, correction markers, list formatting, and filler removal.

/// Isolated hesitation fillers stripped only when standalone tokens (never inside words).
const ISOLATED_FILLERS: &[&str] = &["um", "uh", "erm", "umm", "uhh", "ah"];

/// Multi-word spoken formatting commands applied left-to-right (longest phrases first).
const PHRASE_COMMANDS: &[(&str, &str)] = &[
    ("new paragraph", "\n\n"),
    ("next paragraph", "\n\n"),
    ("new line", "\n"),
    ("next line", "\n"),
    ("bullet point", "\n- "),
    ("bullet item", "\n- "),
    ("numbered item", "\n1. "),
    ("question mark", "?"),
    ("exclamation mark", "!"),
    ("exclamation point", "!"),
    ("full stop", "."),
    ("open parenthesis", " ("),
    ("close parenthesis", ")"),
    ("open quote", " \""),
    ("close quote", "\""),
    ("semicolon", ";"),
    ("comma", ","),
    ("period", "."),
    ("colon", ":"),
    ("hyphen", "-"),
];

/// Applies explicit spoken correction phrases such as `"scratch that"` by dropping the
/// trailing clause back to the nearest sentence boundary or up to 4 preceding words.
#[must_use]
pub fn apply_scratch_markers(input: &str) -> String {
    let lower = input.to_lowercase();
    for marker in ["scratch that", "delete that"] {
        if let Some(idx) = lower.find(marker) {
            let prefix = input[..idx].trim_end();
            let suffix = input[idx + marker.len()..].trim_start();
            let trimmed_prefix = trim_trailing_clause(prefix);
            let combined = match (trimmed_prefix.is_empty(), suffix.is_empty()) {
                (true, _) => suffix.to_string(),
                (_, true) => trimmed_prefix,
                (false, false) => format!("{trimmed_prefix} {suffix}"),
            };
            // Recurse once per remaining marker
            return apply_scratch_markers(&combined);
        }
    }
    input.to_string()
}

fn trim_trailing_clause(prefix: &str) -> String {
    if let Some(pos) = prefix.rfind(['.', '!', '?', '\n', ',']) {
        let after = prefix[pos + 1..].trim();
        if !after.is_empty() {
            return prefix[..=pos].trim_end().to_string();
        }
    }
    let words: Vec<&str> = prefix.split_whitespace().collect();
    if words.len() <= 2 {
        String::new()
    } else {
        words[..words.len() - 2].join(" ")
    }
}

/// Removes isolated hesitation tokens (`um`, `uh`, `erm`) while preserving punctuation attached after them.
#[must_use]
pub fn strip_isolated_fillers(input: &str) -> String {
    let mut out = Vec::new();
    for token in input.split_whitespace() {
        let bare = token
            .trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?'))
            .to_lowercase();
        if !ISOLATED_FILLERS.contains(&bare.as_str()) {
            out.push(token);
        }
    }
    out.join(" ")
}

/// Converts spoken punctuation, newline, paragraph, and list commands into their characters.
#[must_use]
pub fn apply_spoken_formatting(input: &str) -> String {
    let mut out = input.to_string();
    for &(phrase, replacement) in PHRASE_COMMANDS {
        out = replace_case_insensitive_phrase(&out, phrase, replacement);
    }
    out
}

fn replace_case_insensitive_phrase(haystack: &str, needle: &str, replacement: &str) -> String {
    let mut result = String::with_capacity(haystack.len());
    let lower_hay = haystack.to_lowercase();
    let needle_len = needle.len();
    let mut cursor = 0;

    while let Some(rel) = lower_hay[cursor..].find(needle) {
        let abs = cursor + rel;
        let end = abs + needle_len;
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
            let chunk = haystack[cursor..abs].trim_end_matches(' ');
            result.push_str(chunk);
            if !replacement.starts_with(['\n', ',', '.', '?', '!', ':', ';', ')'])
                && !result.is_empty()
                && !result.ends_with(['\n', ' ', '('])
            {
                result.push(' ');
            }
            if result.ends_with('\n') && (replacement == "\n- " || replacement == "\n1. ") {
                result.push_str(&replacement[1..]);
            } else {
                result.push_str(replacement);
            }
            // Consume optional trailing punctuation attached to the spoken command word
            let mut next = end;
            while next < haystack.len() && haystack[next..].starts_with([' ', ',', '.']) {
                if haystack[next..].starts_with(' ') {
                    next += 1;
                    break;
                }
                next += 1;
            }
            if !replacement.ends_with(['\n', ' ', '('])
                && next < haystack.len()
                && !haystack[next..].starts_with('\n')
            {
                result.push(' ');
            }
            cursor = next;
        } else {
            let ch_len = haystack[abs..].chars().next().map_or(1, char::len_utf8);
            result.push_str(&haystack[cursor..abs + ch_len]);
            cursor = abs + ch_len;
        }
    }
    result.push_str(&haystack[cursor..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_lists_and_punctuation_commands() {
        let out = apply_spoken_formatting("hello comma world new line bullet point buy milk");
        assert_eq!(out, "hello, world\n- buy milk");
    }

    #[test]
    fn strips_only_isolated_fillers() {
        assert_eq!(
            strip_isolated_fillers("um hello umbrella uh world"),
            "hello umbrella world"
        );
    }
}
