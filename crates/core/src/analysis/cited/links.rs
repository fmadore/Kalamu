//! Each answer of a cited field with each of its passages, one by one, as a table lists them,
//! and the answers with none to show: what the exports write, one row per answer and passage.
//!
//! An answer and a passage each have an identifier that stays the same from one export to the
//! next, in another job that reused the answer and on the computer of someone who opened the
//! project's file: an answer's is made from the text read, from the reading that gave it (its
//! model and when it answered) and from the entry's number ([`CitedEntry::id`]), never from what
//! the answer says, which the researcher may correct; a passage's from the text read and the
//! place it stands at, so that a passage two answers share is one.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use super::{CitedEntry, CitedValue, Evidence};
use crate::fingerprint::sha256_hex;
use crate::snapshot::Anchor;
use crate::{Field, FieldAnswer, FieldKind};

/// How many characters of a SHA-256 name an answer or a passage.
const ID: usize = 12;

/// What an analysis answered of one text, as the researcher left it and as the model gave it.
#[derive(Debug, Clone, Copy)]
pub struct Answers<'a> {
    pub fields: &'a [Field],
    /// The answers as the researcher left them.
    pub left: &'a [FieldAnswer],
    /// The model's own, where the researcher corrected any; the same as `left` otherwise.
    pub model: &'a [FieldAnswer],
    /// SHA-256 of the text read.
    pub text_sha256: &'a str,
    /// What tells this reading from another of the same text: the model and when it answered.
    pub reading: &'a str,
    /// The researcher marked the whole answer as reviewed.
    pub reviewed: bool,
    /// The passages the text's source no longer holds as they were read ([`super::Since`]).
    pub changed: &'a [Anchor],
}

/// Who wrote what an answer says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerBy<'a> {
    Model,
    /// The model's, corrected by the researcher: with what the model had answered, when the
    /// entry it answered can still be told (one kept before entries were numbered, and changed
    /// beyond recognition, cannot).
    Corrected(Option<&'a [FieldAnswer]>),
    /// The researcher's own.
    Researcher,
}

impl AnswerBy<'_> {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Corrected(_) => "corrected",
            Self::Researcher => "researcher",
        }
    }
}

/// How far the researcher vouches for an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vouched {
    /// They said that its passages support it, or wrote it.
    Confirmed,
    /// They reviewed the document's answers as a whole, and said nothing of this one.
    Reviewed,
    NotReviewed,
}

impl Vouched {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Reviewed => "reviewed",
            Self::NotReviewed => "not_reviewed",
        }
    }
}

/// One answer: what it says, whose it is, and its passages.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer<'a> {
    pub id: String,
    pub field: &'a Field,
    /// The entry's own fields, the answer itself first.
    pub own: &'a [Field],
    pub answers: &'a [FieldAnswer],
    pub by: AnswerBy<'a>,
    pub vouched: Vouched,
    /// The passages kept, each with its identifier; none for an answer no words of the text
    /// show.
    pub passages: Vec<Passage<'a>>,
    /// Why it has none, or what else the model gave for it.
    pub problem: Option<Problem>,
    /// The words the model gave as the text's, which are not.
    pub rejected: &'a [String],
}

/// A passage that supports an answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Passage<'a> {
    pub id: String,
    pub evidence: &'a Evidence,
    /// The text it was read from says otherwise there now.
    pub changed: bool,
}

/// What an answer lacks. That a passage is found says that its words are the text's, never that
/// they show the answer: whether they do is the researcher's to say ([`Vouched`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Left out: the model quoted nothing for it.
    NoPassage,
    /// Left out: nothing the model quoted for it is in the text.
    NotInText,
    /// Kept by the researcher with no passage: put back, written by them, or its last one taken
    /// out.
    NoneLeft,
    /// Kept with a passage; other words the model quoted for it are not in the text.
    SomeNotInText,
}

impl Problem {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NoPassage => "no_passage",
            Self::NotInText => "not_in_text",
            Self::NoneLeft => "none_left",
            Self::SomeNotInText => "some_not_in_text",
        }
    }
}

impl<'a> Answers<'a> {
    /// Every answer of the cited fields, in the order of the fields: those kept, then those left
    /// out.
    pub fn all(&self) -> Vec<Answer<'a>> {
        self.fields
            .iter()
            .filter_map(|field| match &field.kind {
                FieldKind::Cited { fields: own, .. } => Some((field, own.as_slice())),
                _ => None,
            })
            .flat_map(|(field, own)| self.of_field(field, own))
            .collect()
    }

    fn of_field(&self, field: &'a Field, own: &'a [Field]) -> Vec<Answer<'a>> {
        let value = |answers: &'a [FieldAnswer]| -> Option<&'a CitedValue> {
            answers
                .iter()
                .find(|a| a.key == field.key)
                .and_then(|a| a.value.cited())
        };
        let Some(left) = value(self.left) else {
            return Vec::new();
        };
        let model = value(self.model);
        let id = |number: u32| self.answer_id(&field.key, number);
        let origins = origins(left, model);
        let kept = left.entries.iter().zip(origins).map(|(entry, origin)| {
            let (number, theirs) = origin;
            let by = match theirs {
                _ if entry.added => AnswerBy::Researcher,
                Some(theirs) if theirs == entry.answers => AnswerBy::Model,
                theirs => AnswerBy::Corrected(theirs),
            };
            Answer {
                id: id(number),
                field,
                own,
                answers: &entry.answers,
                by,
                vouched: self.vouched(entry),
                passages: entry.evidence.iter().map(|e| self.passage(e)).collect(),
                problem: match (entry.evidence.is_empty(), entry.rejected.is_empty()) {
                    (true, _) => Some(Problem::NoneLeft),
                    (false, false) => Some(Problem::SomeNotInText),
                    (false, true) => None,
                },
                rejected: &entry.rejected,
            }
        });
        let apart = left.unsupported.iter().map(|entry| Answer {
            id: id(entry.id),
            field,
            own,
            answers: &entry.answers,
            by: AnswerBy::Model,
            vouched: self.whole(),
            passages: Vec::new(),
            problem: Some(if entry.rejected.is_empty() {
                Problem::NoPassage
            } else {
                Problem::NotInText
            }),
            rejected: &entry.rejected,
        });
        kept.chain(apart).collect()
    }

    fn vouched(&self, entry: &CitedEntry) -> Vouched {
        if entry.is_confirmed() {
            Vouched::Confirmed
        } else {
            self.whole()
        }
    }

    fn whole(&self) -> Vouched {
        if self.reviewed {
            Vouched::Reviewed
        } else {
            Vouched::NotReviewed
        }
    }

    fn answer_id(&self, field: &str, number: u32) -> String {
        id(&[
            "answer",
            self.text_sha256,
            self.reading,
            field,
            &number.to_string(),
        ])
    }

    fn passage(&self, evidence: &'a Evidence) -> Passage<'a> {
        let Anchor { part, start, end } = &evidence.anchor;
        Passage {
            id: id(&[
                "passage",
                self.text_sha256,
                &part.to_string(),
                &start.to_string(),
                &end.to_string(),
            ]),
            evidence,
            changed: self.changed.contains(&evidence.anchor),
        }
    }
}

/// Each entry's number, and what the model had answered in its place: told by the number, or,
/// where the model's answer was kept before entries had one, by what the entry says, else by a
/// passage of the model's it still holds. Those are numbered in the model's order, and an entry
/// neither tells, after them.
fn origins<'a>(
    left: &CitedValue,
    model: Option<&'a CitedValue>,
) -> Vec<(u32, Option<&'a [FieldAnswer]>)> {
    let place = |at: usize| left.entries[at].id.max(at as u32 + 1);
    let Some(model) = model else {
        return (0..left.entries.len())
            .map(|at| (place(at), None))
            .collect();
    };
    if model.numbered > 0 {
        let kept = model.entries.iter().map(|e| (e.id, &e.answers));
        let apart = model.unsupported.iter().map(|u| (u.id, &u.answers));
        let theirs: BTreeMap<u32, &[FieldAnswer]> = kept
            .chain(apart)
            .map(|(id, answers)| (id, answers.as_slice()))
            .collect();
        let told = |e: &CitedEntry| (e.id, theirs.get(&e.id).copied());
        return left.entries.iter().map(told).collect();
    }
    let theirs = &model.entries;
    let mut from: Vec<Option<usize>> = vec![None; left.entries.len()];
    // What says the same first, so that an entry changed is not taken for the one beside it
    // that quotes the same passage.
    for (at, entry) in left.entries.iter().enumerate() {
        from[at] = (0..theirs.len()).find(|n| {
            !entry.added && !from.contains(&Some(*n)) && theirs[*n].answers == entry.answers
        });
    }
    // Then the one whose passages it holds the most of, and the fewest of whose are gone.
    for (at, entry) in left.entries.iter().enumerate() {
        if from[at].is_some() {
            continue;
        }
        from[at] = (0..theirs.len())
            .filter(|n| !from.contains(&Some(*n)))
            .map(|n| {
                let own = &theirs[n].evidence;
                let held = own.iter().filter(|e| entry.evidence.contains(e)).count();
                (held, Reverse(own.len() - held), Reverse(n))
            })
            .filter(|(held, ..)| *held > 0)
            .max()
            .map(|(_, _, Reverse(n))| n);
    }
    let after = model.entries.len() as u32;
    from.iter()
        .enumerate()
        .map(|(at, from)| match from {
            Some(n) => (*n as u32 + 1, Some(model.entries[*n].answers.as_slice())),
            None => (after + place(at), None),
        })
        .collect()
}

/// An identifier made from what a thing is, each part apart from the next.
fn id(parts: &[&str]) -> String {
    let mut id = sha256_hex(parts.join("\n").as_bytes());
    id.truncate(ID);
    id
}

/// Between two fields told in one line, whose values may hold semicolons and full stops.
pub const BETWEEN: &str = " · ";

/// What an entry says in one line, each of its own fields that has an answer by its name:
/// `Kind: Interviews · Use: Only discussed`.
pub fn said(own: &[Field], answers: &[FieldAnswer]) -> String {
    own.iter()
        .filter_map(|field| {
            let value = answers.iter().find(|a| a.key == field.key)?.value.joined();
            (!value.trim().is_empty()).then(|| format!("{}: {value}", field.label.trim()))
        })
        .collect::<Vec<_>>()
        .join(BETWEEN)
}

#[cfg(test)]
mod tests;
