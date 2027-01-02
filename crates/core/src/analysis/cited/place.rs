//! Where a quotation stands in the text read: the words a model gives looked for in the turn it
//! named, then in the turns nearest it, then across a few turns in a row ([`place`]), and a
//! passage the researcher selected ([`evidence_at`]).
//!
//! What is found is the text's own, its page, speaker and times with it. Where the turn named does
//! not hold the words and several places do, the nearest is kept and said to be unsure
//! ([`Evidence::unsure`]): the model did not say which, so Kalamu does not pretend to know.

use super::{Claim, Evidence, page_of};
use crate::PieceRef;
use crate::snapshot::forgiving::Quote;
use crate::snapshot::{Anchor, SnapshotPart, Spans, Turn};

/// Maximum number of adjacent turns a model quotation may span.
pub const MAX_MODEL_QUOTE_TURNS: usize = 4;
/// Maximum number of adjacent turns a researcher-selected quotation may span.
pub const MAX_USER_QUOTE_TURNS: usize = 6;

/// The text read, with its parts and turns, in which quotations are looked for.
#[derive(Clone, Copy)]
pub struct CitedText<'a> {
    pub text: &'a str,
    pub parts: &'a [SnapshotPart],
    pub turns: &'a [Turn],
}

/// The text read, ready for many quotations to be looked for in it.
pub(super) struct Placing<'a> {
    doc: CitedText<'a>,
    spans: Spans<'a>,
}

impl<'a> Placing<'a> {
    pub(super) fn of(doc: CitedText<'a>) -> Self {
        let spans = Spans::of(doc.text);
        Self { doc, spans }
    }
}

fn distinct_speakers(turns: &[Turn]) -> (Option<String>, Vec<String>) {
    let mut list: Vec<String> = Vec::new();
    for t in turns {
        if let Some(s) = &t.speaker
            && !s.trim().is_empty()
            && !list.iter().any(|existing| existing == s)
        {
            list.push(s.clone());
        }
    }
    let first = list.first().cloned();
    let multi = if list.len() > 1 { list } else { Vec::new() };
    (first, multi)
}

fn build_evidence(
    Placing { doc, spans }: &Placing<'_>,
    first_idx: usize,
    last_idx: usize,
    start: u32,
    end: u32,
    added: bool,
) -> Option<Evidence> {
    let part = doc
        .parts
        .iter()
        .position(|p| p.start <= start && end <= p.end)?;
    let page = match &doc.parts[part].piece {
        piece @ (PieceRef::Page { .. } | PieceRef::Chapter { .. }) => Some(piece.clone()),
        _ => None,
    };
    let quote = spans.slice(start, end)?.to_string();
    let first = &doc.turns[first_idx];
    let last = &doc.turns[last_idx];
    let (speaker, speakers) = distinct_speakers(&doc.turns[first_idx..=last_idx]);
    Some(Evidence {
        anchor: Anchor {
            part: part as u32,
            start,
            end,
        },
        quote,
        turn: first_idx as u32 + 1,
        end_turn: (last_idx > first_idx).then_some(last_idx as u32 + 1),
        speaker,
        speakers,
        start_ms: first.start_ms,
        end_ms: last.end_ms.or(first.end_ms),
        page,
        unsure: false,
        added,
    })
}

fn match_turn_span(
    placing: &Placing<'_>,
    first_idx: usize,
    last_idx: usize,
    words: &Quote,
) -> Option<Evidence> {
    let Placing { doc, spans } = placing;
    let first = &doc.turns[first_idx];
    let last = &doc.turns[last_idx];
    // Told before the turns' words are put together, as most turns hold none of a quotation's.
    let raw = spans.slice(first.start, last.end);
    if raw.is_some_and(|raw| !words.may_be_in(raw)) {
        return None;
    }
    if !doc
        .parts
        .iter()
        .any(|p| p.start <= first.start && last.end <= p.end)
    {
        return None;
    }
    // 1) Try matching directly across raw text of the span (handles unlabelled paragraphs or
    // quotes that included speaker labels).
    if let Some(raw) = raw
        && let Some(&(from, to)) = words.find(raw).first()
    {
        let start = first.start + from;
        let end = first.start + to;
        if start < first.end && end > last.start {
            return build_evidence(placing, first_idx, last_idx, start, end, false);
        }
    }
    // 2) Join each turn's words with a single space and map the match back to exact doc offsets.
    let mut joined = String::new();
    let mut map: Vec<(u32, u32, u32)> = Vec::with_capacity(last_idx - first_idx + 1);
    let mut cursor = 0u32;
    for (offset, turn) in doc.turns[first_idx..=last_idx].iter().enumerate() {
        let t_words = spans.turn(turn)?;
        if offset > 0 {
            joined.push(' ');
            cursor += 1;
        }
        let len = t_words.chars().count() as u32;
        joined.push_str(t_words);
        map.push((cursor, cursor + len, turn.start));
        cursor += len;
    }
    let &(from, to) = words.find(&joined).first()?;
    let doc_start = map
        .iter()
        .find_map(|&(js, je, ts)| (from >= js && from < je).then(|| ts + (from - js)))
        .or_else(|| {
            // If match began on the separator space before a turn, start at that turn.
            map.iter()
                .find(|&&(js, _, _)| js > from)
                .map(|&(_, _, ts)| ts)
        })?;
    let doc_end = map.iter().rev().find_map(|&(js, je, ts)| {
        if to > js && to <= je {
            Some(ts + (to - js))
        } else {
            None
        }
    })?;
    if doc_start < first.end && doc_end > last.start && doc_end > doc_start {
        return build_evidence(placing, first_idx, last_idx, doc_start, doc_end, false);
    }
    None
}

/// Where one claimed quotation stands in a text read for it alone ([`place_in`]).
pub fn place(doc: CitedText<'_>, claim: &Claim) -> Option<Evidence> {
    place_in(&Placing::of(doc), claim)
}

/// Where one claimed quotation stands: in the turn named, else in the turn nearest it that
/// holds it (the earlier of two as near), else in the first that does when no turn was named.
/// Checks single turns first, then bounded adjacent turn windows up to [`MAX_MODEL_QUOTE_TURNS`].
/// Marked unsure when it is not where the model said (the turn, or its page) and the words stand
/// elsewhere too.
pub(super) fn place_in(placing: &Placing<'_>, claim: &Claim) -> Option<Evidence> {
    let Placing { doc, spans } = placing;
    let quote = Quote::of(&claim.words);
    let named = claim
        .turn
        .and_then(|n| n.checked_sub(1))
        .map(|n| n as usize)
        .filter(|&n| n < doc.turns.len());
    let mut order: Vec<usize> = (0..doc.turns.len()).collect();
    if let Some(n) = named {
        order.sort_by_key(|&i| (i.abs_diff(n), i));
    }
    // If an explicit multi-turn range was requested, try it first.
    if let (Some(start_idx), Some(end_t)) = (named, claim.end_turn)
        && let Some(end_idx) = end_t.checked_sub(1).map(|n| n as usize)
        && end_idx > start_idx
        && end_idx < doc.turns.len()
        && end_idx - start_idx < MAX_MODEL_QUOTE_TURNS
        && let Some(ev) = match_turn_span(placing, start_idx, end_idx, &quote)
    {
        return Some(ev);
    }
    let page = claim.turn.and_then(|n| page_of(doc.parts, doc.turns, n));
    let within = order.iter().filter_map(|&i| {
        let turn = &doc.turns[i];
        let &(from, to) = quote.find(spans.turn(turn)?).first()?;
        let found = build_evidence(placing, i, i, turn.start + from, turn.start + to, false)?;
        let as_named = named == Some(i) || (page.is_some() && found.page == page);
        Some((as_named, found))
    });
    if let Some(found) = nearest(within) {
        return Some(found);
    }
    (2..=MAX_MODEL_QUOTE_TURNS).find_map(|span| {
        nearest(order.iter().filter_map(|&i| {
            let last = i + span - 1;
            if last >= doc.turns.len() {
                return None;
            }
            let found = match_turn_span(placing, i, last, &quote)?;
            Some((named.is_some_and(|n| i <= n && n <= last), found))
        }))
    })
}

/// The first of the places that hold a quotation's words, nearest first, each with whether it is
/// where the model said: marked unsure when it is not, and another place gives it another page,
/// or another turn in a text with no pages.
fn nearest(mut places: impl Iterator<Item = (bool, Evidence)>) -> Option<Evidence> {
    let (as_named, mut first) = places.next()?;
    if !as_named {
        first.unsure = places.any(|(_, other)| match (&first.page, &other.page) {
            (Some(here), Some(there)) => here != there,
            _ => first.turn != other.turn,
        });
    }
    Some(first)
}

/// Adds a quotation to an entry's, once: one that lies inside another of theirs is the same
/// passage, and the longer is kept. A place the model named is sure whatever the other said.
pub(crate) fn join(evidence: &mut Vec<Evidence>, one: Evidence) {
    let holds = |outer: &Evidence, inner: &Evidence| {
        outer.anchor.start <= inner.anchor.start && inner.anchor.end <= outer.anchor.end
    };
    if let Some(known) = evidence.iter_mut().find(|known| holds(known, &one)) {
        known.unsure &= one.unsure;
        return;
    }
    let sure = evidence.iter().any(|e| holds(&one, e) && !e.unsure);
    evidence.retain(|e| !holds(&one, e));
    evidence.push(Evidence {
        unsure: one.unsure && !sure,
        ..one
    });
}

/// The passage between characters `start` and `end` of the text as a quotation the researcher
/// added: its spaces at either end left out, within one part and spanning 1 to
/// [`MAX_USER_QUOTE_TURNS`] adjacent turns, its words the text's own and its speaker(s) and
/// times the turns'. `None` for a passage empty, outside the text, crossing parts, or spanning
/// too many turns.
pub fn evidence_at(doc: CitedText<'_>, start: u32, end: u32) -> Option<Evidence> {
    let placing = Placing::of(doc);
    let chosen = placing.spans.slice(start, end)?;
    let lead = chosen.chars().take_while(|c| c.is_whitespace()).count() as u32;
    let trail = chosen
        .chars()
        .rev()
        .take_while(|c| c.is_whitespace())
        .count() as u32;
    let (start, end) = (start + lead, end.checked_sub(trail)?);
    if end <= start {
        return None;
    }
    let _part = doc
        .parts
        .iter()
        .position(|p| p.start <= start && end <= p.end)?;
    if let Some(i) = doc
        .turns
        .iter()
        .position(|t| t.start <= start && end <= t.end)
    {
        return build_evidence(&placing, i, i, start, end, true);
    }
    let first = doc
        .turns
        .iter()
        .position(|t| t.start <= start && start < t.end)?;
    let last = doc
        .turns
        .iter()
        .rposition(|t| t.start < end && end <= t.end)?;
    if last < first || last - first >= MAX_USER_QUOTE_TURNS {
        return None;
    }
    build_evidence(&placing, first, last, start, end, true)
}

#[cfg(test)]
mod tests;
