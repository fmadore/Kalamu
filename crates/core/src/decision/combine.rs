//! The answer for a whole source read in several pieces (a PDF's pages, a recording's windows),
//! computed when read and never stored: what each piece answered stays as it was.

use std::collections::BTreeMap;

use super::Probabilities;

/// One piece's answer to a question, with the weight the caller gives it: a window's duration,
/// 1 for a page.
#[derive(Debug, Clone, Copy)]
pub struct Weighted<'a> {
    pub answer: &'a Probabilities,
    pub weight: f64,
}

/// A source's answer to one question, combined from its pieces' answers.
#[derive(Debug, Clone, PartialEq)]
pub struct Combined {
    pub answer: Probabilities,
    /// For a yes or no, which piece the answer is, by its place in the pieces given: the one
    /// most likely to say yes. `None` for a choice or a scale, whose answer is a mean.
    pub piece: Option<usize>,
}

/// Combines the pieces' answers to one question. A yes or no is the piece with the highest
/// probability of yes, returned with which piece it was: one handwritten page makes the file
/// hold handwriting. That highest of many pieces is not a calibrated probability for the whole
/// source: the more pieces, the likelier one of them scores high by chance, so it is shown as
/// the piece's answer and never as the source's probability. A choice and a scale are the
/// probabilities averaged with each piece's weight; a piece whose weight is not a positive
/// number counts for nothing.
///
/// `None` when there is no piece, when the answers are not all of one kind or a choice's are
/// not over the same options or a scale's over the same number of levels, or when a choice's
/// or a scale's weights add up to nothing.
pub fn combine(pieces: &[Weighted<'_>]) -> Option<Combined> {
    let first = pieces.first()?.answer;
    match first {
        Probabilities::YesNo { .. } => {
            let mut best: Option<(usize, f64)> = None;
            for (i, piece) in pieces.iter().enumerate() {
                let Probabilities::YesNo { yes } = piece.answer else {
                    return None;
                };
                if best.is_none_or(|(_, b)| *yes > b) {
                    best = Some((i, *yes));
                }
            }
            best.map(|(i, yes)| Combined {
                answer: Probabilities::YesNo { yes },
                piece: Some(i),
            })
        }
        Probabilities::Choice { options } => {
            let mut sums: BTreeMap<String, f64> =
                options.keys().map(|k| (k.clone(), 0.0)).collect();
            let mut total = 0.0;
            for piece in pieces {
                let Probabilities::Choice { options } = piece.answer else {
                    return None;
                };
                if options.len() != sums.len() || options.keys().any(|k| !sums.contains_key(k)) {
                    return None;
                }
                let weight = usable(piece.weight);
                total += weight;
                for (id, p) in options {
                    if let Some(sum) = sums.get_mut(id) {
                        *sum += p * weight;
                    }
                }
            }
            (total > 0.0).then(|| Combined {
                answer: Probabilities::Choice {
                    options: sums.into_iter().map(|(k, s)| (k, s / total)).collect(),
                },
                piece: None,
            })
        }
        Probabilities::Scale { levels } => {
            let mut sums = vec![0.0; levels.len()];
            let mut total = 0.0;
            for piece in pieces {
                let Probabilities::Scale { levels } = piece.answer else {
                    return None;
                };
                if levels.len() != sums.len() {
                    return None;
                }
                let weight = usable(piece.weight);
                total += weight;
                for (sum, p) in sums.iter_mut().zip(levels) {
                    *sum += p * weight;
                }
            }
            (total > 0.0).then(|| Combined {
                answer: Probabilities::Scale {
                    levels: sums.into_iter().map(|s| s / total).collect(),
                },
                piece: None,
            })
        }
    }
}

/// A weight that counts: a positive, finite number, else nothing.
fn usable(weight: f64) -> f64 {
    if weight.is_finite() && weight > 0.0 {
        weight
    } else {
        0.0
    }
}
