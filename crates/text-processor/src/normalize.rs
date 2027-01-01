//! Whitespace normalization, duplicate punctuation cleanup, and Unicode-safe capitalization.

/// Collapses runs of spaces/tabs into single spaces while preserving `\n` boundaries.
#[must_use]
pub fn normalize_whitespace(input: &str) -> String {
    normalize_whitespace_preserve_newlines(input)
}

/// Normalizes horizontal spaces and trims space around newlines without flattening paragraphs.
#[must_use]
pub fn normalize_whitespace_preserve_newlines(input: &str) -> String {
    let mut lines_out = Vec::new();
    for raw_line in input.replace("\r\n", "\n").split('\n') {
        let collapsed: String = raw_line.split_whitespace().collect::<Vec<_>>().join(" ");
        lines_out.push(collapsed);
    }
    let joined = lines_out.join("\n");
    let mut compact = String::with_capacity(joined.len());
    let mut nl_run = 0usize;
    for ch in joined.trim().chars() {
        if ch == '\n' {
            nl_run += 1;
            if nl_run <= 2 {
                compact.push('\n');
            }
        } else {
            nl_run = 0;
            compact.push(ch);
        }
    }
    compact
}

/// Removes stray spaces before punctuation and collapses duplicate marks while preserving `...`.
#[must_use]
pub fn clean_punctuation(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        // Collapse consecutive horizontal spaces.
        if ch == ' ' && out.ends_with(' ') {
            i += 1;
            continue;
        }
        // Drop space immediately preceding closing punctuation.
        if ch == ' '
            && i + 1 < chars.len()
            && matches!(chars[i + 1], ',' | '.' | '?' | '!' | ':' | ';' | ')' | ']')
        {
            i += 1;
            continue;
        }
        // Preserve explicit ellipsis `...`
        if ch == '.' && i + 2 < chars.len() && chars[i + 1] == '.' && chars[i + 2] == '.' {
            out.push_str("...");
            i += 3;
            while i < chars.len() && chars[i] == '.' {
                i += 1;
            }
            if i < chars.len() && chars[i].is_alphanumeric() {
                out.push(' ');
            }
            continue;
        }
        // Collapse repeated punctuation tokens like `,,` or `..` or `??`
        if matches!(ch, ',' | '.' | '?' | '!' | ':' | ';') {
            let prev_is_alnum =
                !out.is_empty() && out.chars().next_back().is_some_and(char::is_alphanumeric);
            out.push(ch);
            i += 1;
            while i < chars.len() && chars[i] == ch {
                i += 1;
            }
            // Insert space after punctuation followed by a word, EXCEPT inside dotted/colon tokens (`main.rs`, `a.b`, `10:30`).
            let intra_token = matches!(ch, '.' | ':') && prev_is_alnum;
            if !intra_token && i < chars.len() && chars[i].is_alphanumeric() {
                out.push(' ');
            }
            continue;
        }
        out.push(ch);
        i += 1;
    }

    out
}

/// Capitalizes the first alphabetic character at string start and after sentence boundaries.
#[must_use]
pub fn capitalize_sentences(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut cap_next = true;
    let chars: Vec<char> = input.chars().collect();

    for (idx, &ch) in chars.iter().enumerate() {
        if cap_next && ch.is_alphabetic() {
            for upper in ch.to_uppercase() {
                out.push(upper);
            }
            cap_next = false;
            continue;
        }
        out.push(ch);
        if ch == '\n' {
            cap_next = true;
        } else if matches!(ch, '.' | '!' | '?') {
            // Do not force-cap mid-decimal or file extension (e.g. `main.rs` or `3.14`).
            let next_is_space_or_end = idx + 1 >= chars.len() || chars[idx + 1].is_whitespace();
            if next_is_space_or_end {
                cap_next = true;
            }
        } else if !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '(' | '[' | '-' | '•') {
            cap_next = false;
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_ellipsis_and_file_extensions() {
        assert_eq!(clean_punctuation("wait...  really??"), "wait... really?");
        assert_eq!(
            capitalize_sentences("open main.rs now. then save"),
            "Open main.rs now. Then save"
        );
    }
}
