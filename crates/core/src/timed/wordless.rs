//! Where a transcript says nothing for a long while: a silence of the recording, or speech the
//! model left out without a word of it (#687). Only the times of the lines tell, so a transcript
//! without any is not judged.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::unspaced;
use crate::Segment;

/// The least a stretch without words lasts to be told of. People talking stop for seconds, and
/// for half a minute at the most.
pub const WORDLESS_MS: u64 = 60_000;

/// The longest a letter takes to say, at a very slow pace: five a second, or two in a script
/// written without spaces, whose letters are syllables or words.
const MS_PER_LETTER: u64 = 200;
const MS_PER_UNSPACED: u64 = 500;
/// A line said this many times faster than that has an end that is not its own: the times a model
/// wrote into its text say when a line begins, and the last is given a few seconds.
const TOO_FAST: u64 = 5;

/// A stretch of a piece of a recording in which its transcript says nothing, from the start of
/// the piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Wordless {
    #[ts(type = "number")]
    pub from_ms: u64,
    #[ts(type = "number")]
    pub to_ms: u64,
}

impl Wordless {
    pub fn lasts_ms(&self) -> u64 {
        self.to_ms.saturating_sub(self.from_ms)
    }
}

/// The stretches of [`WORDLESS_MS`] or more in which no word is said, in a transcript of a piece
/// that lasts `length_ms`, when that is known: before the first line, between two, and after the
/// last. None for a transcript with no line, which is told of as empty.
pub fn wordless(lines: &[Segment], length_ms: Option<u64>) -> Vec<Wordless> {
    wordless_for(WORDLESS_MS, lines, length_ms)
}

/// As [`wordless`], for stretches of `least_ms` or more.
pub fn wordless_for(least_ms: u64, lines: &[Segment], length_ms: Option<u64>) -> Vec<Wordless> {
    let mut lines: Vec<&Segment> = lines.iter().filter(|l| !l.text.trim().is_empty()).collect();
    if lines.iter().all(|l| l.start_ms == 0 && l.end_ms == 0) {
        return Vec::new();
    }
    lines.sort_by_key(|line| line.start_ms);
    let starts = lines.iter().skip(1).map(|line| line.start_ms);
    let nexts: Vec<Option<u64>> = starts.map(Some).chain([length_ms]).collect();
    let mut out = Vec::new();
    let mut said_until = 0;
    let mut told = |from_ms: u64, to_ms: u64| {
        if to_ms.saturating_sub(from_ms) >= least_ms {
            out.push(Wordless { from_ms, to_ms });
        }
    };
    for (line, next) in lines.iter().zip(nexts) {
        told(said_until, line.start_ms);
        // What is heard instead of words, `[music]` or `[silence]`, lasts until they begin again.
        let ends = match is_note(&line.text) {
            true => next.unwrap_or(line.end_ms).max(line.end_ms),
            false => words_end(line),
        };
        said_until = said_until.max(ends);
    }
    told(said_until, length_ms.unwrap_or_default());
    out
}

/// Whether a line is a note in its brackets rather than words.
fn is_note(text: &str) -> bool {
    let text = text.trim();
    let within = |open: char, close: char| {
        let inside = text.strip_prefix(open).and_then(|t| t.strip_suffix(close));
        inside.is_some_and(|t| !t.contains([open, close]))
    };
    within('[', ']') || within('(', ')')
}

/// When the last word of a line is said, at the latest: at its end, or sooner when its letters
/// cannot have lasted until then, a line being often closed where the next begins, however far
/// that is.
fn words_end(line: &Segment) -> u64 {
    let letters = line.text.chars().filter(|c| c.is_alphanumeric());
    let slowest: u64 = letters
        .map(|c| match unspaced(c) {
            true => MS_PER_UNSPACED,
            false => MS_PER_LETTER,
        })
        .sum();
    let at_most = line.start_ms + slowest;
    match line.end_ms >= line.start_ms + slowest / TOO_FAST {
        true => at_most.min(line.end_ms),
        false => at_most,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    fn line(start_ms: u64, end_ms: u64, text: &str) -> Segment {
        Segment {
            start_ms,
            end_ms,
            speaker: None,
            text: text.into(),
            cue: None,
        }
    }

    fn told(lines: &[Segment], length_ms: Option<u64>) -> Vec<(u64, u64)> {
        let found = wordless(lines, length_ms);
        found.iter().map(|w| (w.from_ms, w.to_ms)).collect()
    }

    #[test]
    fn a_minute_without_a_word_is_told_wherever_it_is() {
        let lines = [
            line(MIN, MIN + 4_000, "Nous sommes arrivés à Bobo-Dioulasso."),
            line(MIN + 5_000, MIN + 7_000, "C'était en 1957."),
            line(5 * MIN, 5 * MIN + 2_000, "Voilà, c'est tout."),
        ];
        assert_eq!(
            told(&lines, Some(12 * MIN)),
            [
                (0, MIN),
                (MIN + 7_000, 5 * MIN),
                (5 * MIN + 2_000, 12 * MIN)
            ]
        );
        // The end of a recording whose length is not known is not judged.
        assert_eq!(told(&lines, None).len(), 2);
        // A second less is no more than a pause.
        let near = [
            line(59_000, 60_000, "Bonjour."),
            line(119_000, 119_500, "Oui."),
        ];
        assert_eq!(told(&near, Some(179_000)), []);
        assert_eq!(told(&near, Some(179_500)), [(119_500, 179_500)]);
    }

    /// Lines that overlap, or that come out of order, hide no silence and make none.
    #[test]
    fn two_voices_at_once_leave_no_gap() {
        let long = "mot ".repeat(400);
        let lines = [
            line(0, 4 * MIN, &long),
            line(30_000, 31_000, "Oui."),
            line(4 * MIN + 10_000, 4 * MIN + 12_000, "Merci."),
        ];
        assert_eq!(told(&lines, Some(4 * MIN + 30_000)), []);
        let turned = [lines[2].clone(), lines[0].clone(), lines[1].clone()];
        assert_eq!(told(&turned, Some(4 * MIN + 30_000)), []);
    }

    /// The times a model writes into its text say when a line begins, and it is closed where the
    /// next does: what tells is how little it says.
    #[test]
    fn a_line_that_says_little_does_not_last_until_the_next() {
        let stamped = |text: &str| crate::timed::timed_lines(text);
        let lines = stamped("[00:00:00] Bonjour à tous.\n[00:04:00] Je continue.");
        assert_eq!(told(&lines, Some(4 * MIN + 30_000)), [(2_400, 4 * MIN)]);
        // Three minutes of speech under one time are three minutes of speech, the last line's too.
        let sermon = "Mes frères et mes sœurs, ".repeat(100);
        let lines = stamped(&format!("[00:00:00] {sermon}\n[00:03:00] {sermon}"));
        assert_eq!(told(&lines, Some(6 * MIN)), []);
        // Four hundred characters of Chinese take that long too.
        let chinese = "我们今天在这里谈一谈".repeat(40);
        let lines = stamped(&format!("[00:00:00] {chinese}\n[00:03:00] 谢谢"));
        assert_eq!(told(&lines, None), []);
        // A line with no end of its own.
        let open = [line(1_000, 0, "Bonjour à tous."), line(4 * MIN, 0, "Fin.")];
        assert_eq!(told(&open, Some(4 * MIN)), [(3_400, 4 * MIN)]);
    }

    /// Music, or a silence the model wrote down, is not speech left out.
    #[test]
    fn what_the_model_heard_instead_of_words_is_no_gap() {
        let stamped = |text: &str| crate::timed::timed_lines(text);
        let lines = stamped("[00:00:01] Écoutez.\n[00:00:03] [musique]\n[00:03:00] (silence)");
        assert_eq!(told(&lines, Some(6 * MIN)), []);
        let lines = stamped("[00:00:01] [rires] Écoutez [inaudible]\n[00:03:00] Voilà.");
        assert_eq!(told(&lines, None).len(), 1);
    }

    #[test]
    fn a_transcript_without_times_or_words_is_not_judged() {
        assert_eq!(told(&[], Some(12 * MIN)), []);
        assert_eq!(told(&[line(0, 0, "Bonjour.")], Some(12 * MIN)), []);
        assert_eq!(told(&[line(3_000, 9_000, "  ")], Some(12 * MIN)), []);
    }
}
