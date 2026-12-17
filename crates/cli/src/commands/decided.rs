//! A quick decision's answers, said once its job has ended and again by `text` for a job
//! already finished: per file, each question's answer with its probability, read by the
//! engine's `decision_table` (the table the app's job page shows, combined from the file's
//! pieces by `core::decision::source_answer`, the reading the exported table uses); with
//! `--json`, also every piece's probabilities.

use kalamu_core::decision::{PieceStanding, QuestionRead};
use kalamu_core::{JobId, PieceRef, SetupId, SourceId};
use serde_json::{Value, json};

use crate::exit::CliError;
use crate::output::Out;
use crate::shell::Shell;

/// Says each file's answers, for a quick decision's job; nothing for any other task.
pub(crate) fn say(shell: &Shell, job: JobId, out: Out) -> Result<(), CliError> {
    for (human, machine) in lines(shell, job)? {
        out.say(human, machine);
    }
    Ok(())
}

/// Each file's answers, one line per file and set-up: the words for a person and the JSON line.
pub(crate) fn lines(shell: &Shell, id: JobId) -> Result<Vec<(String, Value)>, CliError> {
    lines_of(shell, id, None, None)
}

/// [`lines`], for one file and one set-up when they are named.
pub(crate) fn lines_of(
    shell: &Shell,
    id: JobId,
    only_source: Option<SourceId>,
    only_setup: Option<SetupId>,
) -> Result<Vec<(String, Value)>, CliError> {
    let table = shell.engine.decision_table(id)?;
    let compared = table.setups.len() > 1;
    let mut lines = Vec::new();
    for setup in &table.setups {
        if only_setup.is_some_and(|s| s != setup.setup_id) {
            continue;
        }
        for source in &setup.sources {
            if only_source.is_some_and(|s| s != source.source_id) {
                continue;
            }
            let words: Vec<String> = source
                .read
                .answers
                .iter()
                .map(|a| format!("{}: {}", a.key, said(a)))
                .collect();
            let file = if compared {
                format!("{} ({})", source.file_name, setup.label)
            } else {
                source.file_name.clone()
            };
            let mut human = if words.is_empty() {
                format!("{file}: no answer")
            } else {
                format!("{file}: {}", words.join("; "))
            };
            // A piece refused or failed is said, not left for an empty answer.
            let count = |standing: PieceStanding| {
                source
                    .read
                    .pieces
                    .iter()
                    .filter(|p| p.standing == standing)
                    .count()
            };
            for (n, what) in [
                (count(PieceStanding::Blocked), "refused by the provider"),
                (count(PieceStanding::Failed), "failed"),
            ] {
                if n > 0 {
                    human.push_str(&format!(
                        " [{n} piece{} {what}]",
                        if n == 1 { "" } else { "s" }
                    ));
                }
            }
            let answers: Vec<Value> = source.read.answers.iter().map(answer_json).collect();
            let pieces: Vec<Value> = source
                .read
                .pieces
                .iter()
                .map(|p| {
                    let decisions: Vec<Value> = p
                        .answers
                        .iter()
                        .filter_map(|a| {
                            a.said
                                .as_ref()
                                .map(|s| json!({ "key": a.key, "answer": s.probabilities() }))
                        })
                        .collect();
                    json!({
                        "piece": p.piece.label(),
                        "standing": p.standing,
                        "failed": p.error,
                        "decisions": decisions,
                    })
                })
                .collect();
            lines.push((
                human,
                json!({
                    "event": "decision",
                    "job": id,
                    "file": source.file_name,
                    "source": source.source_id,
                    "setup": setup.label,
                    "question_set": setup.question_set,
                    "answers": answers,
                    "pieces": pieces,
                }),
            ));
        }
    }
    Ok(lines)
}

/// One question's answer for a file in words: a yes or no with the piece it is, a page by its
/// number and a window by its start.
fn said(answer: &QuestionRead) -> String {
    let Some(said) = &answer.said else {
        return "no answer".into();
    };
    let at = match &answer.piece {
        Some(piece @ PieceRef::Page { .. }) => format!(", page {}", piece.label()),
        Some(piece) if !piece.label().is_empty() => format!(", {}", piece.label()),
        _ => String::new(),
    };
    said.words(&at)
}

/// One question's answer for a file as JSON: the answer derived, the combined probabilities,
/// and for a yes or no the piece it is.
fn answer_json(answer: &QuestionRead) -> Value {
    use kalamu_core::decision::Said;
    let derived = match &answer.said {
        Some(Said::YesNo { answer, .. }) => json!(answer),
        Some(Said::Choice { option, .. }) => json!(option),
        Some(Said::Scale { level, mean, .. }) => json!({ "level": level, "mean": mean }),
        None => Value::Null,
    };
    json!({
        "key": answer.key,
        "answer": derived,
        "probabilities": answer.said.as_ref().map(|s| s.probabilities()),
        "sure": answer.said.as_ref().map(|s| match s {
            Said::YesNo { sure, .. } => *sure,
            Said::Choice { probability, .. } | Said::Scale { probability, .. } => *probability,
        }),
        "piece": answer.piece.as_ref().map(PieceRef::label).filter(|l| !l.is_empty()),
    })
}
