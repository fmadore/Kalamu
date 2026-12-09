//! Differences between two texts, and error rates. Error rates follow zmo-ai-pipelines'
//! `zmo_evaluate.py`: edit distance over characters (CER) and over words (WER), divided by the
//! reference length, here summed over every scored page rather than averaged page by page.
//! What a job is scored against, and how, is [`crate::scores`]'s.

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};
use ts_rs::TS;

/// A stretch of text in the side-by-side view, marked as shared or different.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DiffKind {
    Same,
    /// Only in the left text.
    Removed,
    /// Only in the right text.
    Added,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiffSpan {
    pub kind: DiffKind,
    pub text: String,
}

/// A quotation mark or apostrophe as a keyboard types it: curly and straight quotes are the same
/// reading, set by a model or a typist as habit takes them, so they are neither a difference
/// nor an error. One character for one, so offsets stay the same.
fn plain_quote(c: char) -> char {
    match c {
        '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' | '\u{2032}' | '\u{02BC}' => '\'',
        '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' | '\u{2033}' => '"',
        c => c,
    }
}

fn plain_quotes(text: &str) -> String {
    text.chars().map(plain_quote).collect()
}

/// Word-level differences, so names, numbers and dates that disagree stand out. Curly and
/// straight quotes compare as the same. Each side keeps its own characters: a shared stretch is
/// written as the right text writes it, which is as long as the left's.
pub fn diff(left: &str, right: &str) -> Vec<DiffSpan> {
    let (plain_left, plain_right) = (plain_quotes(left), plain_quotes(right));
    let diff = TextDiff::from_words(&plain_left, &plain_right);
    let (left, right): (Vec<char>, Vec<char>) = (left.chars().collect(), right.chars().collect());
    let (mut at_left, mut at_right) = (0, 0);
    let mut spans: Vec<DiffSpan> = Vec::new();
    for change in diff.iter_all_changes() {
        let length = change.value().chars().count();
        let (kind, text) = match change.tag() {
            ChangeTag::Equal => {
                at_left += length;
                at_right += length;
                (DiffKind::Same, &right[at_right - length..at_right])
            }
            ChangeTag::Delete => {
                at_left += length;
                (DiffKind::Removed, &left[at_left - length..at_left])
            }
            ChangeTag::Insert => {
                at_right += length;
                (DiffKind::Added, &right[at_right - length..at_right])
            }
        };
        match spans.last_mut() {
            Some(last) if last.kind == kind => last.text.extend(text),
            _ => spans.push(DiffSpan {
                kind,
                text: text.iter().collect(),
            }),
        }
    }
    spans
}

/// Edit distance between `hypothesis` and `reference`: the insertions, deletions and
/// substitutions that turn one into the other.
fn edits<T: PartialEq>(hypothesis: &[T], reference: &[T]) -> usize {
    let mut prev: Vec<usize> = (0..=hypothesis.len()).collect();
    let mut cur = vec![0; hypothesis.len() + 1];
    for (i, r) in reference.iter().enumerate() {
        cur[0] = i + 1;
        for (j, h) in hypothesis.iter().enumerate() {
            let cost = usize::from(r != h);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[hypothesis.len()]
}

/// Edits divided by the reference's length; an empty reference is all wrong unless the
/// hypothesis is empty too.
fn rate(edits: usize, length: usize) -> f64 {
    if length == 0 {
        return if edits == 0 { 0.0 } else { 1.0 };
    }
    edits as f64 / length as f64
}

/// Edit distance between `hypothesis` and `reference`, divided by the reference length.
pub fn error_rate<T: PartialEq>(hypothesis: &[T], reference: &[T]) -> f64 {
    rate(edits(hypothesis, reference), reference.len())
}

/// Characters with runs of white space made one space: a line break the model kept or joined
/// is not a reading error, nor a curly quote for a straight one.
fn characters(text: &str) -> Vec<char> {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .map(plain_quote)
        .collect()
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(plain_quotes).collect()
}

pub(crate) fn cer(hypothesis: &str, reference: &str) -> f64 {
    error_rate(&characters(hypothesis), &characters(reference))
}

#[cfg(test)]
pub(crate) fn wer(hypothesis: &str, reference: &str) -> f64 {
    error_rate(&words(hypothesis), &words(reference))
}

/// Edits and lengths summed over the scored pages, so that the rates are taken over every
/// character and word: a short page with two errors weighs less than a full one.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tally {
    pub(crate) char_edits: usize,
    pub(crate) chars: usize,
    pub(crate) word_edits: usize,
    pub(crate) words: usize,
    pub(crate) pages: u32,
    /// Pages of a comparison's frozen reference this set-up could not be scored on: not read,
    /// or cut otherwise in a document whose reference is not whole.
    pub(crate) unscored: u32,
    /// Documents scored over their whole text, the set-up having cut them otherwise.
    pub(crate) whole_documents: u32,
}

impl Tally {
    pub(crate) fn add(&mut self, hypothesis: &str, reference: &str) {
        self.add_pages(hypothesis, reference, 1);
    }

    /// A stretch of `pages` pages scored as one text: a whole document whose pieces do not line
    /// up with its reference's.
    pub(crate) fn add_pages(&mut self, hypothesis: &str, reference: &str, pages: u32) {
        let (h, r) = (characters(hypothesis), characters(reference));
        self.char_edits += edits(&h, &r);
        self.chars += r.len();
        let (h, r) = (words(hypothesis), words(reference));
        self.word_edits += edits(&h, &r);
        self.words += r.len();
        self.pages += pages;
    }

    pub(crate) fn merge(&mut self, other: &Tally) {
        self.char_edits += other.char_edits;
        self.chars += other.chars;
        self.word_edits += other.word_edits;
        self.words += other.words;
        self.pages += other.pages;
        self.unscored += other.unscored;
        self.whole_documents += other.whole_documents;
    }

    pub(crate) fn cer(&self) -> f64 {
        rate(self.char_edits, self.chars)
    }

    pub(crate) fn wer(&self) -> f64 {
        rate(self.word_edits, self.words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_rates_count_edits_against_the_reference() {
        assert_eq!(cer("Bamako", "Bamako"), 0.0);
        assert!((cer("Bamak0", "Bamako") - 1.0 / 6.0).abs() < 1e-9);
        assert!((wer("le 3 mai 1957", "le 5 mai 1957") - 0.25).abs() < 1e-9);
        assert_eq!(cer("", ""), 0.0);
        assert_eq!(cer("x", ""), 1.0);
    }

    #[test]
    fn rates_are_taken_over_every_character_not_averaged_by_page() {
        let mut tally = Tally::default();
        tally.add("Bamak0", "Bamako");
        tally.add(&"Ségou ".repeat(16), &"Ségou ".repeat(16));
        // One edit in 6 + 95 characters: 1%, where the mean of the pages' rates says 8%.
        assert_eq!(tally.chars, 101);
        assert!((rate(tally.char_edits, tally.chars) - 1.0 / 101.0).abs() < 1e-9);
        assert_eq!(tally.pages, 2);
        // A line break the model kept or joined is not an error.
        let mut lines = Tally::default();
        lines.add("le 3 mai\n1957", "le 3 mai 1957");
        assert_eq!((lines.char_edits, lines.word_edits), (0, 0));
    }

    #[test]
    fn diffs_mark_words_that_disagree() {
        let spans = diff("le 3 mai 1957", "le 5 mai 1957");
        assert!(
            spans
                .iter()
                .any(|s| s.kind == DiffKind::Removed && s.text.contains('3'))
        );
        assert!(
            spans
                .iter()
                .any(|s| s.kind == DiffKind::Added && s.text.contains('5'))
        );
        let joined: String = spans
            .iter()
            .filter(|s| s.kind != DiffKind::Removed)
            .map(|s| s.text.as_str())
            .collect();
        assert_eq!(joined, "le 5 mai 1957");
    }

    #[test]
    fn curly_and_straight_quotes_are_the_same_reading() {
        let curly = "l\u{2019}imam dit \u{201C}salam\u{201D}";
        let straight = "l'imam dit \"salam\"";
        assert_eq!(cer(curly, straight), 0.0);
        assert_eq!(wer(curly, straight), 0.0);
        let spans = diff(curly, straight);
        assert!(spans.iter().all(|s| s.kind == DiffKind::Same), "{spans:?}");
        // The shared text is the right one's, as long as the left's in every unit the
        // interface counts.
        let joined: String = spans.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(joined, straight);
        assert_eq!(joined.encode_utf16().count(), curly.encode_utf16().count());
        // A real difference beside a quote is still one.
        let spans = diff("l\u{2019}imam Sall", "l'imam Sow");
        let removed: Vec<&str> = spans
            .iter()
            .filter(|s| s.kind == DiffKind::Removed)
            .map(|s| s.text.as_str())
            .collect();
        assert_eq!(removed, ["Sall"]);
    }
}
