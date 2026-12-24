//! A question asked of a project (#323): a short answer written only from the passages a
//! search by meaning found, each sentence resting on quotations Kalamu finds word for word in
//! those passages.
//!
//! The passages are sent numbered, one to a line ([`Passages::numbered`]), with the question,
//! and the model answers in two fields every provider fills by structured output ([`schema`]):
//! whether the passages answer the question, and the sentences, a cited field whose quotations
//! name a passage and give its words. Each quotation is then looked for as any cited field's is
//! ([`cited::place`]): in the passage it names, else in the nearest that holds it, and kept with
//! where it truly stands, copied from the text and never from the model ([`place_all`]). Unlike
//! an analysis, a sentence left with no quotation is not dropped: it is kept apart, to be shown
//! as one that could not be checked ([`read`]). Nothing here does I/O or calls a model.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::analysis::cited::{self, CitedText, CitedValue};
use crate::snapshot::slice;
use crate::{
    AnalysisSchema, Field, FieldAnswer, FieldKind, FieldValue, PieceRef, SnapshotPart, Turn,
};

/// The most passages sent: the closest the search listed, closest first.
pub const MOST_PASSAGES: usize = 12;
/// The most characters of passages sent, all together.
pub const MOST_CHARS: usize = 16_000;
/// The most sentences an answer has.
pub const MOST_SENTENCES: u32 = 8;

/// The field that says whether the passages answer the question.
pub const ANSWERED: &str = "answered";
/// The cited field of the answer's sentences.
pub const SENTENCES: &str = "sentences";
/// A sentence's own field.
pub const SENTENCE: &str = "sentence";
/// The passages answer the question, even in part.
pub const YES: &str = "yes";
/// They do not.
pub const NO: &str = "no";

/// The instructions sent with every question, as the system prompt.
pub const INSTRUCTIONS: &str = "You answer a researcher's question about their own documents, \
using only the numbered passages you are given, which a search found in those documents. Never \
use what you know from elsewhere, never guess, and never add anything the passages do not say. \
Write a short answer of a few sentences (at most eight), in the language the question is asked \
in. Each sentence says one thing and gives, as its quotations, one to three short stretches of \
words copied exactly from the passages that support it, each with its passage's number. Do not \
write a sentence you cannot support with words from the passages. If the passages do not answer \
the question, answer \"no\" to whether they answer it and write no sentence: saying that the \
passages do not answer is a good answer, better than one invented. When the passages disagree, \
say so, each side with its own quotations.";

fn field(key: &str, label: &str, instructions: &str, kind: FieldKind) -> Field {
    Field {
        key: key.into(),
        label: label.into(),
        instructions: instructions.into(),
        kind,
        reason: false,
        no_dictionary: false,
    }
}

/// The answer's fields: whether the passages answer, and the sentences with their quotations.
pub fn schema() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                ANSWERED,
                "Answered",
                "\"yes\" if the passages answer the question, even in part; \"no\" if they do not.",
                FieldKind::Choice {
                    values: vec![YES.into(), NO.into()],
                },
            ),
            field(
                SENTENCES,
                "Sentences",
                "The answer, one sentence per entry, in order; none when the passages do not \
                 answer the question.",
                FieldKind::Cited {
                    fields: vec![field(
                        SENTENCE,
                        "Sentence",
                        "One sentence of the answer, in the language of the question.",
                        FieldKind::Text,
                    )],
                    max: Some(MOST_SENTENCES),
                },
            ),
        ],
    }
}

/// The request sent with the numbered passages: how they are numbered and quoted, then the
/// question.
pub fn request(question: &str) -> String {
    format!(
        "{}\n\nThe researcher's question: {}",
        cited::REQUEST_PASSAGES,
        question.trim()
    )
}

/// The passages sent, as one text in which quotations are found: each passage one part and one
/// turn, a blank line between two.
#[derive(Debug, Clone, PartialEq)]
pub struct Passages {
    text: String,
    parts: Vec<SnapshotPart>,
    /// Each passage as it is sent, with what introduces it.
    turns: Vec<Turn>,
    /// Each passage's own words, the only ones a quotation may be.
    words: Vec<Turn>,
}

impl Passages {
    pub fn new(texts: &[String]) -> Self {
        Self::introduced(texts.iter().map(|text| (String::new(), text.as_str())))
    }

    /// Passages each sent after an introduction: which interview it is from, who speaks, what an
    /// earlier model wrote of it. The model reads the introduction, and nothing in it can be
    /// quoted, since those words are nobody's in the documents.
    pub fn introduced<'a>(passages: impl IntoIterator<Item = (String, &'a str)>) -> Self {
        let mut out = Self {
            text: String::new(),
            parts: Vec::new(),
            turns: Vec::new(),
            words: Vec::new(),
        };
        let turn = |start, end| Turn {
            start,
            end,
            speaker: None,
            start_ms: None,
            end_ms: None,
        };
        let mut at = 0u32;
        for (i, (introduction, words)) in passages.into_iter().enumerate() {
            if i > 0 {
                out.text.push_str("\n\n");
                at += 2;
            }
            let start = at;
            out.text.push_str(&introduction);
            at += introduction.chars().count() as u32;
            let spoken = at;
            out.text.push_str(words);
            at += words.chars().count() as u32;
            out.parts.push(SnapshotPart {
                piece: PieceRef::Passage {
                    number: i as u32 + 1,
                },
                start,
                end: at,
                reviewed: false,
                corrected: false,
            });
            out.turns.push(turn(start, at));
            out.words.push(turn(spoken, at));
        }
        out
    }

    /// How many passages there are.
    pub fn len(&self) -> usize {
        self.turns.len()
    }

    pub fn is_empty(&self) -> bool {
        self.turns.is_empty()
    }

    /// The passages as the model reads them: `[n]` and the passage's words on one line each.
    pub fn numbered(&self) -> String {
        cited::numbered(&self.text, &self.turns)
    }

    fn doc(&self) -> CitedText<'_> {
        CitedText {
            text: &self.text,
            parts: &self.parts,
            turns: &self.words,
        }
    }
}

/// A quotation found in a passage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckedQuote {
    /// The passage it stands in, numbered from 1 as sent.
    pub passage: u32,
    /// The passage's own words there.
    pub quote: String,
    /// Where they stand in the passage, in characters, what introduces it left out.
    pub start: u32,
    pub end: u32,
}

/// A sentence of the answer with the quotations found for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckedSentence {
    pub text: String,
    pub quotes: Vec<CheckedQuote>,
}

/// What an answer came to, as the researcher is told it: an answer shown, the model's own word
/// that the passages do not answer, or an answer whose quotations all failed the word-for-word
/// check, so that nothing of it is shown. The last two once read alike (#388).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AnswerOutcome {
    /// One sentence at least was checked against the passages, and is shown.
    Answered,
    /// The model said the passages do not answer the question, and no sentence of its was
    /// checked.
    #[default]
    ModelSaidNo,
    /// The model said the passages answer the question, but none of its sentences could be
    /// checked: no quotation of theirs stands word for word in the passages, or they gave none.
    NoneChecked,
}

/// The model's answer once every quotation was looked for in the passages.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckedAnswer {
    /// What the answer came to, from the two fields below and the check of its quotations.
    pub outcome: AnswerOutcome,
    /// The model said the passages answer the question, even in part.
    pub answered: bool,
    /// The sentences with one quotation found at least, in the model's order.
    pub sentences: Vec<CheckedSentence>,
    /// The sentences none of whose quotations could be found, or that gave none: never shown
    /// as part of the answer.
    pub unchecked: Vec<String>,
    /// Quotations found in no passage, left out.
    pub left_out: u32,
}

/// Looks for every quotation of the sentences in the passages, before the answer is kept: each
/// found is kept with where it stands, the others left out and counted. A sentence left with
/// none is kept, with no quotation, to be listed apart. The claims are used up.
pub fn place_all(fields: &mut [FieldAnswer], passages: &Passages) {
    let Some(FieldValue::Cited(value)) = fields
        .iter_mut()
        .find(|a| a.key == SENTENCES)
        .map(|a| &mut a.value)
    else {
        return;
    };
    for entry in &mut value.entries {
        for claim in std::mem::take(&mut entry.claims) {
            match cited::place(passages.doc(), &claim) {
                Some(evidence) => {
                    if !entry.evidence.contains(&evidence) {
                        entry.evidence.push(evidence);
                    }
                }
                None => value.left_out += 1,
            }
        }
    }
}

/// The answer as kept (its quotations placed by [`place_all`]), read for the researcher. A
/// quotation an earlier version kept from what introduces a passage is left out, as one found
/// nowhere is.
pub fn read(fields: &[FieldAnswer], passages: &Passages) -> CheckedAnswer {
    let answered = fields
        .iter()
        .find(|a| a.key == ANSWERED)
        .is_some_and(|a| a.value.joined().trim().eq_ignore_ascii_case(YES));
    let empty = CitedValue::default();
    let value = fields
        .iter()
        .find(|a| a.key == SENTENCES)
        .and_then(|a| a.value.cited())
        .unwrap_or(&empty);
    let mut out = CheckedAnswer {
        answered,
        left_out: value.left_out,
        ..CheckedAnswer::default()
    };
    for entry in &value.entries {
        let text = entry
            .answers
            .iter()
            .find(|a| a.key == SENTENCE)
            .map(|a| a.value.joined().trim().to_string())
            .unwrap_or_default();
        let quotes: Vec<CheckedQuote> = entry
            .evidence
            .iter()
            .filter_map(|e| {
                let turn = passages.words.get(e.turn.checked_sub(1)? as usize)?;
                let start = e.anchor.start.checked_sub(turn.start)?;
                let end = e.anchor.end.checked_sub(turn.start)?;
                slice(&passages.text, e.anchor.start, e.anchor.end)?;
                Some(CheckedQuote {
                    passage: e.turn,
                    quote: e.quote.clone(),
                    start,
                    end,
                })
            })
            .collect();
        out.left_out += (entry.evidence.len() - quotes.len()) as u32;
        if text.is_empty() && quotes.is_empty() {
            continue;
        }
        if quotes.is_empty() {
            out.unchecked.push(text);
        } else {
            out.sentences.push(CheckedSentence { text, quotes });
        }
    }
    out.outcome = if !out.sentences.is_empty() {
        AnswerOutcome::Answered
    } else if answered {
        AnswerOutcome::NoneChecked
    } else {
        AnswerOutcome::ModelSaidNo
    };
    out
}

#[cfg(test)]
mod tests;
