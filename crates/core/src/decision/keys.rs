//! A question's key: what answers and exports name it by, never shown to the model.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::MAX_KEY_CHARS;

/// Whether `key` can name a question: 1 to 64 ASCII letters, digits, `-` or `_`.
pub fn is_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY_CHARS
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// A key made from a question's text, for a caller that has only a label: accents set aside,
/// lower case, every run of other characters one `_`, at most 64 characters, and made unique
/// among `taken` with `_2`, `_3`… A text with nothing to keep gives `question`.
pub fn key_from(text: &str, taken: &[String]) -> String {
    let mut base = String::new();
    for c in text.nfd().filter(|c| !is_combining_mark(*c)) {
        let c = match c {
            'ß' => 's',
            'æ' | 'Æ' => 'a',
            'œ' | 'Œ' => 'o',
            'ø' | 'Ø' => 'o',
            'đ' | 'Đ' => 'd',
            'ł' | 'Ł' => 'l',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            base.push(c.to_ascii_lowercase());
        } else if !base.is_empty() && !base.ends_with('_') {
            base.push('_');
        }
    }
    let mut base = base.trim_end_matches('_').to_string();
    if base.is_empty() {
        base = "question".to_string();
    }
    base.truncate(MAX_KEY_CHARS);
    let taken = |k: &str| taken.iter().any(|t| t == k);
    if !taken(&base) {
        return base;
    }
    (2..)
        .map(|n| {
            let suffix = format!("_{n}");
            let mut stem = base.clone();
            stem.truncate(MAX_KEY_CHARS - suffix.len());
            format!("{}{suffix}", stem.trim_end_matches('_'))
        })
        .find(|k| !taken(k))
        .unwrap_or(base)
}
