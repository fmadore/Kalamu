//! Entries that cite the document (`FieldKind::Cited`): a theme with its description, a
//! passage worth quoting with why it matters, each with one or more quotations of the text.
//!
//! The model is sent the text with its turns numbered ([`numbered`]) and answers, for each
//! quotation, the number of the turn and the words ([`read`] keeps them as [`Claim`]s, never
//! stored). [`cite`] then looks for the words in that turn, then in the turns nearest it, then in
//! any turn ([`place`]), forgiving only what a model changes when it copies
//! ([`crate::snapshot::forgiving`]), and keeps each one found as [`Evidence`]: where it stands in
//! the text (an [`Anchor`]), the text's own characters there, and the turn's speaker and times,
//! copied from the turn and never from the model. A quotation found nowhere is left out and
//! counted, and an entry left with no quotation is left out too: what is shown as someone's words
//! is always theirs. What was left out is kept apart as the model gave it, an answer
//! ([`Unsupported`]) or the words of one kept (`rejected`), so that the researcher can see it.
//!
//! That words are in the text says nothing of what they show. Whether an entry's quotations
//! support it is the researcher's to say (`confirmed`), never a model's nor Kalamu's.
//!
//! The researcher's corrections are a layer over the model's answer, as for any field: an entry
//! edited, confirmed, removed or put back, a quotation removed, or one added from a passage they
//! selected in the text ([`edit_in`], [`evidence_at`]), marked as theirs and found in the text as
//! any; never one changed, nor one added that the text does not hold there
//! ([`keeps_evidence_in`]). An entry keeps its number through all of them ([`CitedEntry::id`]).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::{Field, FieldAnswer, FieldKind, FieldValue, SchemaError, read_fields, render_fields};
use crate::PieceRef;
use crate::snapshot::{Anchor, Turn};

pub mod consolidate;
mod edit;
pub mod links;
mod place;
mod request;
pub mod rows;
mod since;
pub mod windows;
pub use edit::{CitedEdit, CitedError, edit, edit_in, keeps_evidence, keeps_evidence_in};
pub(crate) use place::join;
pub use place::{CitedText, MAX_MODEL_QUOTE_TURNS, MAX_USER_QUOTE_TURNS, evidence_at, place};
pub use request::{REQUEST, REQUEST_PASSAGES, is_transcript, page_of, part_request, request_for};
pub use since::Since;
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
    /// Those entries, as the model gave them. None in an answer kept before Kalamu kept them,
    /// whatever `dropped` counts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Unsupported>>")]
    pub unsupported: Vec<Unsupported>,
    /// The last number given to an entry of the field ([`CitedEntry::id`]), so that one the
    /// researcher adds never takes the number of one removed. 0 in an answer kept before entries
    /// were numbered.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[ts(optional, as = "Option<u32>")]
    pub numbered: u32,
}

impl CitedValue {
    /// Numbers the entries of an answer kept before they were, in their order; nothing for any
    /// other.
    pub fn number(&mut self) {
        if self.numbered > 0 {
            return;
        }
        for (entry, id) in self.entries.iter_mut().zip(1..) {
            entry.id = id;
        }
        self.numbered = self.entries.len() as u32;
    }

    /// Keeps an entry whose quotations were looked for: among the entries when one was found,
    /// apart and counted when none was.
    fn keep(&mut self, entry: CitedEntry) {
        if entry.evidence.is_empty() {
            self.dropped += 1;
            self.unsupported.push(Unsupported {
                id: entry.id,
                answers: entry.answers,
                rejected: entry.rejected,
            });
        } else {
            self.entries.push(entry);
        }
    }
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// One entry: its own fields' answers and its quotations.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CitedEntry {
    /// The entry's number in its field, from 1 in the order the model gave them, those left out
    /// counted, and kept whatever is corrected: what a file names the entry by. 0 in an answer
    /// kept before entries were numbered ([`CitedValue::number`]).
    #[serde(default, skip_serializing_if = "is_zero")]
    #[ts(optional, as = "Option<u32>")]
    pub id: u32,
    pub answers: Vec<FieldAnswer>,
    #[serde(default)]
    pub evidence: Vec<Evidence>,
    /// Words the model gave for this entry beside its quotations, and that the text does not
    /// hold: the model's, never shown as the text's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub rejected: Vec<String>,
    /// The researcher read the quotations and says they support what the entry says, both as
    /// they stand: a change to either takes it back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub confirmed: bool,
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
    /// Whether the researcher vouches for the entry with its quotations: they said so, or wrote
    /// it. One left with no quotation has nothing to vouch for.
    pub fn is_confirmed(&self) -> bool {
        (self.confirmed || self.added) && !self.evidence.is_empty()
    }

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

/// An entry of the model's left out: none of the words it gave for it is in the text, or it gave
/// none. Kept as it gave it, for the researcher to see and to put back
/// ([`CitedEdit::PutBack`]).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Unsupported {
    /// Its number among the field's entries ([`CitedEntry::id`]).
    pub id: u32,
    pub answers: Vec<FieldAnswer>,
    /// The words the model gave as the text's, which are not: empty when it gave none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub rejected: Vec<String>,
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
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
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
    /// The words stand in several places, on other pages or in other turns, and the model did
    /// not say which: this is the place nearest the one it named, for the researcher to check.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub unsure: bool,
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
            claims,
            ..CitedEntry::default()
        });
    }
    if let Some(max) = max {
        out.truncate(max as usize);
    }
    Ok(CitedValue {
        entries: out,
        ..CitedValue::default()
    })
}

/// How many quotations the model gave, and how many were found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cited {
    pub given: u32,
    pub found: u32,
}

/// Looks for every claimed quotation of the cited fields in the text, keeps those found as
/// evidence and counts the others as left out; an entry left with no quotation is left out
/// too. What is left out is kept apart, as the model gave it. The claims are used up.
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
        value.number();
        for mut entry in std::mem::take(&mut value.entries) {
            for claim in std::mem::take(&mut entry.claims) {
                counted.given += 1;
                match place(doc, &claim) {
                    Some(evidence) => {
                        counted.found += 1;
                        join(&mut entry.evidence, evidence);
                    }
                    None => {
                        value.left_out += 1;
                        reject(&mut entry.rejected, claim.words);
                    }
                }
            }
            value.keep(entry);
        }
    }
    counted
}

/// Keeps words a model gave that the text does not hold, once.
fn reject(rejected: &mut Vec<String>, words: String) {
    if !rejected.contains(&words) {
        rejected.push(words);
    }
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

/// What the files write in the place of an entry's quotations when it has none: one put back by
/// the researcher, or whose last quotation they took out.
pub const NO_QUOTATION: &str = "No quotation of the text supports this entry.";

/// What the files say of an entry the researcher vouches for ([`CitedEntry::confirmed`]).
pub const CONFIRMED: &str = "Confirmed by the researcher.";

/// What was left out of a field's answer, as the files say it, the entries by their names; `None`
/// when nothing was.
pub fn left_out_note(value: &CitedValue) -> Option<String> {
    let mut notes = Vec::new();
    match value.left_out {
        0 => {}
        1 => notes.push("1 quotation could not be found in the text and was left out.".into()),
        n => notes.push(format!(
            "{n} quotations could not be found in the text and were left out."
        )),
    }
    let (unquoted, unfound): (Vec<&Unsupported>, Vec<&Unsupported>) = value
        .unsupported
        .iter()
        .partition(|u| u.rejected.is_empty());
    // One kept before Kalamu kept what it left out counts, and has no name.
    let unquoted_count = unquoted.len() as u32;
    let why = [
        (
            value.dropped.saturating_sub(unquoted_count),
            unfound,
            "none of its quotations was found",
            "none of their quotations was found",
        ),
        (
            unquoted_count,
            unquoted,
            "the model quoted nothing for it",
            "the model quoted nothing for them",
        ),
    ];
    for (count, entries, one, several) in why {
        let left_out = match count {
            0 => continue,
            1 => format!("1 entry was left out because {one}"),
            n => format!("{n} entries were left out because {several}"),
        };
        notes.push(match named(&entries) {
            // An answer's name is a sentence, with its own full stop.
            Some(names) if ends_a_sentence(&names) => format!("{left_out}: {names}"),
            Some(names) => format!("{left_out}: {names}."),
            None => format!("{left_out}."),
        });
    }
    (!notes.is_empty()).then(|| notes.join(" "))
}

fn ends_a_sentence(quoted: &str) -> bool {
    quoted.trim_end_matches('"').ends_with(['.', '!', '?', '…'])
}

/// The entries left out by what each says first, between quotation marks; `None` when none says
/// anything.
fn named(entries: &[&Unsupported]) -> Option<String> {
    let names: Vec<String> = entries
        .iter()
        .filter_map(|entry| entry.answers.first())
        .map(|first| first.value.joined())
        .filter(|name| !name.trim().is_empty())
        .map(|name| format!("\"{}\"", name.trim()))
        .collect();
    (!names.is_empty()).then(|| names.join("; "))
}

/// A cited field as plain text: its label, then each entry's fields that say something and its
/// quotations, one per line, and what was left out.
pub(super) fn render(field: &Field, fields: &[Field], value: &FieldValue) -> String {
    let empty = CitedValue::default();
    let value = value.cited().unwrap_or(&empty);
    let mut blocks = vec![field.label.clone()];
    for entry in &value.entries {
        let mut lines = Vec::new();
        let said: Vec<FieldAnswer> = entry
            .answers
            .iter()
            .filter(|a| a.reason.is_some() || !a.value.joined().trim().is_empty())
            .cloned()
            .collect();
        let own = render_fields(fields, &said);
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
        if entry.evidence.is_empty() {
            lines.push(NO_QUOTATION.to_string());
        } else if entry.confirmed {
            lines.push(CONFIRMED.to_string());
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

/// What an analysis that cites its text leaves for the researcher to settle, as they left it:
/// how many answers are set apart since no passage shows them, and how many entries have a
/// passage that stands in several places, not confirmed. One put back, or confirmed, is settled.
pub fn unsettled(answers: &[FieldAnswer]) -> (u32, u32) {
    let values = answers.iter().filter_map(|answer| answer.value.cited());
    values.fold((0, 0), |(left_out, unsure), value| {
        let entries = value.entries.iter();
        let doubtful = entries.filter(|e| !e.is_confirmed() && e.evidence.iter().any(|q| q.unsure));
        (
            left_out + value.unsupported.len() as u32,
            unsure + doubtful.count() as u32,
        )
    })
}

#[cfg(test)]
mod tests;
