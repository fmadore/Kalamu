//! A line of the log made safe to send: what could say who the researcher is, what they read
//! or how they reach a service is taken out, and what says where Kalamu failed is kept.
//!
//! In this order, each step working on what the one before left:
//!
//! 1. **Addresses.** A web address keeps its host and path, without what follows `?` or `#`
//!    (where a key can sit) and without a name and password before `@`. A server on this
//!    computer or the local network (`localhost`, an IP address, a name without a dot, `.local`,
//!    `.lan`, `.home`, `.internal`) or one of the researcher's own becomes `(a server's address)`.
//! 2. **Paths.** A path keeps its last two parts (`…\Kalamu Data\kalamu.sqlite`); the folder
//!    after `Users` or `home` becomes `(user)` wherever it is. Drives, shares and the folders
//!    above are dropped, and with them the user name a home folder holds.
//! 3. **Keys.** What follows `Bearer`, `key=`, `token=`, `x-api-key:` and the like becomes
//!    `(a key)`, as does a word shaped like a key: `sk-…`, `AIza…`, or 32 characters or more
//!    mixing capitals, small letters and digits (ids that providers give, `msgbatch_…`, are kept).
//! 4. **Text.** A field named for text (`text=`, `answer=`, `prompt=`, `body=`…) loses its
//!    value; a quoted passage of more than 40 characters or five words loses its words, a
//!    shortened path excepted. That is where a document's sentence would be quoted.
//! 5. **Names.** The words the shell names as private (the user name, the names and addresses of
//!    the researcher's own servers) become `(private)` wherever they are left.
//! 6. **Length.** The line is cut to [`LINE_MAX`] characters.

mod places;

use places::{addresses, field_follows, paths};

/// Characters a line keeps.
pub const LINE_MAX: usize = 1000;

const KEY: &str = "(a key)";
const PRIVATE: &str = "(private)";
const LEFT_OUT: &str = "(text left out)";

/// Quoted passages longer than this, in characters, lose their words.
const QUOTE_MAX: usize = 40;
/// Quoted passages of this many words or more lose their words.
const QUOTE_WORDS: usize = 5;
/// A private word shorter than this is not looked for: it would match inside other words.
const PRIVATE_MIN: usize = 3;

/// Labels whose value is a key, a token or a password, matched without regard to case.
const KEY_LABELS: &[&str] = &[
    "bearer ",
    "basic ",
    "api_key=",
    "api-key=",
    "apikey=",
    "key=",
    "access_token=",
    "token=",
    "secret=",
    "password=",
    "x-api-key:",
    "x-goog-api-key:",
    "api_key:",
    "authorization:",
];

/// The fields a log line could carry text in: what a document says, its title, a prompt, an
/// answer. An identifier standing there is kept.
const TEXT_FIELDS: &[&str] = &[
    "document",
    "stretch",
    "text",
    "answer",
    "body",
    "content",
    "prompt",
    "response",
    "excerpt",
    "snippet",
    "transcript",
    "sentence",
    "passage",
    "question",
];

/// Prefixes of ids that providers give and that are worth keeping: a batch, a file, a request.
const ID_PREFIXES: &[&str] = &[
    "msgbatch_",
    "batch_",
    "file_",
    "file-",
    "req_",
    "resp_",
    "msg_",
    "chatcmpl-",
];

/// Cuts lines down as the module says, with the shell's private words.
#[derive(Debug, Clone, Default)]
pub struct Scrubber {
    /// Longest first, so that a longer name is replaced before a shorter one inside it.
    private: Vec<String>,
}

impl Scrubber {
    /// A scrubber that also takes out `private` (a user name, a server's name or address).
    pub fn new(private: impl IntoIterator<Item = String>) -> Self {
        let mut private: Vec<String> = private
            .into_iter()
            .map(|word| word.trim().to_owned())
            .filter(|word| word.chars().count() >= PRIVATE_MIN)
            .collect();
        private.sort_by_key(|word| std::cmp::Reverse(word.len()));
        private.dedup();
        Self { private }
    }

    /// One line, cut down.
    pub fn line(&self, line: &str) -> String {
        let line = addresses(line, &self.private);
        let line = paths(&line);
        let line = keys(&line);
        let line = text_fields(&line);
        let line = quotes(&line);
        let line = self.names(&line);
        cut(&line, LINE_MAX)
    }

    /// A text of many lines, each cut down.
    pub fn text(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for line in text.lines() {
            out.push_str(&self.line(line));
            out.push('\n');
        }
        out
    }

    /// Every string in `value`, cut down as a line is; the keys of objects are kept.
    pub fn json(&self, value: serde_json::Value) -> serde_json::Value {
        use serde_json::Value;
        match value {
            Value::String(text) => Value::String(self.line(&text)),
            Value::Array(items) => Value::Array(items.into_iter().map(|v| self.json(v)).collect()),
            Value::Object(map) => Value::Object(
                map.into_iter()
                    .map(|(key, value)| (key, self.json(value)))
                    .collect(),
            ),
            other => other,
        }
    }

    fn names(&self, line: &str) -> String {
        let mut line = line.to_owned();
        for word in &self.private {
            line = replace_ignoring_case(&line, word, PRIVATE);
        }
        line
    }
}

/// `text` with every `word` in it, whatever the case of its ASCII letters, replaced by `with`.
fn replace_ignoring_case(text: &str, word: &str, with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if text
            .get(i..i + word.len())
            .is_some_and(|here| here.eq_ignore_ascii_case(word))
        {
            out.push_str(with);
            i += word.len();
        } else {
            let Some(c) = text[i..].chars().next() else {
                break;
            };
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// The first `max` characters of `text`, with an ellipsis where it was cut.
pub(crate) fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let kept: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{kept}…")
}

// ---- 3. Keys ----

fn keys(line: &str) -> String {
    key_words(&key_labels(line))
}

/// What follows a label of a key becomes `(a key)`.
fn key_labels(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    'outer: while i < line.len() {
        let after_word = line[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        if after_word {
            for label in KEY_LABELS {
                if lower[i..].starts_with(label) {
                    let start = i + label.len();
                    let value_from = start
                        + line[start..]
                            .find(|c: char| !(c == ' ' || c == '"' || c == '\''))
                            .unwrap_or(line.len() - start);
                    let value_len = line[value_from..]
                        .find(|c: char| {
                            c.is_whitespace() || matches!(c, '"' | '\'' | '&' | ',' | ';' | ')')
                        })
                        .unwrap_or(line.len() - value_from);
                    // `basic` is also a word: only a long value after it is taken for a key.
                    let wanted = if *label == "basic " { 16 } else { 1 };
                    // `Authorization: Bearer …`: the scheme stays, its own label takes the key.
                    let scheme_follows = *label == "authorization:"
                        && ["bearer ", "basic "]
                            .iter()
                            .any(|scheme| lower[value_from..].starts_with(scheme));
                    if value_len >= wanted && !scheme_follows {
                        out.push_str(&line[i..value_from]);
                        out.push_str(KEY);
                        i = value_from + value_len;
                        continue 'outer;
                    }
                }
            }
        }
        let Some(c) = line[i..].chars().next() else {
            break;
        };
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// Words shaped like a key become `(a key)`.
fn key_words(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if looks_like_key(word) {
            out.push_str(KEY);
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in line.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

fn looks_like_key(word: &str) -> bool {
    if word.starts_with("sk-") && word.len() >= 20 {
        return true;
    }
    if word.starts_with("AIza") && word.len() >= 30 {
        return true;
    }
    if word.len() < 32 || ID_PREFIXES.iter().any(|p| word.starts_with(p)) {
        return false;
    }
    word.chars().any(|c| c.is_ascii_digit())
        && word.chars().any(|c| c.is_ascii_uppercase())
        && word.chars().any(|c| c.is_ascii_lowercase())
}

// ---- 4. Text ----

/// A field named for text loses its value, up to the next field or the line's end.
fn text_fields(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    'outer: while i < line.len() {
        let after_word = line[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'));
        if after_word {
            for field in TEXT_FIELDS {
                let label_end = i + field.len();
                if line
                    .get(i..label_end)
                    .is_some_and(|here| here.eq_ignore_ascii_case(field))
                    && line[label_end..].starts_with('=')
                {
                    let value_from = label_end + 1;
                    let value_len = field_value_len(&line[value_from..]);
                    let value = &line[value_from..value_from + value_len];
                    out.push_str(&line[i..value_from]);
                    out.push_str(if is_identifier(value) {
                        value
                    } else {
                        LEFT_OUT
                    });
                    i = value_from + value_len;
                    continue 'outer;
                }
            }
        }
        let Some(c) = line[i..].chars().next() else {
            break;
        };
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// Whether `value` is an identifier Kalamu gave (a job's, a document's), which says nothing of
/// what it names.
fn is_identifier(value: &str) -> bool {
    value.len() == 36
        && value.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

/// The length of a field's value: a quoted one to its closing mark, any other to the next
/// ` name=` or the line's end.
fn field_value_len(rest: &str) -> usize {
    if let Some(quoted) = rest.strip_prefix('"') {
        return closing_quote(quoted, '"').map_or(rest.len(), |end| end + 2);
    }
    rest.char_indices()
        .find(|&(i, c)| c == ' ' && field_follows(&rest[i + 1..]))
        .map_or(rest.len(), |(i, _)| i)
}

/// Where the mark that closes a quotation is, skipping one escaped as `\"`.
fn closing_quote(text: &str, close: char) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == close {
            return Some(i);
        }
    }
    None
}

/// A long quoted passage loses its words.
fn quotes(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < line.len() {
        let Some(c) = line[i..].chars().next() else {
            break;
        };
        let close = match c {
            '"' => Some('"'),
            '“' => Some('”'),
            '«' => Some('»'),
            _ => None,
        };
        if let Some(close) = close {
            let inner_from = i + c.len_utf8();
            if let Some(end) = closing_quote(&line[inner_from..], close) {
                let inner = &line[inner_from..inner_from + end];
                out.push(c);
                if is_passage(inner) {
                    out.push_str(LEFT_OUT);
                } else {
                    out.push_str(inner);
                }
                out.push(close);
                i = inner_from + end + close.len_utf8();
                continue;
            }
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// Whether a quoted text reads as a passage rather than a name, a value or a shortened path.
fn is_passage(inner: &str) -> bool {
    if inner.starts_with("…\\") || inner.starts_with("…/") {
        return false;
    }
    inner.chars().count() > QUOTE_MAX || inner.split_whitespace().count() >= QUOTE_WORDS
}

#[cfg(test)]
#[path = "scrub_tests.rs"]
mod tests;
