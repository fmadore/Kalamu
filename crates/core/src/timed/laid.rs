//! A model's timed lines with the researcher's words in them.
//!
//! A model that gives its lines apart from its text (Whisper, Voxtral, OpenAI's) has its text
//! corrected as one run of words, and nothing in it says which line a word is from. It is still
//! the same words, most of them kept, so the correction is laid back on the lines by comparing
//! the two: a word kept is in the line it was in, and words written over others are shared out
//! over the lines those were in. Words added go with those beside them, and a sentence added
//! between two lines is a line of its own, in the silence there if there is one. Each line keeps
//! its times and its speaker under the researcher's words, of which none is left out; a paragraph
//! they began inside one is a line of its own, in its share of the time.
//!
//! **Who says a sentence that was added** is what the text shows: the speaker named at its
//! head; the one before it or after it on the same line of the text; no one when it stands on a
//! line of its own, since the model heard nobody say it.
//!
//! The word-by-word matching is the one that keeps a corrected page's words in their places
//! (`crates/engine/src/realign.rs`, ported from iwac-ai-pipelines); a line of speech holds many
//! words where a page's box holds one, so what is added has room there.

mod words;

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use similar::{Algorithm, DiffOp, capture_diff_slices};

use super::{close_ends, unspaced};
use crate::{Segment, speakers};
use words::{Break, Word, break_before, words};

/// The lines are told apart while at least one in this many of the correction's words is the
/// model's. Two texts that share nothing but their language have up to 18 words in 100 in
/// common, and up to 39 characters in 100 in a script whose words are not told apart (Khmer,
/// Lao, Burmese, Thai), where half are asked for.
const ONE_WORD_KEPT_IN: usize = 4;
const ONE_CHARACTER_KEPT_IN: usize = 2;
/// Lines that last no longer than this together are near enough, whatever was written over them.
const NEAR_MS: u64 = 30_000;
/// The time a character needs to be said and read.
const MS_PER_CHAR: u64 = 50;
/// The least silence that a sentence added between two lines has a time of its own in.
const SILENCE_MS: u64 = 1_000;

/// The lines with the words of `corrected`, in order; `None` when too few of the words are the
/// model's to tell which line the others are in. A line with no word left goes, and one that the
/// researcher gave to two speakers, or cut in two paragraphs, is cut there.
pub(super) fn on(lines: &[Segment], corrected: &str) -> Option<Vec<Segment>> {
    let mut lines = lines.to_vec();
    close_ends(&mut lines);
    let given: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .flat_map(|(at, line)| words(&line.text).into_iter().map(move |w| (at, w.letters)))
        .collect();
    let labels = labels(corrected, &lines, &given);
    let mut written = words(corrected);
    written.retain(|w| {
        !labels
            .iter()
            .any(|l| l.from <= w.from && w.from < l.words_at)
    });
    if written.is_empty() {
        return Some(Vec::new());
    }
    let begins = lines.iter().map(|l| l.start_ms).min()?;
    let ends = lines.iter().map(|l| l.end_ms).max()?;
    let mut same = matched(&given, &written);
    let kept = same.iter().flatten().count();
    let characters = written.iter().filter(|w| w.letters.starts_with(unspaced));
    let one_in = if characters.count() * 2 > written.len() {
        ONE_CHARACTER_KEPT_IN
    } else {
        ONE_WORD_KEPT_IN
    };
    if given.is_empty() || kept * one_in < written.len() && ends - begins > NEAR_MS {
        return None;
    }
    slide(corrected, &written, &mut same, given.len());
    let places = places(corrected, &lines, &given, &written, &same);
    let runs = runs(corrected, &lines, &labels, &written, &places);
    Some(timed(&lines, runs))
}

/// A speaker's name that the researcher wrote at the head of a line of the text.
struct Label<'t> {
    from: usize,
    /// Where the words after its colon begin.
    words_at: usize,
    name: &'t str,
}

/// The speakers named at the head of the text's lines: one of the transcript's own, one named
/// as a model does (`Speaker 2`), or a name that opens two lines or more and that the model did
/// not hear as often, which would make it words said. In a transcript without speakers, names
/// are only told once its first words have one: from there on, each says who speaks.
fn labels<'t>(text: &'t str, lines: &[Segment], given: &[(usize, String)]) -> Vec<Label<'t>> {
    let known: HashSet<&str> = lines.iter().filter_map(|l| l.speaker.as_deref()).collect();
    let mut found = Vec::new();
    let mut opening: HashMap<&str, usize> = HashMap::new();
    let mut at = 0;
    for line in text.split('\n') {
        if let Some((from, to)) = speakers::label_span(line)
            && let Some(colon) = line[to..].find(':')
        {
            let name = &line[from..to];
            *opening.entry(name).or_default() += 1;
            found.push(Label {
                from: at + from,
                words_at: at + to + colon + 1,
                name,
            });
        }
        at += line.len() + 1;
    }
    let heard = |name: &str| {
        let name = words(name);
        let same = |run: &&[(usize, String)]| {
            let said = run.iter().map(|(_, letters)| letters);
            said.eq(name.iter().map(|w| &w.letters))
        };
        given.windows(name.len().max(1)).filter(same).count()
    };
    let names: HashSet<&str> = opening
        .into_iter()
        .filter(|(name, times)| {
            known.contains(name)
                || speakers::is_given_label(name)
                || *times > 1 && heard(name) < *times
        })
        .map(|(name, _)| name)
        .collect();
    found.retain(|label| names.contains(label.name));
    let opens = |label: &Label<'_>| text[..label.from].trim().is_empty();
    if known.is_empty() && !found.first().is_some_and(opens) {
        found.clear();
    }
    found
}

/// For each of the `written` words, the one of the model's that it is.
fn matched(given: &[(usize, String)], written: &[Word]) -> Vec<Option<usize>> {
    let before: Vec<&str> = given.iter().map(|(_, w)| w.as_str()).collect();
    let after: Vec<&str> = written.iter().map(|w| w.letters.as_str()).collect();
    let mut same = vec![None; written.len()];
    for op in capture_diff_slices(Algorithm::Myers, &before, &after) {
        if let DiffOp::Equal {
            old_index,
            new_index,
            len,
        } = op
        {
            for i in 0..len {
                same[new_index + i] = Some(old_index + i);
            }
        }
    }
    same
}

/// The runs of words that are not the model's, with the place of the model's words that they
/// stand between: none there when they were added, those they were written over otherwise.
fn others(same: &[Option<usize>], given: usize) -> Vec<(Range<usize>, Range<usize>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while from < same.len() {
        if same[from].is_some() {
            from += 1;
            continue;
        }
        let to = same[from..].iter().position(Option::is_some);
        let to = to.map_or(same.len(), |n| from + n);
        let after = from
            .checked_sub(1)
            .and_then(|i| same[i])
            .map_or(0, |w| w + 1);
        let before = same.get(to).copied().flatten().unwrap_or(given);
        out.push((from..to, after..before));
        from = to;
    }
    out
}

/// Moves each run of added words to where it best begins. One that ends as the text before it
/// does could as well begin earlier, and one that begins as the text after it does later: a
/// sentence added before another that opens on the same word is that sentence, not its end with
/// the start of the next.
fn slide(text: &str, written: &[Word], same: &mut [Option<usize>], given: usize) {
    for (run, over) in others(same, given) {
        if !over.is_empty() {
            continue;
        }
        let word = |i: usize| written[i].letters.as_str();
        let good = |from: usize| {
            let edges = [from, from + run.len()];
            edges
                .map(|at| break_before(text, written, at) as u32)
                .iter()
                .sum::<u32>()
        };
        let mut best = run.start;
        let mut at = run.start;
        while let Some(last) = at.checked_sub(1)
            && same[last].is_some()
            && word(last) == word(last + run.len())
        {
            at = last;
            if good(at) > good(best) {
                best = at;
            }
        }
        at = run.start;
        while at + run.len() < written.len()
            && same[at + run.len()].is_some()
            && word(at) == word(at + run.len())
        {
            at += 1;
            if good(at) > good(best) {
                best = at;
            }
        }
        for i in (best..run.start).rev() {
            same.swap(i, i + run.len());
        }
        for i in run.start..best {
            same.swap(i, i + run.len());
        }
    }
}

/// Where a word is said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    In(usize),
    /// In a sentence added before the line `next`, inside it, or after the last; `by` is the line
    /// whose speaker says it, when the text tells.
    Added {
        next: usize,
        by: Option<usize>,
    },
}

/// The place of each of the `written` words, in the lines' order.
fn places(
    text: &str,
    lines: &[Segment],
    given: &[(usize, String)],
    written: &[Word],
    same: &[Option<usize>],
) -> Vec<Place> {
    let line = |word: usize| given[word].0;
    let mut out: Vec<Place> = same
        .iter()
        .map(|word| Place::In(word.map_or(0, line)))
        .collect();
    for (run, over) in others(same, given.len()) {
        let (from, to) = (run.start, run.end);
        if !over.is_empty() {
            for (words, at) in shared(text, written, &run, over.map(line)) {
                out[words].fill(Place::In(at));
            }
            continue;
        }
        let last = over.start.checked_sub(1).map(line);
        let next = (over.start < given.len()).then(|| line(over.start));
        let (opens, ends) = (
            break_before(text, written, from),
            break_before(text, written, to),
        );
        let alone = opens == Break::Line && ends == Break::Line;
        let place = if last == next && !alone || opens == Break::None || ends == Break::None {
            // With the words beside them: those after when they open a line of the text.
            let with_next = opens == Break::Line && !alone;
            let at = if with_next {
                next.or(last)
            } else {
                last.or(next)
            };
            Place::In(at.unwrap_or_default())
        } else {
            let voice = |line: Option<usize>| line.and_then(|l| lines[l].speaker.as_deref());
            Place::Added {
                next: next.unwrap_or(lines.len()),
                by: match (opens, ends) {
                    _ if alone => None,
                    (_, Break::Line) => last,
                    (Break::Line, _) => next,
                    _ => last.filter(|_| voice(last) == voice(next)),
                },
            }
        };
        out[run].fill(place);
    }
    out
}

/// The words of a run written over others, shared out over the lines those were in (`over`, a
/// line for each) by their number, each cut moved to the end of a line of the text or of a
/// sentence when there is one near.
fn shared(
    text: &str,
    written: &[Word],
    run: &Range<usize>,
    over: impl Iterator<Item = usize>,
) -> Vec<(Range<usize>, usize)> {
    let over: Vec<usize> = over.collect();
    let mut out: Vec<(Range<usize>, usize)> = Vec::new();
    let mut from = run.start;
    let mut before = 0;
    for line in over.chunk_by(|a, b| a == b) {
        before += line.len();
        let even = run.start + (run.len() * before).div_ceil(over.len()).min(run.len());
        let near = (run.len() / 4).clamp(1, 4);
        let to = (even.saturating_sub(near).max(from)..=(even + near).min(run.end))
            .filter(|_| before < over.len())
            .max_by_key(|&at| {
                let good = break_before(text, written, at);
                (good, std::cmp::Reverse(at.abs_diff(even)))
            })
            .unwrap_or(even)
            .max(from);
        out.push((from..to, line[0]));
        from = to;
    }
    out
}

/// Words said on end by one voice in one place.
struct Run {
    place: Place,
    speaker: Option<String>,
    text: String,
}

/// The words as runs, a paragraph the researcher began being one of its own. A speaker they
/// named holds until the next one is, or until the model heard someone else; one named at the
/// head of a sentence added on its own says it alone.
fn runs(
    text: &str,
    lines: &[Segment],
    labels: &[Label<'_>],
    written: &[Word],
    places: &[Place],
) -> Vec<Run> {
    let mut labels = labels.iter().peekable();
    let mut begins: Vec<(usize, Option<&str>)> = Vec::new();
    for (i, word) in written.iter().enumerate() {
        let mut named = None;
        while let Some(label) = labels.next_if(|l| l.words_at <= word.from) {
            named = Some(label.name);
        }
        let paragraph = |last: &Word| text[last.to..word.from].matches('\n').count() > 1;
        let begun = i.checked_sub(1).is_none_or(|last| {
            named.is_some() || places[i] != places[last] || paragraph(&written[last])
        });
        if begun {
            begins.push((i, named));
        }
    }
    let mut named: Option<(&str, Option<&str>)> = None;
    let mut out = Vec::with_capacity(begins.len());
    for (n, &(first, name)) in begins.iter().enumerate() {
        let end = begins.get(n + 1).map_or(written.len(), |(next, _)| *next);
        let place = places[first];
        let by = match place {
            Place::In(line) => Some(line),
            Place::Added { by, .. } => by,
        };
        let own = by.and_then(|line| lines[line].speaker.as_deref());
        if let Some(name) = name {
            named = Some((name, own));
        } else if by.is_some() {
            named = named.filter(|(_, voice)| *voice == own);
        }
        let holds = named
            .filter(|(_, voice)| *voice == own)
            .map(|(name, _)| name);
        let mut speaker = holds.or(own);
        let mut said = &text[written[first].from..written[end - 1].to];
        if speaker.is_none()
            && matches!(place, Place::Added { .. })
            && let Some((0, to)) = speakers::label_span(said)
            && let Some((_, words)) = said[to..].split_once(':')
            && !words.trim().is_empty()
        {
            (speaker, said) = (Some(&said[..to]), words);
        }
        out.push(Run {
            place,
            speaker: speaker.map(str::to_string),
            text: said.split_whitespace().collect::<Vec<_>>().join(" "),
        });
    }
    out
}

/// The runs that share a stretch of the recording, and the stretch: a line's, or a silence.
struct Stretch {
    line: Option<usize>,
    runs: Range<usize>,
    start_ms: u64,
    end_ms: u64,
}

/// The runs with their times: a line's own, shared by the length of what each says when it was
/// cut or a sentence was added where there is no silence to hold it, and the silence that a
/// sentence was added in. A line with more words than the model's, and than can be said in its
/// time, takes what they need of the silence after it, then of the one before.
fn timed(lines: &[Segment], runs: Vec<Run>) -> Vec<Segment> {
    let needs = |of: &Range<usize>| -> u64 {
        let said = &runs[of.clone()];
        said.iter().map(|run| length(&run.text)).sum::<u64>() * MS_PER_CHAR
    };
    let mut out: Vec<Stretch> = Vec::new();
    // Where the next stretch begins: sentences added before the first line, with no silence
    // there, are said in its time.
    let mut from = 0;
    let mut at = 0;
    for same in runs.chunk_by(|a, b| a.place == b.place) {
        at += same.len();
        let last = out.last_mut();
        let (line, start_ms, end_ms) = match same[0].place {
            Place::In(line) => match last {
                Some(last) if last.line == Some(line) => {
                    last.runs.end = at;
                    from = at;
                    continue;
                }
                _ => (Some(line), lines[line].start_ms, lines[line].end_ms),
            },
            Place::Added { next, .. } => {
                let need = needs(&(from..at));
                let room = need.min(SILENCE_MS);
                match (last, lines.get(next).map(|line| line.start_ms)) {
                    (Some(last), Some(next)) if next < last.end_ms + room => {
                        last.runs.end = at;
                        from = at;
                        continue;
                    }
                    (Some(last), next) => {
                        let end_ms = last.end_ms + need;
                        (
                            None,
                            last.end_ms,
                            next.map_or(end_ms, |next| next.min(end_ms)),
                        )
                    }
                    (None, Some(next)) if next < room => continue,
                    (None, next) => {
                        let end_ms = next.unwrap_or(need);
                        (None, end_ms.saturating_sub(need), end_ms)
                    }
                }
            }
        };
        out.push(Stretch {
            line,
            runs: from..at,
            start_ms,
            end_ms,
        });
        from = at;
    }
    for i in 0..out.len() {
        let after = out.get(i + 1).map(|next| next.start_ms);
        let before = i.checked_sub(1).map_or(0, |i| out[i].end_ms);
        let stretch = &mut out[i];
        let need = needs(&stretch.runs);
        let had = stretch
            .line
            .map_or(u64::MAX, |line| length(&lines[line].text));
        if need / MS_PER_CHAR <= had {
            continue;
        }
        if let Some(after) = after {
            stretch.end_ms = stretch.end_ms.max(after.min(stretch.start_ms + need));
        }
        let begins = stretch.end_ms.saturating_sub(need).max(before);
        stretch.start_ms = stretch.start_ms.min(begins);
    }
    let mut times = Vec::with_capacity(runs.len());
    for Stretch {
        runs: of,
        start_ms,
        end_ms,
        ..
    } in out
    {
        let whole = needs(&of).max(1);
        let mut said = 0;
        for i in of {
            let from = start_ms + (end_ms - start_ms) * said / whole;
            said += needs(&(i..i + 1));
            times.push((from, start_ms + (end_ms - start_ms) * said / whole));
        }
    }
    runs.into_iter()
        .zip(times)
        .map(|(run, (start_ms, end_ms))| Segment {
            start_ms,
            end_ms,
            speaker: run.speaker,
            text: run.text,
            cue: None,
        })
        .collect()
}

fn length(text: &str) -> u64 {
    text.chars().count() as u64
}

#[cfg(test)]
mod tests;
