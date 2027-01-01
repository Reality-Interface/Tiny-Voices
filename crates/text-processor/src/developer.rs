//! Developer-mode deterministic formatting: identifier casing, symbols, and file paths.

/// Spoken symbol mappings enabled exclusively when Developer Mode is active.
const DEV_SYMBOLS: &[(&str, &str)] = &[
    ("fat arrow", "=>"),
    ("double equals", "=="),
    ("triple equals", "==="),
    ("not equals", "!="),
    ("greater than or equal", ">="),
    ("less than or equal", "<="),
    ("left brace", "{"),
    ("right brace", "}"),
    ("left bracket", "["),
    ("right bracket", "]"),
    ("arrow", "->"),
    ("double colon", "::"),
    ("ampersand", "&"),
    ("pipe", "|"),
    ("underscore", "_"),
    ("forward slash", "/"),
];

/// Transforms spoken developer commands (`camel case`, `snake case`, `pascal case`,
/// `kebab case`, symbols, and `path ...`) into formatted code tokens.
#[must_use]
pub fn apply_developer_formatting(input: &str) -> String {
    let mut out = apply_case_commands(input);
    for &(phrase, sym) in DEV_SYMBOLS {
        out = replace_symbol(&out, phrase, sym);
    }
    apply_spoken_paths(&out)
}

fn apply_case_commands(input: &str) -> String {
    input
        .split('\n')
        .map(apply_case_commands_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn apply_case_commands_line(line: &str) -> String {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < tokens.len() {
        let mode = match tokens[i].to_lowercase().as_str() {
            "camelcase" => Some(CaseStyle::Camel),
            "snakecase" => Some(CaseStyle::Snake),
            "pascalcase" => Some(CaseStyle::Pascal),
            "kebabcase" => Some(CaseStyle::Kebab),
            _ if i + 1 < tokens.len() => {
                let pair = format!(
                    "{} {}",
                    tokens[i].to_lowercase(),
                    tokens[i + 1].to_lowercase()
                );
                match pair.as_str() {
                    "camel case" => {
                        i += 1;
                        Some(CaseStyle::Camel)
                    }
                    "snake case" => {
                        i += 1;
                        Some(CaseStyle::Snake)
                    }
                    "pascal case" => {
                        i += 1;
                        Some(CaseStyle::Pascal)
                    }
                    "kebab case" => {
                        i += 1;
                        Some(CaseStyle::Kebab)
                    }
                    _ => None,
                }
            }
            _ => None,
        };

        if let Some(style) = mode {
            i += 1;
            let mut ident_words = Vec::new();
            let mut trailing = "";
            while i < tokens.len() && ident_words.len() < 4 {
                let w = tokens[i];
                let clean = w.trim_matches(|c: char| !c.is_alphanumeric());
                if clean.is_empty() {
                    break;
                }
                ident_words.push(clean.to_string());
                let suffix_idx = w
                    .rfind(|c: char| c.is_alphanumeric())
                    .map_or(w.len(), |idx| {
                        idx + w[idx..].chars().next().map_or(1, char::len_utf8)
                    });
                let punct = &w[suffix_idx..];
                i += 1;
                if punct
                    .chars()
                    .any(|c| matches!(c, '.' | ',' | ';' | '?' | '!'))
                {
                    trailing = punct;
                    break;
                }
            }
            if !ident_words.is_empty() {
                out.push(format!(
                    "{}{}",
                    format_identifier(&ident_words, style),
                    trailing
                ));
            }
            continue;
        }

        out.push(tokens[i].to_string());
        i += 1;
    }

    out.join(" ")
}

#[derive(Clone, Copy)]
enum CaseStyle {
    Camel,
    Snake,
    Pascal,
    Kebab,
}

fn format_identifier(words: &[String], style: CaseStyle) -> String {
    match style {
        CaseStyle::Snake => words
            .iter()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("_"),
        CaseStyle::Kebab => words
            .iter()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("-"),
        CaseStyle::Pascal => words.iter().map(|w| capitalize_word(w)).collect(),
        CaseStyle::Camel => words
            .iter()
            .enumerate()
            .map(|(idx, w)| {
                if idx == 0 {
                    w.to_lowercase()
                } else {
                    capitalize_word(w)
                }
            })
            .collect(),
    }
}

fn capitalize_word(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
        None => String::new(),
    }
}

fn replace_symbol(haystack: &str, phrase: &str, symbol: &str) -> String {
    let lower = haystack.to_lowercase();
    if let Some(pos) = lower.find(phrase) {
        let mut out = String::with_capacity(haystack.len());
        out.push_str(&haystack[..pos]);
        out.push_str(symbol);
        out.push_str(&replace_symbol(
            &haystack[pos + phrase.len()..],
            phrase,
            symbol,
        ));
        out
    } else {
        haystack.to_string()
    }
}

fn apply_spoken_paths(input: &str) -> String {
    // Converts explicit `"slash <seg> dot <ext>"` patterns used in file-path dictation.
    input
        .replace(" slash ", "/")
        .replace(" dot rs", ".rs")
        .replace(" dot ts", ".ts")
        .replace(" dot svelte", ".svelte")
        .replace(" dot json", ".json")
        .replace(" dot md", ".md")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_developer_casing_symbols_and_paths() {
        assert_eq!(
            apply_developer_formatting("camel case user profile id"),
            "userProfileId"
        );
        assert_eq!(
            apply_developer_formatting("snake case audio sample rate"),
            "audio_sample_rate"
        );
        assert_eq!(
            apply_developer_formatting("pascal case tiny voices"),
            "TinyVoices"
        );
        assert_eq!(
            apply_developer_formatting("kebab case voice pill"),
            "voice-pill"
        );
        assert_eq!(
            apply_developer_formatting("edit src slash main dot rs"),
            "edit src/main.rs"
        );
    }
}
