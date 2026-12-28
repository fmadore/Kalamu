//! Bringing together the answers of a text read in parts ([`super::windows`]): one call over
//! what every part found, which writes the answer for the whole text.
//!
//! The parts' quotations are already found in the text and kept as [`Evidence`]. They are sent
//! to the model numbered once (`Q1`, `Q2`…), the same quotation found by two parts that overlap
//! numbered once, and the model answers each entry with the numbers of its quotations, never
//! with words ([`schema`]). Kalamu then puts back each number's evidence as the part kept it
//! ([`resolve`]): the step can group, order and leave out quotations, never change or add one. A
//! number it does not know (words written in its place, a number past the last) is left out and
//! counted, as a quotation not found in the text is.
//!
//! What the parts left out is not sent: an answer with no quotation found goes with the whole
//! answer's own ([`super::Unsupported`]), and words the text does not hold follow the quotations
//! they were given with, to the entry that has them.

use serde_json::{Map, Value, json};

use super::{CitedEntry, CitedValue, Evidence, QUOTES, Unsupported, join, reject};
use crate::{AnalysisSchema, Field, FieldAnswer, FieldKind, FieldValue, PieceRef};

/// The label of an entry's quotations in the step's answer.
const QUOTES_LABEL: &str = "Quotations";

/// The fields the step answers in: the set-up's own, each field of entries that cite the text
/// answered with its entries' fields and the numbers of their quotations in `quotes`.
pub fn schema(fields: &AnalysisSchema) -> AnalysisSchema {
    AnalysisSchema {
        fields: fields
            .fields
            .iter()
            .map(|field| match &field.kind {
                FieldKind::Cited {
                    fields: own, max, ..
                } => {
                    let mut own = own.clone();
                    own.push(Field {
                        key: QUOTES.into(),
                        label: QUOTES_LABEL.into(),
                        instructions: "The numbers of the quotations that show this entry, such \
                                       as \"Q12\", taken from the parts' quotations: only numbers, \
                                       never words."
                            .into(),
                        kind: FieldKind::List { max: None },
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    });
                    let most = max
                        .map(|m| format!(" At most {m} entries, the most important first."))
                        .unwrap_or_default();
                    Field {
                        kind: FieldKind::Entries { fields: own },
                        instructions: format!("{}{most}", field.instructions.trim()),
                        ..field.clone()
                    }
                }
                _ => field.clone(),
            })
            .collect(),
    }
}

/// What the parts found, as the step reads it, and each quotation by its number.
pub struct Findings {
    /// The parts' answers and the quotations, as JSON text.
    pub input: String,
    /// The quotations in the order numbered: `Q1` is the first.
    pub evidence: Vec<Evidence>,
    /// Per field of entries that cite the text, by key: what the parts left out, carried into
    /// the whole answer.
    pub carried: Vec<(String, Carried)>,
}

/// What the parts left out of a field.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carried {
    /// How many quotations and entries.
    pub left_out: u32,
    pub dropped: u32,
    /// The entries, each once though two parts that overlap gave it.
    pub unsupported: Vec<Unsupported>,
    /// The words the text does not hold that an entry kept gave beside its quotations, with
    /// those quotations' places in [`Findings::evidence`].
    pub rejected: Vec<(Vec<usize>, Vec<String>)>,
}

/// One part read: its piece (its turns) and its answers.
pub struct PartRead<'a> {
    pub piece: &'a PieceRef,
    pub answers: &'a [FieldAnswer],
}

/// The step's input: each part's turns and answers, its quotations by number, the turns no part
/// could read, and the quotations themselves with their turn, speaker and time, or page.
pub fn findings(fields: &[Field], parts: &[PartRead<'_>], unread: &[(u32, u32)]) -> Findings {
    let mut evidence: Vec<Evidence> = Vec::new();
    let mut carried: Vec<(String, Carried)> = Vec::new();
    let mut read = Vec::new();
    for (n, part) in parts.iter().enumerate() {
        let mut answers = Map::new();
        for field in fields {
            let Some(answer) = part.answers.iter().find(|a| a.key == field.key) else {
                continue;
            };
            let value = match (&field.kind, answer.value.cited()) {
                (FieldKind::Cited { .. }, Some(cited)) => {
                    let at = match carried.iter().position(|(k, _)| k == &field.key) {
                        Some(at) => at,
                        None => {
                            carried.push((field.key.clone(), Carried::default()));
                            carried.len() - 1
                        }
                    };
                    let left = &mut carried[at].1;
                    left.left_out += cited.left_out;
                    left.dropped += cited.dropped;
                    for entry in &cited.unsupported {
                        let same = |u: &Unsupported| {
                            u.answers == entry.answers && u.rejected == entry.rejected
                        };
                        if left.unsupported.iter().any(same) {
                            left.dropped = left.dropped.saturating_sub(1);
                        } else {
                            left.unsupported.push(entry.clone());
                        }
                    }
                    let mut entries = Vec::new();
                    for entry in &cited.entries {
                        let places = numbered_in(&mut evidence, &entry.evidence);
                        entries.push(entry_value(entry, &places));
                        if !entry.rejected.is_empty() {
                            left.rejected.push((places, entry.rejected.clone()));
                        }
                    }
                    Value::Array(entries)
                }
                _ => serde_json::to_value(&answer.value).unwrap_or(Value::Null),
            };
            answers.insert(field.key.clone(), value);
        }
        let turns = match part.piece {
            PieceRef::Turns { first, last, .. } => format!("{first}-{last}"),
            other => other.label(),
        };
        read.push(json!({ "part": n + 1, "turns": turns, "answers": answers }));
    }
    let quotations: Map<String, Value> = evidence
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let mut q = Map::new();
            q.insert("turn".into(), json!(e.turn));
            if let Some(speaker) = &e.speaker {
                q.insert("speaker".into(), json!(speaker));
            }
            if let Some(ms) = e.start_ms {
                q.insert("time".into(), json!(crate::result::clock(ms)));
            }
            // A document's passage, by its page, so the step can order and weigh them.
            if let Some(page) = &e.page {
                q.insert("page".into(), json!(page.label()));
            }
            q.insert("words".into(), json!(e.quote));
            (id(i), Value::Object(q))
        })
        .collect();
    let mut input = Map::new();
    input.insert("parts".into(), Value::Array(read));
    input.insert("quotations".into(), Value::Object(quotations));
    if !unread.is_empty() {
        input.insert(
            "turns_not_read".into(),
            json!(
                unread
                    .iter()
                    .map(|(f, l)| format!("{f}-{l}"))
                    .collect::<Vec<_>>()
            ),
        );
    }
    Findings {
        input: serde_json::to_string_pretty(&Value::Object(input)).unwrap_or_default(),
        evidence,
        carried,
    }
}

/// The places of an entry's quotations among all of them, each added the first time it is met.
/// A quotation two parts found is one, and sure when either is.
fn numbered_in(evidence: &mut Vec<Evidence>, own: &[Evidence]) -> Vec<usize> {
    own.iter()
        .map(
            |e| match evidence.iter().position(|known| known.anchor == e.anchor) {
                Some(at) => {
                    evidence[at].unsure &= e.unsure;
                    at
                }
                None => {
                    evidence.push(e.clone());
                    evidence.len() - 1
                }
            },
        )
        .collect()
}

/// An entry as the step reads it: its own answers, and its quotations by number.
fn entry_value(entry: &CitedEntry, places: &[usize]) -> Value {
    let mut out = Map::new();
    for answer in &entry.answers {
        out.insert(
            answer.key.clone(),
            serde_json::to_value(&answer.value).unwrap_or(Value::Null),
        );
    }
    let ids: Vec<Value> = places.iter().map(|&at| json!(id(at))).collect();
    out.insert(QUOTES.into(), Value::Array(ids));
    Value::Object(out)
}

fn id(index: usize) -> String {
    format!("Q{}", index + 1)
}

/// The place of a quotation's number in the list (`Q12`, `q12`, `12`, `[Q12]` → 11); `None`
/// for anything else, words included.
fn index_of(id: &str) -> Option<usize> {
    let id = id
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    let digits = id.strip_prefix(['Q', 'q']).unwrap_or(id);
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse::<usize>().ok()?.checked_sub(1)
}

/// How many quotation numbers the step gave, and how many it gave that Kalamu knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Resolved {
    pub given: u32,
    pub found: u32,
}

/// The step's answer in the set-up's own fields: each entry's quotations put back from their
/// numbers as the parts kept them, a number not known left out and counted, a quotation lying
/// inside another of the same entry kept once (the longer), and an entry left with none left
/// out and counted, before those the parts had left out. Every other field is kept as the step
/// answered it.
pub fn resolve(fields: &[Field], answers: &mut [FieldAnswer], findings: &Findings) -> Resolved {
    let mut counted = Resolved::default();
    for field in fields {
        let FieldKind::Cited { max, .. } = &field.kind else {
            continue;
        };
        let Some(answer) = answers.iter_mut().find(|a| a.key == field.key) else {
            continue;
        };
        let carried = findings
            .carried
            .iter()
            .find(|(k, _)| k == &field.key)
            .map(|(_, carried)| carried.clone())
            .unwrap_or_default();
        let mut value = CitedValue {
            left_out: carried.left_out,
            ..CitedValue::default()
        };
        let mut rejected = carried.rejected;
        let entries: Vec<Vec<FieldAnswer>> = answer.value.entries().to_vec();
        value.numbered = entries.len() as u32;
        for (mut own, id) in entries.into_iter().zip(1..) {
            let ids: Vec<String> = match own.iter().position(|a| a.key == QUOTES) {
                Some(at) => match own.remove(at).value {
                    FieldValue::List(ids) => ids,
                    FieldValue::Text(id) => vec![id],
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            let mut entry = CitedEntry {
                id,
                answers: own,
                ..CitedEntry::default()
            };
            let mut places = Vec::new();
            for id in ids {
                counted.given += 1;
                let at = index_of(&id);
                let Some((at, evidence)) = at.and_then(|at| Some((at, findings.evidence.get(at)?)))
                else {
                    value.left_out += 1;
                    // Words written in a number's place.
                    if at.is_none() && id.split_whitespace().nth(1).is_some() {
                        reject(&mut entry.rejected, id.trim().to_string());
                    }
                    continue;
                };
                counted.found += 1;
                places.push(at);
                join(&mut entry.evidence, evidence.clone());
            }
            // The first entry to have a quotation has what was given beside it.
            rejected.retain(|(with, words)| {
                let here = with.iter().any(|at| places.contains(at));
                if here {
                    for words in words {
                        reject(&mut entry.rejected, words.clone());
                    }
                }
                !here
            });
            value.keep(entry);
        }
        // The parts' own, numbered after the step's.
        value.dropped += carried.dropped;
        for mut entry in carried.unsupported {
            value.numbered += 1;
            entry.id = value.numbered;
            value.unsupported.push(entry);
        }
        if let Some(max) = max {
            value.entries.truncate(*max as usize);
        }
        answer.value = FieldValue::Cited(value);
    }
    counted
}

#[cfg(test)]
mod tests;
