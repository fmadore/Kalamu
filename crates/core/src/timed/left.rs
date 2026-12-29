//! A transcript's timed lines as the researcher left them: what subtitles, a table, a
//! translation, the review and the search read once a text has been corrected.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{laid, timed_lines};
use crate::{Segment, Task, aligned, captions};

/// Why a correction's lines have no times any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TimesLost {
    /// It has so many paragraphs for so many lines, where a paragraph for each is what says which
    /// stands where: a file's subtitles, or the lines of a translated transcript.
    Paragraphs { paragraphs: u32, lines: u32 },
    /// Too few of a model's words are left in it to tell which line the others are in.
    Rewritten,
}

/// The `lines` that came apart from a text (a model's, a subtitle file's, or those of a
/// translated transcript) with the researcher's correction of that text, each keeping its times.
pub fn as_left(task: Task, lines: &[Segment], corrected: &str) -> Result<Vec<Segment>, TimesLost> {
    let joined_or_split = |paragraphs: usize| TimesLost::Paragraphs {
        paragraphs: paragraphs as u32,
        lines: lines.len() as u32,
    };
    if lines.is_empty() {
        Ok(Vec::new())
    } else if task == Task::Translation {
        aligned::as_corrected(lines, corrected).map_err(joined_or_split)
    } else if captions::lines::are_cues(lines) {
        captions::lines::as_corrected(lines, corrected).map_err(joined_or_split)
    } else {
        // Times the researcher wrote at the head of the text's lines are the ones meant.
        let own = timed_lines(corrected);
        match own.is_empty() {
            true => laid::on(lines, corrected).ok_or(TimesLost::Rewritten),
            false => Ok(own),
        }
    }
}

/// A piece's timed lines as the review plays them and the search finds them: those that came
/// apart from its text ([`as_left`]), or, of a transcription whose model wrote `[hh:mm:ss]` into
/// it, those the text says. `text` is the piece's as the researcher left it, whether or not it
/// was `corrected`.
pub fn lines_left(
    task: Task,
    lines: &[Segment],
    text: &str,
    corrected: bool,
) -> Result<Vec<Segment>, TimesLost> {
    match (lines.is_empty(), corrected) {
        (true, _) if task == Task::AudioTranscription => Ok(timed_lines(text)),
        (false, true) => as_left(task, lines, text),
        _ => Ok(lines.to_vec()),
    }
}
