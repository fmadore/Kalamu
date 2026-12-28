//! Differences between two texts, and error rates. Error rates follow zmo-ai-pipelines'
//! `zmo_evaluate.py`: edit distance over characters (CER) and over words (WER), divided by the
//! reference length, here summed over every scored page rather than averaged page by page.
//! What a job is scored against, and how, is [`crate::scores`]'s.

use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;

use kalamu_core::entities;
use kalamu_core::table_tags::{JOINER, blanked, tags};
use serde::{Deserialize, Serialize};
use similar::{ChangeTag, DiffTag, DiffableStr, TextDiff};
use ts_rs::TS;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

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
/// nor an error.
fn plain_quote(c: char) -> char {
    match c {
        '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' | '\u{2032}' | '\u{02BC}' => '\'',
        '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' | '\u{2033}' => '"',
        c => c,
    }
}

/// A text as two readings are compared: its quotes as a keyboard types them, and each letter with
/// its accent as one character, which some models write as two. Most words are so already, and
/// are taken as they stand.
fn plain(text: &str) -> Cow<'_, str> {
    let as_it_stands = |c: char| c != JOINER && plain_quote(c) == c;
    if text.is_ascii()
        || text.chars().all(as_it_stands) && is_nfc_quick(text.chars()) == IsNormalized::Yes
    {
        return Cow::Borrowed(text);
    }
    let shown = text.nfc().filter(|c| *c != JOINER);
    shown.map(plain_quote).collect()
}

/// A text's words and the spaces between them, as written and as two readings are compared. The
/// tags of a table a model wrote in HTML are each a word of their own, so that a cell that
/// differs is told from the one beside it. A tag is compared by its name, a heading's cell as
/// any other, and an entity in a cell as the character it names: how a table is written is no
/// difference in what was read.
fn cut(text: &str) -> (Vec<&str>, Vec<Cow<'_, str>>) {
    fn words(stretch: &str, in_table: bool) -> impl Iterator<Item = (&str, Cow<'_, str>)> {
        let words = stretch.tokenize_words().into_iter();
        words.map(move |word| match in_table && word.contains('&') {
            true => (
                word,
                Cow::Owned(plain(&entities::decoded(word)).into_owned()),
            ),
            false => (word, plain(word)),
        })
    }
    let mut pieces = Vec::new();
    let mut from = 0;
    let mut in_table = false;
    for tag in tags(text) {
        pieces.extend(words(&text[from..tag.at.start], in_table));
        let name = if tag.name == "th" { "td" } else { tag.name };
        let closing = if tag.closing { "/" } else { "" };
        let compared = Cow::Owned(format!("<{closing}{name}>"));
        pieces.push((&text[tag.at.clone()], compared));
        if name == "table" {
            in_table = !tag.closing;
        }
        from = tag.at.end;
    }
    pieces.extend(words(&text[from..], in_table));
    pieces.into_iter().unzip()
}

/// Word-level differences, so names, numbers and dates that disagree stand out. Curly and
/// straight quotes compare as the same, and so do two ways of writing one accented letter. Each
/// side keeps its own characters. A shared stretch is written as the right text writes it, a word
/// of another length there as the left does, so that its places can be counted in the left text.
pub fn diff(left: &str, right: &str) -> Vec<DiffSpan> {
    let ((left, plain_left), (right, plain_right)) = (cut(left), cut(right));
    // As the interface counts a text's length.
    let length = |word: &str| word.encode_utf16().count();
    let (compared, with) = (strs(&plain_left), strs(&plain_right));
    let diff = TextDiff::from_slices(&compared, &with);
    let mut spans: Vec<DiffSpan> = Vec::new();
    for change in diff.iter_all_changes() {
        let mine = change.old_index().and_then(|at| left.get(at)).copied();
        let theirs = change.new_index().and_then(|at| right.get(at)).copied();
        let (kind, text) = match (change.tag(), mine, theirs) {
            (ChangeTag::Equal, Some(mine), Some(theirs)) if length(mine) != length(theirs) => {
                (DiffKind::Same, mine)
            }
            (ChangeTag::Equal, _, theirs) => (DiffKind::Same, theirs.unwrap_or_default()),
            (ChangeTag::Delete, mine, _) => (DiffKind::Removed, mine.unwrap_or_default()),
            (ChangeTag::Insert, _, theirs) => (DiffKind::Added, theirs.unwrap_or_default()),
        };
        match spans.last_mut() {
            Some(last) if last.kind == kind => last.text.push_str(text),
            _ => spans.push(DiffSpan {
                kind,
                text: text.to_string(),
            }),
        }
    }
    spans
}

/// How many words [`diff`] marks as only one text's.
pub(crate) fn words_apart(left: &str, right: &str) -> u32 {
    if left == right {
        return 0;
    }
    let ((left, plain_left), (right, plain_right)) = (cut(left), cut(right));
    let (compared, with) = (strs(&plain_left), strs(&plain_right));
    let diff = TextDiff::from_slices(&compared, &with);
    let words = |pieces: &[&str], at: Range<usize>| {
        let pieces = pieces.get(at).unwrap_or_default().iter();
        pieces.filter(|piece| !piece.trim().is_empty()).count() as u32
    };
    let apart = diff.ops().iter().filter(|op| op.tag() != DiffTag::Equal);
    apart
        .map(|op| words(&left, op.old_range()) + words(&right, op.new_range()))
        .sum()
}

fn strs<'a>(words: &'a [Cow<'_, str>]) -> Vec<&'a str> {
    words.iter().map(AsRef::as_ref).collect()
}

/// Edit distance between `hypothesis` and `reference`: the insertions, deletions and
/// substitutions that turn one into the other. Counted sixty-four rows at a time (Myers 1999, in
/// blocks as Hyyrö 2003 gives it), since a whole transcript runs to a hundred thousand
/// characters and is scored again after each correction.
fn edits<T: Eq + Hash>(hypothesis: &[T], reference: &[T]) -> usize {
    let (h, r) = differing(hypothesis, reference);
    let (down, across) = if h.len() <= r.len() { (h, r) } else { (r, h) };
    let Some(last) = down.len().checked_sub(1) else {
        return across.len();
    };
    // Where each character or word stands in the shorter text: a bit for each place, kept for
    // the blocks of sixty-four places that hold it.
    let mut places: HashMap<&T, Vec<(usize, u64)>> = HashMap::new();
    for (at, item) in down.iter().enumerate() {
        let (block, bit) = (at / 64, 1u64 << (at % 64));
        let places = places.entry(item).or_default();
        match places.last_mut() {
            Some((of, bits)) if *of == block => *bits |= bit,
            _ => places.push((block, bit)),
        }
    }
    // The distance table's current column: whether each row is one more, or one less, than the
    // row above it.
    let last_block = last / 64;
    let mut column = vec![(u64::MAX, 0u64); last_block + 1];
    let mut distance = down.len();
    for item in across {
        let mut found = places.get(item).into_iter().flatten().peekable();
        // The row above the first is one more at each column.
        let (mut more_above, mut less_above) = (1u64, 0u64);
        for (block, (more, less)) in column.iter_mut().enumerate() {
            let same = found
                .next_if(|(of, _)| *of == block)
                .map_or(0, |(_, bits)| *bits);
            let across_same = same | less_above;
            let level = same | *less;
            let kept = ((across_same & *more).wrapping_add(*more) ^ *more) | across_same;
            let more_across = *less | !(kept | *more);
            let less_across = *more & kept;
            if block == last_block {
                let row = 1u64 << (last % 64);
                distance += usize::from(more_across & row != 0);
                distance -= usize::from(less_across & row != 0);
            }
            let (shifted_more, shifted_less) =
                (more_across << 1 | more_above, less_across << 1 | less_above);
            (more_above, less_above) = (more_across >> 63, less_across >> 63);
            *more = shifted_less | !(level | shifted_more);
            *less = shifted_more & level;
        }
    }
    distance
}

/// Two texts without what they begin and end alike with.
fn differing<'a, T: PartialEq>(a: &'a [T], b: &'a [T]) -> (&'a [T], &'a [T]) {
    let alike = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[alike..], &b[alike..]);
    let alike = a.iter().rev().zip(b.iter().rev());
    let alike = alike.take_while(|(x, y)| x == y).count();
    (&a[..a.len() - alike], &b[..b.len() - alike])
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
pub fn error_rate<T: Eq + Hash>(hypothesis: &[T], reference: &[T]) -> f64 {
    rate(edits(hypothesis, reference), reference.len())
}

/// Characters with runs of white space made one space: a line break the model kept or joined
/// is not a reading error, nor a curly quote for a straight one, nor an accent written apart from
/// its letter, nor a table's tags, which are no words of the page.
fn characters(text: &str) -> Vec<char> {
    words(text).join(" ").chars().collect()
}

fn words(text: &str) -> Vec<String> {
    let text = blanked(text);
    let words = text.split_whitespace();
    words.map(|word| plain(word).into_owned()).collect()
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
    /// Pages of the reference this set-up could not be scored on: a frozen one it did not read,
    /// or a part it cut otherwise in a recording whose reference is not whole.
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

    /// The distance counted cell by cell, as it is defined.
    fn cell_by_cell<T: PartialEq>(hypothesis: &[T], reference: &[T]) -> usize {
        let mut above: Vec<usize> = (0..=hypothesis.len()).collect();
        for (i, r) in reference.iter().enumerate() {
            let mut row = vec![i + 1];
            for (j, h) in hypothesis.iter().enumerate() {
                let turned = above[j] + usize::from(r != h);
                row.push(turned.min(above[j + 1] + 1).min(row[j] + 1));
            }
            above = row;
        }
        above[hypothesis.len()]
    }

    #[test]
    fn edits_counted_many_rows_at_a_time_are_those_counted_cell_by_cell() {
        // A small generator of the same letters at every run (xorshift).
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = |most: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % most
        };
        // Lengths on both sides of the blocks of sixty-four.
        for length in [0, 1, 2, 63, 64, 65, 127, 128, 129, 200] {
            for letters in [2, 5, 40] {
                let reference: Vec<u64> = (0..length).map(|_| next(letters)).collect();
                // A reading with a letter in eight lost, one in eight added, one in eight wrong.
                let mut read = Vec::new();
                for &letter in &reference {
                    match next(8) {
                        0 => {}
                        1 => read.extend([letter, next(letters)]),
                        2 => read.push(next(letters)),
                        _ => read.push(letter),
                    }
                }
                let other: Vec<u64> = (0..next(150)).map(|_| next(letters)).collect();
                for (a, b) in [(&read, &reference), (&reference, &read), (&other, &read)] {
                    assert_eq!(edits(a, b), cell_by_cell(a, b), "{a:?} {b:?}");
                }
            }
        }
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

    /// Two models read the same table: only the cells that differ are marked, however each
    /// writes the table, and no tag counts as a word misread.
    #[test]
    fn a_table_differs_by_its_cells_not_its_tags() {
        let left = "Écoles :\n<table><tr><th>Kayes</th><td>12</td><td></td></tr></table>";
        let right = "Écoles :\n<table border=\"1\">\n<tr><td>Kayes</td><td>14</td><td>9</td></tr>\n</table>";
        let spans = diff(left, right);
        let of = |kind: DiffKind| -> Vec<&str> {
            let texts = spans.iter().filter(|s| s.kind == kind);
            texts
                .map(|s| s.text.as_str())
                .filter(|t| !t.trim().is_empty())
                .collect()
        };
        assert_eq!(
            (of(DiffKind::Removed), of(DiffKind::Added)),
            (vec!["12"], vec!["14", "9"])
        );
        let of_left = spans.iter().filter(|s| s.kind != DiffKind::Added);
        let counted: usize = of_left.map(|s| s.text.encode_utf16().count()).sum();
        assert_eq!(counted, left.encode_utf16().count(), "{spans:?}");
        let same = right.replace("14", "12").replace(">9<", "><");
        assert_eq!((cer(left, &same), wer(left, &same)), (0.0, 0.0));
        assert_eq!(wer(left, "Écoles : Kayes 12"), 0.0);
        // One writes an entity where the other has the character.
        let left = "<table><tr><td>Gao &amp; l&#39;Air</td></tr></table> D&amp;S";
        let right = "<table><tr><td>Gao & l’Air</td></tr></table> D&S";
        let differ: Vec<DiffSpan> = diff(left, right);
        let differ: Vec<&str> = differ
            .iter()
            .filter(|s| s.kind != DiffKind::Same)
            .map(|s| s.text.as_str())
            .collect();
        assert_eq!(differ, ["D&amp;S", "D&S"]);
        assert_eq!(wer(left, right), 0.25);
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

    /// Only a word already written as two readings are compared is left as it stands.
    #[test]
    fn a_word_left_as_it_stands_is_what_it_would_be_made() {
        let as_they_stand = [
            "",
            "Bamako",
            "l'imam",
            "élève",
            "ɓaawo",
            "السلام",
            "\u{FEB3}\u{FEFC}م",
            "\u{AC00}",
        ];
        let made = [
            "e\u{301}le\u{300}ve",
            "ẹ\u{300}kọ",
            "l\u{2019}imam",
            "\u{201E}Gruß\u{201C}",
            "\u{2BC}ya",
            "&\u{34F}\u{34F}",
            "\u{34F}",
            "\u{1100}\u{1161}",
            "\u{212B}ngström",
            "\u{958}",
        ];
        for (words, left) in [(&as_they_stand[..], true), (&made[..], false)] {
            for word in words {
                let whole: String = word
                    .nfc()
                    .filter(|c| *c != JOINER)
                    .map(plain_quote)
                    .collect();
                let plain = plain(word);
                assert_eq!(plain, whole, "{word}");
                assert_eq!(matches!(plain, Cow::Borrowed(_)), left, "{word}");
            }
        }
    }

    #[test]
    fn the_words_apart_are_those_the_comparison_marks() {
        let texts = [
            "",
            "   ",
            "Bamako, le 3 mai 1957\n\nMonsieur le Gouverneur,",
            "Bamako,  le 5 mai 1957\nMonsieur le gouverneur ,",
            "l\u{2019}imam dit \u{201C}salam\u{201D} à l'e\u{301}cole",
            "L'imam dit \"salam\" à l'école de Kayes",
            "\u{34F} Bamako &\u{34F}\u{34F} mai mai 1957",
            "صدر العدد الأول في باماكو",
            "صدر العدد الثاني في باماكو",
        ];
        for left in texts {
            for right in texts {
                let spans = diff(left, right);
                let marked = spans.iter().filter(|s| s.kind != DiffKind::Same);
                let words: usize = marked.map(|s| s.text.split_whitespace().count()).sum();
                assert_eq!(words_apart(left, right) as usize, words, "{left} | {right}");
            }
        }
    }

    #[test]
    fn an_accent_in_one_character_or_two_is_the_same_reading() {
        let two = "Il a dit ro\u{301} : e\u{323}\u{300}ko\u{323}, non";
        let one = "Il a dit ró : ẹ\u{300}kọ, oui";
        assert_eq!(cer("ro\u{301} \u{F2}\u{323}", "ró ọ\u{300}"), 0.0);
        assert_eq!(wer("ro\u{301} \u{F2}\u{323}", "ró ọ\u{300}"), 0.0);
        for (left, right) in [(two, one), (one, two)] {
            let spans = diff(left, right);
            let of = |kind: DiffKind| spans.iter().filter(|s| s.kind == kind).count();
            assert_eq!((of(DiffKind::Removed), of(DiffKind::Added)), (1, 1));
            // The review counts the places of a difference in the left text.
            let of_left = spans.iter().filter(|s| s.kind != DiffKind::Added);
            let counted: usize = of_left.map(|s| s.text.encode_utf16().count()).sum();
            assert_eq!(counted, left.encode_utf16().count(), "{spans:?}");
        }
    }
}
