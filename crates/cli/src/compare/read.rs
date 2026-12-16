//! What a comparison shows, read from what is stored and never sent: the files a finished job
//! has a reference in, a job's error rates against it, how far an analysis's set-ups agree, and
//! where two readings differ word by word. The engine computes each, as for the app's job page
//! and review ([`kalamu_engine::Engine::job_scores`], `compare`, `job_agreement`,
//! [`kalamu_engine::diff`]).

use std::collections::HashMap;
use std::path::Path;

use kalamu_core::{Job, SetupId};
use kalamu_engine::{AgreementMeasure, DiffKind, DiffSpan, SetupScore};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup, find_source};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// The files of a finished job with pages corrected or marked as reviewed: what a comparison
/// made from it is scored against.
pub fn reviewed(shell: &Shell, job: &str, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let reviewed = shell.engine.reviewed_sources(id)?;
    if reviewed.is_empty() {
        out.note(
            "Nothing in this job was corrected or marked as reviewed: a comparison made from it \
             shows where the models differ, but no error rates.",
        );
    }
    for source in reviewed {
        out.say(
            format!(
                "{}: {} of {} page(s) corrected or reviewed, {} corrected",
                source.file_name, source.pages, source.of_pages, source.corrected_pages
            ),
            json!({ "event": "reviewed", "job": id, "source": source }),
        );
    }
    Ok(Code::Done)
}

/// A job's error rates, set-up by set-up, over the whole job and file by file; with `file`,
/// that file's, and how far its set-ups read each page alike.
pub fn scores(shell: &Shell, job: &str, file: Option<&str>, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let job = shell.engine.job(id)?;
    if let Some(file) = file {
        let source = find_source(&job, file)?;
        let report = shell.engine.compare(id, source.id)?;
        if out.json {
            out.say(
                "",
                json!({ "event": "comparison", "job": id, "file": source.file_name, "report": report }),
            );
            return Ok(Code::Done);
        }
        if let Some(against) = &report.against {
            out.note(against_words(against));
        }
        for score in &report.scores {
            out.note(score_line(score));
        }
        let labels = labels(&job);
        for page in &report.pages {
            for (a, b, rate) in &page.agreement {
                out.note(format!(
                    "  piece {}: {} and {} differ by {}",
                    page.index + 1,
                    label(&labels, *a),
                    label(&labels, *b),
                    percent(Some(*rate))
                ));
            }
        }
        return Ok(Code::Done);
    }
    let scores = shell.engine.job_scores(id)?;
    if out.json {
        out.say(
            "",
            json!({
                "event": "scores",
                "job": id,
                "total": scores.total,
                "sources": scores.sources,
                "against": scores.against,
            }),
        );
        return Ok(Code::Done);
    }
    if scores.total.is_empty() {
        out.note(format!(
            "A {} job is not scored: error rates are for text read from pages and recordings.",
            job.task.as_str()
        ));
        return Ok(Code::Done);
    }
    match &scores.against {
        Some(against) => out.note(against_words(against)),
        None if scores.sources.is_empty() => out.note(
            "Nothing was corrected or marked as reviewed yet: there is nothing to score against.",
        ),
        None => out.note("Against the pages you corrected or marked as reviewed in this job:"),
    }
    for score in &scores.total {
        out.note(score_line(score));
    }
    let files: HashMap<_, _> = job
        .sources
        .iter()
        .map(|s| (s.id, s.file_name.as_str()))
        .collect();
    for source in &scores.sources {
        out.note(format!(
            "{}:",
            files.get(&source.source_id).copied().unwrap_or("?")
        ));
        for score in &source.scores {
            out.note(format!("  {}", score_line(score)));
        }
    }
    Ok(Code::Done)
}

/// A set-up's scores in one line.
fn score_line(score: &SetupScore) -> String {
    let mut line = format!(
        "  {:<24} CER {:>7}  WER {:>7}  {} page(s) scored  {}",
        score.label,
        percent(score.cer),
        percent(score.wer),
        score.scored_pages,
        usd(score.cost_usd)
    );
    if let Some(n) = score.unscored_pages.filter(|n| *n > 0) {
        line.push_str(&format!(", {n} not scored"));
    }
    if let Some(n) = score.whole_documents.filter(|n| *n > 0) {
        line.push_str(&format!(", {n} document(s) scored whole"));
    }
    line
}

/// What a comparison made from finished work is measured against.
fn against_words(against: &kalamu_engine::MeasuredAgainst) -> String {
    format!(
        "Measured against {} page(s) ({} corrected) in {} document(s) of “{}”, frozen when the \
         comparison was made:",
        against.pages,
        against.corrected_pages,
        against.documents,
        against.job_name.as_deref().unwrap_or("a job since deleted")
    )
}

/// A rate as a percentage, or a dash when there is none.
fn percent(rate: Option<f64>) -> String {
    rate.map_or_else(|| "–".into(), |r| format!("{:.1}%", r * 100.0))
}

fn labels(job: &Job) -> HashMap<SetupId, String> {
    job.setups.iter().map(|s| (s.id, s.label.clone())).collect()
}

fn label(labels: &HashMap<SetupId, String>, id: SetupId) -> &str {
    labels.get(&id).map_or("?", String::as_str)
}

/// How far an analysis's set-ups agree, field by field and pair by pair, over the whole job.
pub fn agreement(shell: &Shell, job: &str, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let job = shell.engine.job(id)?;
    let agreement = shell.engine.job_agreement(id)?;
    let labels = labels(&job);
    if out.json {
        out.say(
            "",
            json!({
                "event": "agreement",
                "job": id,
                "setups": job.setups.iter().map(|s| json!({ "id": s.id, "label": s.label })).collect::<Vec<_>>(),
                "fields": agreement.fields,
            }),
        );
        return Ok(Code::Done);
    }
    if agreement.fields.is_empty() {
        out.note(format!(
            "Nothing to count in job {}: agreement is counted for an analysis of several set-ups, \
             on its fields of choices or lists.",
            short(id)
        ));
    }
    for field in &agreement.fields {
        out.note(format!(
            "{} ({}):",
            field.label,
            match field.measure {
                AgreementMeasure::Choice => "a choice",
                AgreementMeasure::Overlap => "a list",
            }
        ));
        for pair in &field.pairs {
            let kappa = pair
                .kappa
                .map_or_else(String::new, |k| format!(", kappa {k:.2}"));
            out.note(format!(
                "  {} and {}: {}{kappa} over {} piece(s)",
                label(&labels, pair.first),
                label(&labels, pair.second),
                percent(pair.agreement),
                pair.pieces
            ));
        }
    }
    Ok(Code::Done)
}

/// Where two set-ups of a job read one file differently, their corrected texts compared word by
/// word.
pub fn diff(
    shell: &Shell,
    job: &str,
    file: Option<&str>,
    setup: &str,
    with: &str,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let job = shell.engine.job(id)?;
    let source = match (file, job.sources.as_slice()) {
        (Some(file), _) => find_source(&job, file)?,
        (None, [only]) => only,
        (None, _) => {
            return Err(CliError::Usage(format!(
                "job {} read several files: name one with --file",
                short(id)
            )));
        }
    };
    let left = find_setup(&job, Some(setup))?;
    let right = find_setup(&job, Some(with))?;
    if left.id == right.id {
        return Err(CliError::Usage(
            "name two different set-ups with --setup and --with".into(),
        ));
    }
    let spans = kalamu_engine::diff(
        &shell.engine.plain_text(id, left.id, source.id, None)?,
        &shell.engine.plain_text(id, right.id, source.id, None)?,
    );
    out.say(
        marked(&spans),
        json!({
            "event": "diff",
            "job": id,
            "file": source.file_name,
            "setup": left.label,
            "with": right.label,
            "differences": differences(&spans),
            "spans": spans,
        }),
    );
    Ok(Code::Done)
}

/// Where two text files differ, word by word.
pub fn diff_files(left: &Path, right: &Path, out: Out) -> Result<Code, CliError> {
    let spans = kalamu_engine::diff(
        &crate::pipelines::read_file(left)?,
        &crate::pipelines::read_file(right)?,
    );
    out.say(
        marked(&spans),
        json!({
            "event": "diff",
            "left": left,
            "right": right,
            "differences": differences(&spans),
            "spans": spans,
        }),
    );
    Ok(Code::Done)
}

/// The places the two texts differ: each run of removed or added words, a removal followed by
/// its addition counted once.
fn differences(spans: &[DiffSpan]) -> usize {
    let mut count = 0;
    let mut previous = &DiffKind::Same;
    for span in spans {
        let replacing = span.kind == DiffKind::Added && *previous == DiffKind::Removed;
        if span.kind != DiffKind::Same && !replacing {
            count += 1;
        }
        previous = &span.kind;
    }
    count
}

/// The right text with what differs marked as `wdiff` marks it: `[-only in the first-]` and
/// `{+only in the second+}`.
fn marked(spans: &[DiffSpan]) -> String {
    spans
        .iter()
        .map(|span| match span.kind {
            DiffKind::Same => span.text.clone(),
            DiffKind::Removed => format!("[-{}-]", span.text),
            DiffKind::Added => format!("{{+{}+}}", span.text),
        })
        .collect()
}
