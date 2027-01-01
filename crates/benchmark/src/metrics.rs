//! Normalized Word Error Rate (WER) and Character Error Rate (CER) calculation.

/// WER and CER metrics (`0.0` = exact match).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorRates {
    pub wer: f32,
    pub cer: f32,
    pub ref_words: usize,
    pub ref_chars: usize,
}

/// Computes normalized WER and CER after lowercasing and stripping non-alphanumeric punctuation.
#[must_use]
pub fn compute_error_rates(reference: &str, hypothesis: &str) -> ErrorRates {
    let ref_words = tokenize_words(reference);
    let hyp_words = tokenize_words(hypothesis);
    let word_edits = levenshtein(&ref_words, &hyp_words);
    let wer = if ref_words.is_empty() {
        if hyp_words.is_empty() { 0.0 } else { 1.0 }
    } else {
        word_edits as f32 / ref_words.len() as f32
    };

    let ref_chars: Vec<char> = normalize_chars(reference);
    let hyp_chars: Vec<char> = normalize_chars(hypothesis);
    let char_edits = levenshtein(&ref_chars, &hyp_chars);
    let cer = if ref_chars.is_empty() {
        if hyp_chars.is_empty() { 0.0 } else { 1.0 }
    } else {
        char_edits as f32 / ref_chars.len() as f32
    };

    ErrorRates {
        wer,
        cer,
        ref_words: ref_words.len(),
        ref_chars: ref_chars.len(),
    }
}

fn tokenize_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

fn normalize_chars(text: &str) -> Vec<char> {
    text.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .collect()
}

fn levenshtein<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_exact_and_partial_error_rates() {
        let exact = compute_error_rates("Hello, world!", "hello world");
        assert_eq!(exact.wer, 0.0);
        assert_eq!(exact.cer, 0.0);

        let partial = compute_error_rates("one two three four", "one two five four");
        assert!((partial.wer - 0.25).abs() < 1e-6);
    }
}
