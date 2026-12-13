//! Entries that cite the document (`FieldKind::Cited`): a theme with its description, a
//! passage worth quoting with why it matters, each with one or more quotations of the text.
//!
//! The model is sent the text with its turns numbered ([`numbered`]) and answers, for each
//! quotation, the number of the turn and the words ([`read`] keeps them as [`Claim`]s, never
//! stored). [`cite`] then looks for the words in that turn, then in the turns nearest it, then in
//! any turn, forgiving only what a model changes when it copies ([`crate::snapshot::forgiving`]),
//! and keeps each one found as [`Evidence`]: where it stands in the text (an [`Anchor`]), the
//! text's own characters there, and the turn's speaker and times, copied from the turn and never
//! from the model. A quotation found nowhere is left out and counted, and an entry left with no
//! quotation is left out too: what is shown as someone's words is always theirs.
//!
//! The researcher's corrections are a layer over the model's answer, as for any field: an entry
//! edited or removed, a quotation removed, or one added from a passage they selected in the text
//! ([`edit_in`], [`evidence_at`]), marked as theirs and found in the text as any; never one
//! changed, nor one added that the text does not hold there ([`keeps_evidence_in`]).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::{Field, FieldAnswer, FieldKind, FieldValue, SchemaError, read_fields, render_fields};
use crate::PieceRef;
use crate::snapshot::{Anchor, SnapshotPart, Turn, forgiving, slice, turn_text};

pub mod consolidate;
mod edit;
mod request;
pub mod windows;
pub use edit::{CitedEdit, CitedError, edit, edit_in, keeps_evidence, keeps_evidence_in};
pub use request::{REQUEST, REQUEST_PASSAGES, is_transcript, page_of, part_request, request_for};
pub use windows::TurnWindows;

/// The property that holds an entry's quotations in the model's answer.
pub const QUOTES: &str = "quotes";
/// A quotation's turn number, as sent.
pub const TURN: &str = "turn";
/// A quotation's words.
pub const WORDS: &str = "words";

/// A field's entries with their quotations, as kept.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CitedValue {
    pub entries: Vec<CitedEntry>,
    /// The model's quotations that could not be found in the text, left out.
    #[serde(default)]
    pub left_out: u32,
    /// The model's entries left out because none of their quotations could be found (their
    /// quotations are counted in `left_out`).
    #[serde(default)]
    pub dropped: u32,
}

/// Maximum number of adjacent turns a model quotation may span.
pub const MAX_MODEL_QUOTE_TURNS: usize = 4;
/// Maximum number of adjacent turns a researcher-selected quotation may span.
pub const MAX_USER_QUOTE_TURNS: usize = 6;

/// One entry: its own fields' answers and its quotations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CitedEntry {
    pub answers: Vec<FieldAnswer>,
    #[serde(default)]
    pub evidence: Vec<Evidence>,
    /// True when the researcher created this entry themselves in the review.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub added: bool,
    /// The model's quotations before they are looked for in the text ([`cite`]). Never stored:
    /// an answer kept without being checked keeps no quotation at all.
    #[serde(skip)]
    #[ts(skip)]
    pub claims: Vec<Claim>,
}

impl CitedEntry {
    /// The entry on one line: its first field (a theme's name), or for an entry that is
    /// quotations alone (a document's passages) its quotations, each between quotation marks;
    /// `None` when it has neither.
    pub fn name(&self) -> Option<String> {
        match self.answers.first() {
            Some(first) => Some(first.value.joined()),
            None if self.evidence.is_empty() => None,
            None => Some(
                self.evidence
                    .iter()
                    .map(|e| format!("\"{}\"", e.quote))
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
        }
    }
}

/// A quotation as the model gave it: the turn (or turn range) it named and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// The starting turn's number as sent, from 1; `None` when the model gave none that reads as one.
    pub turn: Option<u32>,
    /// Optional ending turn number when a turn range was given (`"14-16"`).
    pub end_turn: Option<u32>,
    pub words: String,
}

/// A quotation found in the text. `CitedEvidence` in the interface, where the dictionary's
/// `Evidence` (the results that listed a form) has the name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "CitedEvidence")]
pub struct Evidence {
    /// Where it stands in the text read (the snapshot's, or the text file's), in characters.
    pub anchor: Anchor,
    /// The text's own characters between the anchor's ends.
    pub quote: String,
    /// The starting turn it lies in, numbered from 1 as the text was sent: the snapshot's
    /// `turns[turn - 1]`.
    pub turn: u32,
    /// Ending turn number (from 1) when a quotation spans multiple adjacent turns; `None` when
    /// it lies within a single turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub end_turn: Option<u32>,
    /// The turn's speaker (or first speaker when multi-turn), as named when the text was frozen.
    pub speaker: Option<String>,
    /// Ordered distinct speakers when a multi-turn quotation spans more than one speaker.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub speakers: Vec<String>,
    /// When the turn starts and ends on the recording's clock, when the text has times.
    #[ts(type = "number | null")]
    pub start_ms: Option<u64>,
    #[ts(type = "number | null")]
    pub end_ms: Option<u64>,
    /// The page it stands on, copied from the text's part when the text was read from pages (an
    /// extraction's, a correction's): with the anchor's offsets, where a passage of a document
    /// with no speakers or times is. `None` for a transcript, a text file and quotations kept
    /// before pages were.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page: Option<PieceRef>,
    /// Added by the researcher from a passage they selected in the text, in their corrections;
    /// never by a model. Found in the text as any quotation, its speaker and times the turn's.
    /// Left out when false, so quotations stored before it read the same.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub added: bool,
}

/// Checks a cited field's own fields: text, lists and choices, none named as the quotations
/// are. A cited field may have none, its entries then quotations alone.
pub(super) fn validate(fields: &[Field]) -> Result<(), SchemaError> {
    if fields.is_empty() {
        return Ok(());
    }
    if let Some(reserved) = fields.iter().find(|f| f.key == QUOTES) {
        return Err(SchemaError::ReservedName(reserved.label.trim().to_string()));
    }
    super::validate_fields(fields, true)
}

/// Reads the model's entries: each entry's fields as any fields are read, and its quotations
/// as claims, to be looked for in the text. Entries past the maximum are left out.
pub(super) fn read(
    raw: &Value,
    field: &Field,
    fields: &[Field],
    max: Option<u32>,
) -> Result<CitedValue, String> {
    let entries = raw
        .as_array()
        .ok_or_else(|| format!("\"{}\" is not a list", field.label))?;
    let mut out = Vec::new();
    for entry in entries {
        let answers = if fields.is_empty() {
            Vec::new()
        } else {
            read_fields(fields, entry)?
        };
        let quotes = entry
            .get(QUOTES)
            .and_then(Value::as_array)
            .ok_or_else(|| format!("an entry of \"{}\" has no quotations", field.label))?;
        let claims = quotes
            .iter()
            .filter_map(|q| {
                let words = q.get(WORDS).and_then(Value::as_str)?.trim().to_string();
                let (turn, end_turn) = parse_turn_range(q.get(TURN), q.get("end_turn"));
                (!words.is_empty()).then_some(Claim {
                    turn,
                    end_turn,
                    words,
                })
            })
            .collect();
        out.push(CitedEntry {
            answers,
            evidence: Vec::new(),
            added: false,
            claims,
        });
    }
    if let Some(max) = max {
        out.truncate(max as usize);
    }
    Ok(CitedValue {
        entries: out,
        left_out: 0,
        dropped: 0,
    })
}

/// The text read, with its parts and turns, in which quotations are looked for.
#[derive(Clone, Copy)]
pub struct CitedText<'a> {
    pub text: &'a str,
    pub parts: &'a [SnapshotPart],
    pub turns: &'a [Turn],
}

/// How many quotations the model gave, and how many were found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cited {
    pub given: u32,
    pub found: u32,
}

/// Looks for every claimed quotation of the cited fields in the text, keeps those found as
/// evidence and counts the others as left out; an entry left with no quotation is left out
/// too. The claims are used up.
pub fn cite(fields: &[Field], answers: &mut [FieldAnswer], doc: CitedText<'_>) -> Cited {
    let mut counted = Cited::default();
    for field in fields {
        if !matches!(field.kind, FieldKind::Cited { .. }) {
            continue;
        }
        let Some(FieldValue::Cited(value)) = answers
            .iter_mut()
            .find(|a| a.key == field.key)
            .map(|a| &mut a.value)
        else {
            continue;
        };
        let mut kept = Vec::new();
        for mut entry in std::mem::take(&mut value.entries) {
            for claim in std::mem::take(&mut entry.claims) {
                counted.given += 1;
                match place(doc, &claim) {
                    Some(evidence) => {
                        counted.found += 1;
                        if !entry.evidence.contains(&evidence) {
                            entry.evidence.push(evidence);
                        }
                    }
                    None => value.left_out += 1,
                }
            }
            if entry.evidence.is_empty() {
                value.dropped += 1;
            } else {
                kept.push(entry);
            }
        }
        value.entries = kept;
    }
    counted
}

/// Parses a turn number or range (`14`, `"[14]"`, `"14-16"`, `"14–16"`) and optional `end_turn`.
fn parse_turn_range(
    turn_val: Option<&Value>,
    end_val: Option<&Value>,
) -> (Option<u32>, Option<u32>) {
    let parse_one = |v: Option<&Value>| -> Option<u32> {
        match v? {
            Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
            Value::String(s) => s
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim()
                .parse()
                .ok(),
            _ => None,
        }
    };
    if let Some(Value::String(s)) = turn_val {
        let clean = s
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim();
        if let Some((a, b)) = clean.split_once('-').or_else(|| clean.split_once('–')) {
            let start = a.trim().parse::<u32>().ok();
            let end = b.trim().parse::<u32>().ok().or_else(|| parse_one(end_val));
            return (start, end);
        }
    }
    (parse_one(turn_val), parse_one(end_val))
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
    doc: CitedText<'_>,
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
        piece @ PieceRef::Page { .. } => Some(piece.clone()),
        _ => None,
    };
    let quote = slice(doc.text, start, end)?.to_string();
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
        added,
    })
}

fn match_turn_span(
    doc: CitedText<'_>,
    first_idx: usize,
    last_idx: usize,
    words: &str,
) -> Option<Evidence> {
    let first = &doc.turns[first_idx];
    let last = &doc.turns[last_idx];
    if !doc
        .parts
        .iter()
        .any(|p| p.start <= first.start && last.end <= p.end)
    {
        return None;
    }
    // 1) Try matching directly across raw text of the span (handles unlabelled paragraphs or
    // quotes that included speaker labels).
    if let Some(raw) = slice(doc.text, first.start, last.end)
        && let Some(&(from, to)) = forgiving::find(raw, words).first()
    {
        let start = first.start + from;
        let end = first.start + to;
        if start < first.end && end > last.start {
            return build_evidence(doc, first_idx, last_idx, start, end, false);
        }
    }
    // 2) Join each turn's words with a single space and map the match back to exact doc offsets.
    let mut joined = String::new();
    let mut map: Vec<(u32, u32, u32)> = Vec::with_capacity(last_idx - first_idx + 1);
    let mut cursor = 0u32;
    for (offset, turn) in doc.turns[first_idx..=last_idx].iter().enumerate() {
        let t_words = turn_text(doc.text, turn)?;
        if offset > 0 {
            joined.push(' ');
            cursor += 1;
        }
        let len = t_words.chars().count() as u32;
        joined.push_str(t_words);
        map.push((cursor, cursor + len, turn.start));
        cursor += len;
    }
    let &(from, to) = forgiving::find(&joined, words).first()?;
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
        return build_evidence(doc, first_idx, last_idx, doc_start, doc_end, false);
    }
    None
}

/// Where one claimed quotation stands: in the turn named, else in the turn nearest it that
/// holds it (the earlier of two as near), else in the first that does when no turn was named.
/// Checks single turns first, then bounded adjacent turn windows up to [`MAX_MODEL_QUOTE_TURNS`].
pub fn place(doc: CitedText<'_>, claim: &Claim) -> Option<Evidence> {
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
        && let Some(ev) = match_turn_span(doc, start_idx, end_idx, &claim.words)
    {
        return Some(ev);
    }
    for &i in &order {
        let turn = &doc.turns[i];
        let Some(words) = turn_text(doc.text, turn) else {
            continue;
        };
        let Some(&(from, to)) = forgiving::find(words, &claim.words).first() else {
            continue;
        };
        let (start, end) = (turn.start + from, turn.start + to);
        if let Some(ev) = build_evidence(doc, i, i, start, end, false) {
            return Some(ev);
        }
    }
    for span_len in 2..=MAX_MODEL_QUOTE_TURNS {
        for &i in &order {
            let j = i + span_len - 1;
            if j >= doc.turns.len() {
                continue;
            }
            if let Some(ev) = match_turn_span(doc, i, j, &claim.words) {
                return Some(ev);
            }
        }
    }
    None
}

/// The passage between characters `start` and `end` of the text as a quotation the researcher
/// added: its spaces at either end left out, within one part and spanning 1 to
/// [`MAX_USER_QUOTE_TURNS`] adjacent turns, its words the text's own and its speaker(s) and
/// times the turns'. `None` for a passage empty, outside the text, crossing parts, or spanning
/// too many turns.
pub fn evidence_at(doc: CitedText<'_>, start: u32, end: u32) -> Option<Evidence> {
    let chosen = slice(doc.text, start, end)?;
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
        return build_evidence(doc, i, i, start, end, true);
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
    build_evidence(doc, first, last, start, end, true)
}

/// The text as the model reads it: each turn on one line after its number in brackets
/// (counted from 1, as a translation's lines are), with its time and its speaker when known:
/// `[3] [00:04:12] Awa: what she said`.
pub fn numbered(text: &str, turns: &[Turn]) -> String {
    turns
        .iter()
        .enumerate()
        .filter_map(|(i, turn)| windows::numbered_line(text, turn, i))
        .collect::<Vec<_>>()
        .join(
            "
",
        )
}

/// Whether any of these fields cites the document.
pub fn has_cited(fields: &[Field]) -> bool {
    fields
        .iter()
        .any(|f| matches!(f.kind, FieldKind::Cited { .. }))
}

/// Who said a quotation and when, as the files show it: `Awa, 00:04:12`; for a multi-speaker
/// span `Interviewer, Awa, 00:04:12`; for a passage of a document read from pages, its page:
/// `page 3`; empty when none is known.
pub fn said_by(evidence: &Evidence) -> String {
    let mut out = if !evidence.speakers.is_empty() {
        evidence.speakers.join(", ")
    } else {
        evidence.speaker.clone().unwrap_or_default()
    };
    if let Some(ms) = evidence.start_ms {
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(&crate::result::clock(ms));
    }
    if let Some(page) = &evidence.page {
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(&format!("page {}", page.label()));
    }
    out
}

/// What was left out of a field's answer, as the files say it; `None` when nothing was.
pub fn left_out_note(value: &CitedValue) -> Option<String> {
    let mut notes = Vec::new();
    match value.left_out {
        0 => {}
        1 => notes.push("1 quotation could not be found in the text and was left out.".into()),
        n => notes.push(format!(
            "{n} quotations could not be found in the text and were left out."
        )),
    }
    match value.dropped {
        0 => {}
        1 => notes.push("1 entry was left out because none of its quotations was found.".into()),
        n => notes.push(format!(
            "{n} entries were left out because none of their quotations was found."
        )),
    }
    (!notes.is_empty()).then(|| notes.join(" "))
}

/// A cited field as plain text: its label, then each entry's fields and its quotations, one per
/// line, and what was left out.
pub(super) fn render(field: &Field, fields: &[Field], value: &FieldValue) -> String {
    let empty = CitedValue::default();
    let value = value.cited().unwrap_or(&empty);
    let mut blocks = vec![field.label.clone()];
    for entry in &value.entries {
        let mut lines = Vec::new();
        let own = render_fields(fields, &entry.answers);
        if !own.is_empty() {
            lines.push(own);
        }
        for evidence in &entry.evidence {
            let mut by = said_by(evidence);
            if evidence.added {
                by = [by.as_str(), "added by the researcher"]
                    .into_iter()
                    .filter(|b| !b.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
            }
            lines.push(if by.is_empty() {
                format!("\"{}\"", evidence.quote)
            } else {
                format!("\"{}\" ({by})", evidence.quote)
            });
        }
        blocks.push(lines.join("\n"));
    }
    if let Some(note) = left_out_note(value) {
        blocks.push(note);
    }
    blocks.join("\n\n")
}

/// Per cited field of a model's answer: its key, how many quotations the model gave (checked
/// against the text), how many were left out, and how many entries.
pub fn counts(fields: &[Field], answers: &[FieldAnswer]) -> Vec<(String, u32, u32, u32)> {
    fields
        .iter()
        .filter(|f| matches!(f.kind, FieldKind::Cited { .. }))
        .filter_map(|f| {
            let value = answers.iter().find(|a| a.key == f.key)?.value.cited()?;
            let kept: u32 = value.entries.iter().map(|e| e.evidence.len() as u32).sum();
            Some((
                f.key.clone(),
                kept + value.left_out,
                value.left_out,
                value.dropped,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests;
