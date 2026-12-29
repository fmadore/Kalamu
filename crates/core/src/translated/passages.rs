//! A text and its translation cut into passages that can be told apart: a transcript's turns, a
//! page's paragraphs, or its lines where neither has a blank one.

use std::collections::HashSet;

use super::numbers::{self, Number};
use crate::snapshot::{self, Spans, Turn};
use crate::{Task, timed};

/// One passage: its words, and where they stand in the text.
#[derive(Debug, Clone)]
pub(super) struct Passage<'a> {
    pub words: &'a str,
    /// In bytes, then its length in characters.
    pub at: usize,
    pub chars: u32,
    pub numbers: Vec<Number<'a>>,
    /// What it shares with the passage that translates it: its numbers, and its names, which
    /// a translation keeps.
    pub marks: HashSet<String>,
}

impl<'a> Passage<'a> {
    fn of(text: &'a str, words: &'a str) -> Self {
        let numbers = numbers::numbers(words);
        let names = words.split(|c: char| !c.is_alphanumeric() && !matches!(c, '\'' | '’' | '-'));
        // A name begins with a capital, and so does a sentence's first word: hardly one of those
        // is the same in two languages.
        let names = names.filter(|word| {
            word.chars().next().is_some_and(char::is_uppercase) && word.chars().count() > 3
        });
        let marks = numbers.iter().flat_map(Number::values).cloned();
        Self {
            marks: marks.chain(names.map(str::to_lowercase)).collect(),
            at: words.as_ptr() as usize - text.as_ptr() as usize,
            chars: words.chars().count() as u32,
            words,
            numbers,
        }
    }
}

/// How a text is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cut {
    /// At each `[hh:mm:ss]`.
    Turns,
    /// At each blank line.
    Paragraphs,
    Lines,
}

fn cut(text: &str, how: Cut) -> Vec<Passage<'_>> {
    let (plain, parts) = snapshot::plain(text);
    let turns: Vec<Turn> = match how {
        Cut::Turns => snapshot::turns_of(Task::AudioTranscription, &plain, &parts),
        Cut::Paragraphs => snapshot::turns_of(Task::Translation, &plain, &parts),
        Cut::Lines => snapshot::turns_by_line(&plain, &parts),
    };
    let spans = Spans::of(text);
    let words = turns.iter().filter_map(|turn| spans.turn(turn));
    words.map(|words| Passage::of(text, words)).collect()
}

fn stamped(text: &str) -> bool {
    text.lines()
        .any(|line| timed::parse_stamp(line.trim()).is_some())
}

/// How many characters a text says, a transcript's times and speakers left aside.
pub(super) fn length(text: &str) -> usize {
    if stamped(text) {
        cut(text, Cut::Turns).iter().map(|p| p.chars as usize).sum()
    } else {
        text.trim().chars().count()
    }
}

/// The numbers a text says, a transcript's times left aside.
pub(super) fn numbers(text: &str) -> Vec<Number<'_>> {
    if stamped(text) {
        let turns = cut(text, Cut::Turns);
        turns.into_iter().flat_map(|turn| turn.numbers).collect()
    } else {
        numbers::numbers(text)
    }
}

/// The passages of an original and of its translation, cut alike as far as they can be.
pub(super) fn both<'a>(
    original: &'a str,
    translation: &'a str,
) -> (Vec<Passage<'a>>, Vec<Passage<'a>>) {
    if stamped(original) {
        // Lines that keep their times come back without them in the text.
        let how = if stamped(translation) {
            Cut::Turns
        } else {
            Cut::Lines
        };
        return (cut(original, Cut::Turns), cut(translation, how));
    }
    let paragraphs = |text| cut(text, Cut::Paragraphs);
    let (from, to) = (paragraphs(original), paragraphs(translation));
    if from.len() > 1 && to.len() > 1 {
        return (from, to);
    }
    // One of the two has no blank line: its lines may be its paragraphs. They are when they are
    // about as many as what they are set beside.
    let lines = |whole: &Vec<Passage<'a>>, text: &'a str| match whole.len() {
        1 => cut(text, Cut::Lines),
        _ => whole.clone(),
    };
    let (by_line, to_by_line) = (lines(&from, original), lines(&to, translation));
    let (a, b) = (by_line.len(), to_by_line.len());
    if a.min(b) > 1 && a.min(b) * 5 >= a.max(b) * 3 {
        (by_line, to_by_line)
    } else {
        (from, to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut_alike(original: &str, translation: &str) -> (Vec<String>, Vec<String>) {
        let words =
            |passages: Vec<Passage<'_>>| passages.iter().map(|p| p.words.to_string()).collect();
        let (from, to) = both(original, translation);
        (words(from), words(to))
    }

    #[test]
    fn paragraphs_are_told_by_their_blank_lines_or_else_by_their_lines() {
        let (from, to) = cut_alike("Un.\nDeux.\n\nTrois.", "One. Two.\n\nThree.");
        assert_eq!((from.len(), to.len()), (2, 2));
        assert_eq!(from[0], "Un.\nDeux.");
        // Neither has a blank line, and each line is translated by one.
        assert_eq!(cut_alike("Un.\nDeux.", "One.\nTwo.").0, ["Un.", "Deux."]);
        // The printed lines of a page, which its translation runs on, are no paragraphs.
        let page = "une ligne\nune autre\nune autre\nune autre\nla fin.";
        assert_eq!(cut_alike(page, "It runs on.\nThe end.").0, [page]);
        // The translation kept no blank line between its paragraphs.
        assert_eq!(cut_alike("Un.\n\nDeux.", "One.\nTwo.").1, ["One.", "Two."]);
    }

    #[test]
    fn a_transcripts_lines_are_read_without_their_times_and_speakers() {
        let original = "[00:00:05] Awa: Il est né en 1957.\n[00:01:15] Issa: Oui.";
        let (from, to) = cut_alike(original, "He was born in 1957.\nYes.");
        assert_eq!(from, ["Il est né en 1957.", "Oui."]);
        assert_eq!(to, ["He was born in 1957.", "Yes."]);
        let kept = "[00:00:05] Awa: He was born in 1957.\n[00:01:15] Issa: Yes.";
        assert_eq!(cut_alike(original, kept).1, to);
        let (passages, _) = both(original, kept);
        assert_eq!(&original[passages[1].at..], "Oui.");
    }

    #[test]
    fn a_passage_is_marked_by_its_numbers_and_its_names() {
        let (from, _) = both("Il vit Bobo-Dioulasso en ١٩٥٧, puis Le Caire.", "");
        let mut marks: Vec<_> = from[0].marks.iter().collect();
        marks.sort();
        assert_eq!(marks, ["1957", "bobo-dioulasso", "caire"]);
    }
}
