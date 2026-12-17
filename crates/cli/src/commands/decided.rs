//! A quick decision's answers, said once its job has ended: per file, each question's answer
//! with its probability, combined from the file's pieces by `core::decision::source_answer`
//! (the reading the exported table uses); with `--json`, also every piece's probabilities.

use kalamu_core::decision::{Answer, Probabilities, Question, QuestionKind, source_answer};
use kalamu_core::{ExportDocument, JobId, PieceRef, Task};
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
    let job = shell.engine.job(id)?;
    if job.task != Task::QuickDecision {
        return Ok(Vec::new());
    }
    let compared = job.setups.len() > 1;
    let mut lines = Vec::new();
    for setup in &job.setups {
        for source in &job.sources {
            let doc = shell.engine.export_document(&job, setup.id, source.id)?;
            let questions = setup
                .options
                .questions
                .as_ref()
                .map(|q| q.questions.as_slice())
                .unwrap_or_default();
            let mut words = Vec::new();
            let mut answers = Vec::new();
            for question in questions {
                let (said, answer) = answered(&doc, question);
                words.push(format!("{}: {said}", question.key));
                answers.push(answer);
            }
            let file = if compared {
                format!("{} ({})", source.file_name, setup.label)
            } else {
                source.file_name.clone()
            };
            let human = if words.is_empty() {
                format!("{file}: no answer")
            } else {
                format!("{file}: {}", words.join("; "))
            };
            let pieces: Vec<Value> = doc
                .parts
                .iter()
                .map(|p| {
                    json!({
                        "piece": p.piece.label(),
                        "failed": p.failed,
                        "decisions": p.decisions,
                    })
                })
                .collect();
            lines.push((
                human,
                json!({
                    "event": "decision",
                    "job": id,
                    "file": source.file_name,
                    "source": source.id,
                    "setup": setup.label,
                    "answers": answers,
                    "pieces": pieces,
                }),
            ));
        }
    }
    Ok(lines)
}

/// One question's answer for a document: in words, and as JSON (the answer derived, the
/// combined probabilities, and for a yes or no the piece it is).
fn answered(doc: &ExportDocument, question: &Question) -> (String, Value) {
    let source = source_answer(
        question,
        doc.parts
            .iter()
            .filter(|p| p.failed.is_none())
            .map(|p| (&p.piece, p.decisions.as_slice())),
    );
    let Some(combined) = &source.combined else {
        return (
            "no answer".into(),
            json!({ "key": question.key, "answer": Value::Null, "probabilities": Value::Null }),
        );
    };
    let derived = combined.answer.answer(question);
    let piece = source.piece().map(|p| p.label()).filter(|l| !l.is_empty());
    let said = match (&derived, &combined.answer, &question.kind) {
        (Some(Answer::YesNo(yes)), Probabilities::YesNo { yes: p }, _) => {
            // Where it says yes most: a page by its number, a window by its start.
            let at = match (source.piece(), piece.as_deref()) {
                (Some(PieceRef::Page { .. }), Some(l)) => format!(", page {l}"),
                (_, Some(l)) => format!(", {l}"),
                _ => String::new(),
            };
            format!("{} (yes {p:.2}{at})", if *yes { "yes" } else { "no" })
        }
        (Some(Answer::Choice(option)), Probabilities::Choice { options }, _) => {
            let p = options.get(option).copied().unwrap_or_default();
            format!("{option} ({p:.2})")
        }
        (
            Some(Answer::Scale { level, mean }),
            Probabilities::Scale { levels: ps },
            QuestionKind::Scale { levels },
        ) => {
            let name = levels.get(level - 1).map_or("", String::as_str);
            let p = ps.get(level - 1).copied().unwrap_or_default();
            format!("{name} ({p:.2}; mean level {mean:.2} of {})", levels.len())
        }
        _ => "no answer".into(),
    };
    let answer = match derived {
        Some(Answer::YesNo(yes)) => json!(yes),
        Some(Answer::Choice(option)) => json!(option),
        Some(Answer::Scale { level, mean }) => json!({ "level": level, "mean": mean }),
        None => Value::Null,
    };
    (
        said,
        json!({
            "key": question.key,
            "answer": answer,
            "probabilities": combined.answer,
            "piece": piece,
        }),
    )
}
