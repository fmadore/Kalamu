//! A quick decision's answers as they are shown and printed: for each file, each question's
//! answer combined from its pieces ([`source_answer`], the reading the exported table uses),
//! and each piece's own answers beside it. Every number a screen or the command line shows is
//! computed here; they only format and sort it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Answer, Decision, Probabilities, Question, QuestionKind, source_answer};
use crate::{FailureReason, PieceRef};

/// What the answer to one question says, read from its probabilities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Said {
    /// Yes when its probability is at least one half; `yes` is that probability, `sure` the
    /// larger of yes and no.
    YesNo { answer: bool, yes: f64, sure: f64 },
    /// The most probable option and its probability, and every option's, in the question's
    /// order.
    Choice {
        option: String,
        probability: f64,
        options: Vec<OptionLikely>,
    },
    /// The most probable level (from 1, the lowest first), its description and probability, the
    /// mean of the levels weighted by their probabilities, and every level's probability.
    Scale {
        level: u32,
        description: String,
        probability: f64,
        mean: f64,
        levels: Vec<f64>,
    },
}

/// An option of a choice and how probable it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OptionLikely {
    pub option: String,
    pub probability: f64,
}

/// One question's answer for a file or one of its pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuestionRead {
    pub key: String,
    /// `None` when no piece answered it.
    pub said: Option<Said>,
    /// For a file's yes or no, the piece it is: the one most likely to say yes, which is not a
    /// probability for the whole file. `None` for a piece's own answer, a choice or a scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub piece: Option<PieceRef>,
}

/// Where a piece stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PieceStanding {
    /// Answered.
    Read,
    /// Not read yet.
    Waiting,
    /// Failed after its retries.
    Failed,
    /// The provider refused to read it (Google's filters blocked the page): no setting changes
    /// that.
    Blocked,
}

/// One piece of a file (a page, a picture, a text) and its own answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceRead {
    /// Its place among the file's pieces, from 0.
    pub index: u32,
    pub piece: PieceRef,
    pub standing: PieceStanding,
    /// Why it failed or was refused, in English, and its reason for the interface to word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<FailureReason>,
    /// One per question, in the set's order; empty for a piece not read.
    pub answers: Vec<QuestionRead>,
}

/// A piece as it is handed to [`read_source`]: where it stands, and what it answered once read.
#[derive(Debug, Clone, Copy)]
pub struct PieceGiven<'a> {
    pub index: u32,
    pub piece: &'a PieceRef,
    pub standing: PieceStanding,
    pub error: Option<&'a str>,
    pub reason: Option<&'a FailureReason>,
    /// What it answered; empty for a piece not read.
    pub decisions: &'a [Decision],
}

/// A file's answers: one per question, combined from its pieces read, and its pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceRead {
    pub answers: Vec<QuestionRead>,
    pub pieces: Vec<PieceRead>,
}

/// Reads a file's answers to `questions` from its pieces: each question's answer combined by
/// [`source_answer`] from the pieces read, and each piece's own.
pub fn read_source(questions: &[Question], pieces: &[PieceGiven<'_>]) -> SourceRead {
    let read: Vec<(&PieceRef, &[Decision])> = pieces
        .iter()
        .filter(|p| p.standing == PieceStanding::Read)
        .map(|p| (p.piece, p.decisions))
        .collect();
    let answers = questions
        .iter()
        .map(|question| {
            let source = source_answer(question, read.iter().copied());
            let said = source
                .combined
                .as_ref()
                .and_then(|c| said(question, &c.answer));
            let piece = match question.kind {
                QuestionKind::YesNo { .. } => source.piece().cloned(),
                _ => None,
            };
            QuestionRead {
                key: question.key.clone(),
                said,
                piece,
            }
        })
        .collect();
    let pieces = pieces
        .iter()
        .map(|p| PieceRead {
            index: p.index,
            piece: p.piece.clone(),
            standing: p.standing,
            error: p.error.map(str::to_string),
            reason: p.reason.cloned(),
            answers: if p.standing == PieceStanding::Read {
                questions
                    .iter()
                    .map(|q| QuestionRead {
                        key: q.key.clone(),
                        said: p
                            .decisions
                            .iter()
                            .find(|d| d.key == q.key)
                            .and_then(|d| said(q, &d.answer)),
                        piece: None,
                    })
                    .collect()
            } else {
                Vec::new()
            },
        })
        .collect();
    SourceRead { answers, pieces }
}

/// What `answer` says to `question`; `None` when it does not fit it.
pub fn said(question: &Question, answer: &Probabilities) -> Option<Said> {
    match (answer.answer(question)?, answer, &question.kind) {
        (Answer::YesNo(yes), Probabilities::YesNo { yes: p }, _) => Some(Said::YesNo {
            answer: yes,
            yes: *p,
            sure: answer.confidence(),
        }),
        (
            Answer::Choice(option),
            Probabilities::Choice { options },
            QuestionKind::Choice { options: asked },
        ) => Some(Said::Choice {
            probability: options.get(&option).copied().unwrap_or_default(),
            option,
            options: asked
                .iter()
                .map(|o| OptionLikely {
                    option: o.id.clone(),
                    probability: options.get(&o.id).copied().unwrap_or_default(),
                })
                .collect(),
        }),
        (
            Answer::Scale { level, mean },
            Probabilities::Scale { levels: ps },
            QuestionKind::Scale { levels },
        ) => Some(Said::Scale {
            level: u32::try_from(level).unwrap_or(u32::MAX),
            description: levels.get(level - 1).cloned().unwrap_or_default(),
            probability: ps.get(level - 1).copied().unwrap_or_default(),
            mean,
            levels: ps.clone(),
        }),
        _ => None,
    }
}

impl Said {
    /// The probabilities it was read from.
    pub fn probabilities(&self) -> Probabilities {
        match self {
            Self::YesNo { yes, .. } => Probabilities::YesNo { yes: *yes },
            Self::Choice { options, .. } => Probabilities::Choice {
                options: options
                    .iter()
                    .map(|o| (o.option.clone(), o.probability))
                    .collect(),
            },
            Self::Scale { levels, .. } => Probabilities::Scale {
                levels: levels.clone(),
            },
        }
    }

    /// The answer in a few English words, as the command line prints it: `yes (yes 0.93)`,
    /// `letter (0.81)`, `Hard to read (0.64; mean level 2.10 of 3)`. A yes or no names the piece
    /// it is when `at` says where (`, page 3`).
    pub fn words(&self, at: &str) -> String {
        match self {
            Self::YesNo { answer, yes, .. } => {
                format!("{} (yes {yes:.2}{at})", if *answer { "yes" } else { "no" })
            }
            Self::Choice {
                option,
                probability,
                ..
            } => format!("{option} ({probability:.2})"),
            Self::Scale {
                description,
                probability,
                mean,
                levels,
                ..
            } => format!(
                "{description} ({probability:.2}; mean level {mean:.2} of {})",
                levels.len()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FailureReason, PieceRef};

    fn questions() -> Vec<Question> {
        serde_json::from_value(serde_json::json!([
            { "key": "handwritten", "instructions": "Is this page handwritten?",
              "kind": { "type": "yes_no" } },
            { "key": "kind", "instructions": "What kind of document is this page?",
              "kind": { "type": "choice", "options": [
                  { "id": "letter", "description": "" }, { "id": "report", "description": "" }] } },
            { "key": "legible", "instructions": "How legible is this page?",
              "kind": { "type": "scale", "levels": ["Illegible", "Hard to read", "Easy to read"] } }
        ]))
        .unwrap_or_else(|e| panic!("{e}"))
    }

    fn page(number: u32) -> PieceRef {
        PieceRef::Page { number, half: None }
    }

    fn decided(yes: f64, letter: f64, levels: [f64; 3]) -> Vec<Decision> {
        vec![
            Decision {
                key: "handwritten".into(),
                answer: Probabilities::YesNo { yes },
            },
            Decision {
                key: "kind".into(),
                answer: Probabilities::Choice {
                    options: [("letter".into(), letter), ("report".into(), 1.0 - letter)].into(),
                },
            },
            Decision {
                key: "legible".into(),
                answer: Probabilities::Scale {
                    levels: levels.to_vec(),
                },
            },
        ]
    }

    #[test]
    fn a_file_reads_its_pages_and_a_refused_page_stands_apart() {
        let q = questions();
        let (one, two, three) = (page(1), page(2), page(3));
        let first = decided(0.2, 0.9, [0.1, 0.2, 0.7]);
        let second = decided(0.8, 0.6, [0.0, 0.5, 0.5]);
        let reason = FailureReason::new("provider.blocked");
        let pieces = [
            PieceGiven {
                index: 0,
                piece: &one,
                standing: PieceStanding::Read,
                error: None,
                reason: None,
                decisions: &first,
            },
            PieceGiven {
                index: 1,
                piece: &two,
                standing: PieceStanding::Read,
                error: None,
                reason: None,
                decisions: &second,
            },
            PieceGiven {
                index: 2,
                piece: &three,
                standing: PieceStanding::Blocked,
                error: Some("refused"),
                reason: Some(&reason),
                decisions: &[],
            },
        ];
        let read = read_source(&q, &pieces);
        // The yes or no is the page most likely to say yes, named.
        assert_eq!(
            read.answers[0].said,
            Some(Said::YesNo {
                answer: true,
                yes: 0.8,
                sure: 0.8
            })
        );
        assert_eq!(read.answers[0].piece, Some(page(2)));
        let Some(Said::Choice {
            option, options, ..
        }) = &read.answers[1].said
        else {
            panic!("{:?}", read.answers[1]);
        };
        assert_eq!(option, "letter");
        assert_eq!(options.len(), 2);
        let Some(Said::Scale {
            level,
            description,
            mean,
            ..
        }) = &read.answers[2].said
        else {
            panic!("{:?}", read.answers[2]);
        };
        assert_eq!((*level, description.as_str()), (3, "Easy to read"));
        assert!(*mean > 2.0 && *mean < 3.0);
        assert_eq!(read.answers[1].piece, None);
        // Each page's own answers; the refused one has none, and says why.
        assert_eq!(read.pieces.len(), 3);
        assert_eq!(
            read.pieces[0].answers[0].said,
            Some(Said::YesNo {
                answer: false,
                yes: 0.2,
                sure: 0.8
            })
        );
        assert_eq!(read.pieces[2].standing, PieceStanding::Blocked);
        assert!(read.pieces[2].answers.is_empty());
        assert_eq!(
            read.pieces[2].reason.as_ref().map(|r| r.id.as_str()),
            Some("provider.blocked")
        );
    }

    #[test]
    fn a_file_with_no_page_read_has_no_answer() {
        let q = questions();
        let one = page(1);
        let pieces = [PieceGiven {
            index: 0,
            piece: &one,
            standing: PieceStanding::Waiting,
            error: None,
            reason: None,
            decisions: &[],
        }];
        let read = read_source(&q, &pieces);
        assert!(
            read.answers
                .iter()
                .all(|a| a.said.is_none() && a.piece.is_none())
        );
    }

    #[test]
    fn the_words_name_the_page_of_a_yes_or_no() {
        let said = Said::YesNo {
            answer: true,
            yes: 0.93,
            sure: 0.93,
        };
        assert_eq!(said.words(", page 3"), "yes (yes 0.93, page 3)");
        assert_eq!(said.probabilities(), Probabilities::YesNo { yes: 0.93 });
    }
}
