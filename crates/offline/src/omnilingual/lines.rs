//! The words heard made into lines, then into running text. The model writes no punctuation, so
//! what tells one thing said from the next is a pause, or another voice.

use kalamu_core::Segment;

use crate::transcription::LINE_CHARS;
use crate::transcription::text::append;

/// A silence this long, in the recording, ends a line.
const PAUSE_MS: u64 = 1_000;

/// The lines `words` make: another at a change of voice or a pause of [`PAUSE_MS`], and one too
/// long for a subtitle cut at the longest pause of its second half.
pub(super) fn lines(words: &[Segment]) -> Vec<Segment> {
    let mut lines = Vec::new();
    for mut said in words.chunk_by(|word, next| !apart(word, next)) {
        while !said.is_empty() {
            let (line, rest) = said.split_at(cut(said));
            lines.extend(joined(line));
            said = rest;
        }
    }
    lines
}

/// Whether `next` begins another line than the one `line` ends, however short.
fn apart(line: &Segment, next: &Segment) -> bool {
    line.speaker != next.speaker || pause(line, next) >= PAUSE_MS
}

fn pause(before: &Segment, after: &Segment) -> u64 {
    after.start_ms.saturating_sub(before.end_ms)
}

/// How many of the words of `said`, one at least, its first line takes.
fn cut(said: &[Segment]) -> usize {
    let mut length = 0;
    let fit = said
        .iter()
        .take_while(|word| {
            length += word.text.chars().count();
            length <= LINE_CHARS
        })
        .count()
        .max(1);
    if fit == said.len() {
        return fit;
    }
    (fit / 2..=fit)
        .filter(|at| *at > 0)
        .max_by_key(|at| pause(&said[at - 1], &said[*at]))
        .unwrap_or(fit)
}

/// One line of `words`, from the first one's start to the last one's end.
fn joined(words: &[Segment]) -> Option<Segment> {
    let (first, last) = (words.first()?, words.last()?);
    let mut text = String::new();
    for word in words {
        append(&mut text, &word.text);
    }
    Some(Segment {
        start_ms: first.start_ms,
        end_ms: last.end_ms.max(first.start_ms),
        speaker: first.speaker.clone(),
        text: text.trim().to_owned(),
        cue: None,
    })
}

/// The lines as running text: another line of text where [`lines`] would begin one at a pause or
/// for a voice, those cut for their length run together.
pub(super) fn running_text(lines: &[Segment]) -> String {
    let mut text = String::new();
    let mut before: Option<&Segment> = None;
    for line in lines {
        if before.is_some_and(|before| apart(before, line)) {
            text.push('\n');
        }
        append(&mut text, &line.text);
        before = Some(line);
    }
    text
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Words of 300 ms, each after the silence given, as the model writes them.
    fn words(said: &[(u64, Option<&str>, &str)]) -> Vec<Segment> {
        let mut at = 0;
        said.iter()
            .map(|(silence, speaker, text)| {
                let start_ms = at + silence;
                at = start_ms + 300;
                Segment {
                    start_ms,
                    end_ms: at,
                    speaker: speaker.map(str::to_owned),
                    text: (*text).to_owned(),
                    cue: None,
                }
            })
            .collect()
    }

    fn texts(lines: &[Segment]) -> Vec<&str> {
        lines.iter().map(|line| line.text.as_str()).collect()
    }

    #[test]
    fn a_pause_or_another_voice_begins_a_line() {
        let said = words(&[
            (100, None, "ina"),
            (50, None, " zuwa"),
            (999, None, " gobe"),
            (1_000, None, " to"),
        ]);
        let made = lines(&said);
        assert_eq!(texts(&made), ["ina zuwa gobe", "to"]);
        assert_eq!((made[0].start_ms, made[0].end_ms), (100, 2_049));
        assert_eq!(running_text(&made), "ina zuwa gobe\nto");

        let said = words(&[
            (0, Some("Speaker 1"), "ina"),
            (50, Some("Speaker 1"), " zuwa"),
            (50, Some("Speaker 2"), " to"),
        ]);
        let made = lines(&said);
        assert_eq!(texts(&made), ["ina zuwa", "to"]);
        assert_eq!(made[1].speaker.as_deref(), Some("Speaker 2"));
        assert_eq!(running_text(&made), "ina zuwa\nto");
        assert!(lines(&[]).is_empty());
    }

    /// Thirty words of four letters are cut where the speaker breathed, and read as one text.
    #[test]
    fn a_long_line_is_cut_at_its_longest_pause() {
        let mut said = vec![(0, None, " daya"); 30];
        said[5].0 = 700;
        said[12].0 = 400;
        said[14].0 = 100;
        let made = lines(&words(&said));
        let lengths: Vec<usize> = made
            .iter()
            .map(|line| line.text.split(' ').count())
            .collect();
        // The pause before the sixth word is longer, and would leave a scrap.
        assert_eq!(lengths, [12, 16, 2]);
        assert!(
            made.iter()
                .all(|line| line.text.chars().count() <= LINE_CHARS)
        );
        assert_eq!(running_text(&made), ["daya"; 30].join(" "));
        // A word longer than a line stays whole.
        let long = "a".repeat(200);
        assert_eq!(texts(&lines(&words(&[(0, None, long.as_str())]))), [long]);
    }

    #[test]
    fn scripts_without_spaces_are_joined_without() {
        let said = words(&[
            (0, None, "我"),
            (0, None, "们"),
            (0, None, "好"),
            (0, None, " ok"),
        ]);
        let made = lines(&said);
        assert_eq!(texts(&made), ["我们好 ok"]);
        // The first word after a window's end has no space of its own.
        let said = words(&[(0, None, "ina"), (0, None, "zuwa")]);
        assert_eq!(texts(&lines(&said)), ["ina zuwa"]);
    }
}
