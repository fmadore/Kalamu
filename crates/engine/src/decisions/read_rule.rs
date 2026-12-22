//! How a file's answers to a quick decision's questions are read from its pieces: each
//! question's answer combined by [`source_answer`], the reading the exported table uses, and
//! each piece's own beside it. Values in, values out.

use kalamu_core::decision::{
    Answer, Decision, OptionLikely, PieceRead, PieceStanding, Probabilities, Question,
    QuestionKind, QuestionRead, Said, SourceRead, source_answer,
};
use kalamu_core::{FailureReason, PieceRef};

/// A piece as it is handed to [`read_source`]: where it stands, and what it answered once read.
#[derive(Debug, Clone, Copy)]
pub(super) struct PieceGiven<'a> {
    pub(super) index: u32,
    pub(super) piece: &'a PieceRef,
    pub(super) standing: PieceStanding,
    pub(super) error: Option<&'a str>,
    pub(super) reason: Option<&'a FailureReason>,
    /// What it answered; empty for a piece not read.
    pub(super) decisions: &'a [Decision],
}

/// Reads a file's answers to `questions` from its pieces: each question's answer combined by
/// [`source_answer`] from the pieces read, and each piece's own.
pub(super) fn read_source(questions: &[Question], pieces: &[PieceGiven<'_>]) -> SourceRead {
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
fn said(question: &Question, answer: &Probabilities) -> Option<Said> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
