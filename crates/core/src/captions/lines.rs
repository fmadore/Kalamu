//! Imported subtitles as a transcript: cut into parts as a long recording is, each with its
//! cues as timed lines and a text of one paragraph per cue. The same cues, once the researcher
//! has corrected that text, keep their times as long as it keeps their paragraphs.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Cue;
use crate::result::CueMark;
use crate::{PieceRef, Segment, speakers};

/// About how long a part is, and how far from that its best place to begin is looked for.
const PART_MS: u64 = 10 * 60_000;
const SHORTEST_MS: u64 = PART_MS / 4 * 3;
const LONGEST_MS: u64 = PART_MS / 4 * 5;

/// A part of an imported transcript, as a model's answer for a part of a recording is.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub piece: PieceRef,
    /// The part's cues, their times counted from its start.
    pub lines: Vec<Segment>,
    pub text: String,
}

/// These cues cut into parts, in order: no cue is cut, nor moved to another's part, and a part
/// begins after the longest pause around its place.
pub fn parts(cues: &[Cue]) -> Vec<Part> {
    let starts = starts(cues);
    let last = cues.iter().map(|c| c.end_ms).max().unwrap_or_default();
    starts
        .iter()
        .enumerate()
        .map(|(index, &(from, start_ms))| {
            let next = starts.get(index + 1);
            let cues = &cues[from..next.map_or(cues.len(), |(to, _)| *to)];
            let lines: Vec<Segment> = cues
                .iter()
                .map(|cue| Segment {
                    start_ms: cue.start_ms - start_ms,
                    end_ms: cue.end_ms - start_ms,
                    speaker: cue.speaker.clone(),
                    text: cue.text.clone(),
                    cue: Some(CueMark {
                        number: cue.number,
                        id: cue.id.clone(),
                    }),
                })
                .collect();
            Part {
                piece: PieceRef::Segment {
                    index: index as u32,
                    start_ms,
                    end_ms: next.map_or(last, |(_, start_ms)| *start_ms),
                },
                text: text(&lines),
                lines,
            }
        })
        .collect()
}

/// The cue each part begins on, and when the part begins. A part begins only where every cue
/// before it in the file starts before every cue after: one written out of its place stays with
/// those around it.
fn starts(cues: &[Cue]) -> Vec<(usize, u64)> {
    let Some(first) = cues.iter().map(|c| c.start_ms).min() else {
        return Vec::new();
    };
    // From each cue on, the earliest start; before each, the latest start and the latest end.
    let mut earliest = vec![u64::MAX; cues.len()];
    let mut next = u64::MAX;
    for (i, cue) in cues.iter().enumerate().rev() {
        next = next.min(cue.start_ms);
        earliest[i] = next;
    }
    let mut before = Vec::with_capacity(cues.len());
    let mut latest = (0, 0);
    for cue in cues {
        before.push(latest);
        latest = (latest.0.max(cue.start_ms), latest.1.max(cue.end_ms));
    }
    // A recording's first part begins with it, unless the file's clock is another's.
    let mut from = if first < PART_MS { 0 } else { first };
    let mut out = vec![(0, from)];
    let mut at = 1;
    while latest.1.saturating_sub(from) > LONGEST_MS {
        let mut best: Option<(usize, u64)> = None;
        while at < cues.len() {
            let (start, end) = before[at];
            let length = earliest[at].saturating_sub(from);
            if start < earliest[at] && length >= SHORTEST_MS {
                if length > LONGEST_MS && best.is_some() {
                    break;
                }
                let pause = earliest[at].saturating_sub(end);
                if best.is_none_or(|(_, longest)| pause > longest) {
                    best = Some((at, pause));
                }
            }
            at += 1;
        }
        let Some((cut, _)) = best else {
            break;
        };
        from = earliest[cut];
        out.push((cut, from));
        at = cut + 1;
    }
    out
}

/// Cues as one text: a paragraph each, opened by the speaker's name where there is one, its
/// line breaks kept.
pub fn text(lines: &[Segment]) -> String {
    lines
        .iter()
        .map(|line| match &line.speaker {
            Some(speaker) => format!("{speaker}: {}", line.text),
            None => line.text.clone(),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Whether these lines are cues a file had, whose times and line breaks are the file's own.
pub fn are_cues(lines: &[Segment]) -> bool {
    lines.first().is_some_and(|line| line.cue.is_some())
}

/// How many paragraphs a correction has for how many subtitles, when they are not the same: its
/// words no longer say which stands where, and the subtitles' times are lost to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TimesLost {
    pub paragraphs: u32,
    pub subtitles: u32,
}

/// The cues with the researcher's correction: the corrected text's paragraphs in place of their
/// words, each with its cue's times and its name before a colon as the speaker. A correction
/// that no longer has one paragraph per cue has lost their times: which paragraph would go
/// where is not for Kalamu to guess.
pub fn as_corrected(lines: &[Segment], corrected: &str) -> Result<Vec<Segment>, TimesLost> {
    let paragraphs = paragraphs(corrected);
    if paragraphs.len() != lines.len() {
        return Err(TimesLost {
            paragraphs: paragraphs.len() as u32,
            subtitles: lines.len() as u32,
        });
    }
    let known: HashSet<&str> = lines.iter().filter_map(|l| l.speaker.as_deref()).collect();
    Ok(lines
        .iter()
        .zip(paragraphs)
        .map(|(line, paragraph)| {
            let (speaker, text) = match named(line, &paragraph, &known) {
                Some((speaker, words)) => (Some(speaker.to_string()), words.to_string()),
                None => (None, paragraph),
            };
            Segment {
                speaker,
                text,
                ..line.clone()
            }
        })
        .collect())
}

/// A text's paragraphs, their lines without the spaces around them.
fn paragraphs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for line in text.lines().map(str::trim) {
        match out.last_mut() {
            _ if line.is_empty() => open = false,
            Some(last) if open => {
                last.push('\n');
                last.push_str(line);
            }
            _ => {
                out.push(line.to_string());
                open = true;
            }
        }
    }
    out
}

/// The speaker a corrected paragraph opens on, and the words after: the cue's own, another of
/// the transcript's, or, for a cue that had one, a name written in its place. What stands before
/// a colon in the cue's own words is none.
fn named<'p>(
    line: &Segment,
    paragraph: &'p str,
    known: &HashSet<&str>,
) -> Option<(&'p str, &'p str)> {
    let after = |name: &str| {
        let words = paragraph
            .strip_prefix(name)?
            .trim_start()
            .strip_prefix(':')?;
        Some((&paragraph[..name.len()], words.trim_start()))
    };
    let label = |text: &str| {
        speakers::label_span(text)
            .filter(|(from, _)| *from == 0)
            .map(|(_, to)| to)
    };
    line.speaker
        .as_deref()
        .and_then(after)
        .or_else(|| known.iter().find_map(|name| after(name)))
        .or_else(|| {
            let name = &paragraph[..label(paragraph)?];
            let own = label(&line.text).map(|to| &line.text[..to]);
            (line.speaker.is_some() && own != Some(name)).then(|| after(name))?
        })
        .filter(|(_, words)| !words.is_empty())
}
