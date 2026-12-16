//! A quick decision's table: one row for the source, its pieces' answers combined as
//! [`kalamu_core::decision::combine`] combines them, and for each question a column of the
//! derived answer and one of each probability, named by the question's key so that the files
//! of one job's sources line up. Nothing derived is stored: it is computed here, when written.

use kalamu_core::decision::{Answer, Probabilities, QuestionKind, Weighted, combine};
use kalamu_core::{CsvCells, ExportDocument, PieceRef, Table};

/// The table of a quick decision's document: `file`; then, question by question, the answer
/// (`yes` or `no`, the option chosen, a scale's mean) and the probabilities (of yes, of each
/// option, of each level from 1); and for a yes or no the piece whose answer it is, the one
/// most likely to say yes (a page's number, a window's start), as that highest of several is not
/// a probability for the whole file. Cells of a question no piece answered are left empty.
pub(crate) fn table(doc: &ExportDocument) -> Table {
    let questions = doc
        .setup
        .options
        .questions
        .as_ref()
        .map(|q| q.questions.as_slice())
        .unwrap_or_default();
    let mut headings = vec!["file".to_string()];
    let mut row = vec![doc.source.file_name.clone()];
    for question in questions {
        let key = &question.key;
        let answers: Vec<(&PieceRef, Weighted<'_>)> = doc
            .parts
            .iter()
            .filter(|p| p.failed.is_none())
            .filter_map(|p| {
                let answer = &p.decisions.iter().find(|d| &d.key == key)?.answer;
                answer.fits(question).ok()?;
                Some((
                    &p.piece,
                    Weighted {
                        answer,
                        weight: weight(&p.piece),
                    },
                ))
            })
            .collect();
        let weighted: Vec<Weighted<'_>> = answers.iter().map(|(_, w)| *w).collect();
        let combined = combine(&weighted);
        let derived = combined.as_ref().and_then(|c| c.answer.answer(question));
        headings.push(key.clone());
        row.push(match derived {
            Some(Answer::YesNo(yes)) => if yes { "yes" } else { "no" }.to_string(),
            Some(Answer::Choice(option)) => option,
            Some(Answer::Scale { mean, .. }) => format!("{mean:.2}"),
            None => String::new(),
        });
        let probability = |p: Option<f64>| p.map(|p| format!("{p:.4}")).unwrap_or_default();
        match &question.kind {
            QuestionKind::YesNo { .. } => {
                headings.push(format!("{key}.yes"));
                headings.push(format!("{key}.piece"));
                let yes = match combined.as_ref().map(|c| &c.answer) {
                    Some(Probabilities::YesNo { yes }) => Some(*yes),
                    _ => None,
                };
                row.push(probability(yes));
                let piece = combined
                    .as_ref()
                    .and_then(|c| c.piece)
                    .and_then(|i| answers.get(i))
                    .map(|(piece, _)| piece.label())
                    .unwrap_or_default();
                row.push(piece);
            }
            QuestionKind::Choice { options } => {
                for option in options {
                    headings.push(format!("{key}.{}", option.id));
                    let p = match combined.as_ref().map(|c| &c.answer) {
                        Some(Probabilities::Choice { options }) => options.get(&option.id).copied(),
                        _ => None,
                    };
                    row.push(probability(p));
                }
            }
            QuestionKind::Scale { levels } => {
                for n in 1..=levels.len() {
                    headings.push(format!("{key}.{n}"));
                    let p = match combined.as_ref().map(|c| &c.answer) {
                        Some(Probabilities::Scale { levels }) => levels.get(n - 1).copied(),
                        _ => None,
                    };
                    row.push(probability(p));
                }
            }
        }
    }
    Table {
        headings,
        rows: vec![row],
        // Option ids and the file's name are the researcher's or the file's own words.
        cells: CsvCells::Guarded,
    }
}

/// What a piece counts for in a choice's or a scale's mean: a window by its length in seconds,
/// a page or a whole document as one.
fn weight(piece: &PieceRef) -> f64 {
    match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => end_ms.saturating_sub(*start_ms) as f64 / 1000.0,
        PieceRef::Page { .. }
        | PieceRef::Whole
        | PieceRef::Passage { .. }
        | PieceRef::Turns { .. } => 1.0,
    }
}
