//! What a comparison shows, read from what is stored and never sent: the files a finished job
//! has a reference in, a job's error rates against it, how far an analysis's set-ups agree, and
//! where two readings differ word by word. The engine computes each, as for the app's job page
//! and review ([`kalamu_engine::Engine::job_scores`], `compare`, `job_agreement`,
//! [`kalamu_engine::diff`]).

use std::collections::HashMap;
use std::path::Path;

use kalamu_core::{Job, PieceRef, SetupId, clock};
use kalamu_engine::{
    AgreementMeasure, ComparisonReport, DiffKind, DiffSpan, MeasuredAgainst, SetupScore,
};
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
        for line in report.against.iter().flat_map(against_lines) {
            out.note(line);
        }
        for score in &report.scores {
            out.note(score_line(score));
        }
        for line in agreement_lines(&report, &labels(&job)) {
            out.note(line);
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
        Some(against) => {
            for line in against_lines(against) {
                out.note(line);
            }
        }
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

/// How far each pair of set-ups differ, part by part, then over the whole of a recording that
/// they cut otherwise.
fn agreement_lines(report: &ComparisonReport, labels: &HashMap<SetupId, String>) -> Vec<String> {
    let differ = |at: String, (a, b, rate): &(SetupId, SetupId, f64)| {
        let (a, b) = (label(labels, *a), label(labels, *b));
        format!("  {at}: {a} and {b} differ by {}", percent(Some(*rate)))
    };
    let pages = report.pages.iter().flat_map(|page| {
        let at = place(page.index, &page.piece);
        let pairs = page.agreement.iter();
        pairs.map(move |pair| differ(at.clone(), pair))
    });
    let whole = report.whole.iter();
    pages
        .chain(whole.map(|pair| differ("whole recording, cut otherwise".into(), pair)))
        .collect()
}

/// Where in its document a piece is: a recording's part by its times, as two set-ups may have cut
/// the recording otherwise, any other by its number.
fn place(index: u32, piece: &PieceRef) -> String {
    match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => format!("{} to {}", clock(*start_ms), clock(*end_ms)),
        _ => format!("piece {}", index + 1),
    }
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

/// What a comparison made from finished work is measured against; the pages that each job gave,
/// with the day they were frozen, when there are several.
fn against_lines(against: &MeasuredAgainst) -> Vec<String> {
    let of = |name: &Option<String>| {
        name.as_ref()
            .map_or_else(|| "a job since deleted".into(), |name| format!("“{name}”"))
    };
    let much = format!(
        "Measured against {} page(s) ({} corrected) in {} document(s)",
        against.pages, against.corrected_pages, against.documents
    );
    match against.from.as_slice() {
        [] | [_] => vec![format!(
            "{much} of {}, frozen when the comparison was made:",
            of(&against.job_name)
        )],
        several => std::iter::once(format!("{much} of {} jobs:", several.len()))
            .chain(several.iter().map(|from| {
                format!(
                    "  {} page(s) ({} corrected) of {}, frozen on {}",
                    from.pages,
                    from.corrected_pages,
                    of(&from.job_name),
                    from.frozen_at.utc_date()
                )
            }))
            .collect(),
    }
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

#[cfg(test)]
mod tests {
    use kalamu_core::{JobId, Timestamp};
    use kalamu_engine::{PageComparison, ReferenceFrom};

    use super::*;

    /// A reference that one job gave is told in a line; one that several gave (a comparison of a
    /// comparison, #643), with each job's pages and the day they were frozen.
    #[test]
    fn a_reference_names_each_job_that_gave_it() {
        let from = |name: Option<&str>, pages, day: i64| ReferenceFrom {
            job_id: JobId::new(),
            job_name: name.map(str::to_string),
            frozen_at: Timestamp(day * 86_400_000),
            pages,
            corrected_pages: 1,
            documents: 1,
        };
        let against = |pages, from: Vec<ReferenceFrom>| MeasuredAgainst {
            job_id: from[0].job_id,
            job_name: from[0].job_name.clone(),
            frozen_at: from[0].frozen_at,
            pages,
            corrected_pages: from.len() as u32,
            documents: 1,
            from,
        };
        assert_eq!(
            against_lines(&against(3, vec![from(Some("Letters"), 3, 0)])),
            [
                "Measured against 3 page(s) (1 corrected) in 1 document(s) of “Letters”, frozen \
                 when the comparison was made:"
            ]
        );
        let several = vec![from(None, 3, 0), from(Some("Letters (compared)"), 1, 31)];
        assert_eq!(
            against_lines(&against(4, several)),
            [
                "Measured against 4 page(s) (2 corrected) in 1 document(s) of 2 jobs:",
                "  3 page(s) (1 corrected) of a job since deleted, frozen on 1970-01-01",
                "  1 page(s) (1 corrected) of “Letters (compared)”, frozen on 1970-02-01",
            ]
        );
    }

    /// Two readings of one recording cut otherwise (#642): the part both have is told by its
    /// times, as its number differs between them, and the rest by the whole of it.
    #[test]
    fn a_recordings_parts_are_told_by_their_times_and_the_rest_by_the_whole() {
        let (a, b) = (SetupId::new(), SetupId::new());
        let labels = HashMap::from([(a, "voxtral".to_string()), (b, "gemini".to_string())]);
        let page = |index, piece, rate| PageComparison {
            index,
            piece,
            agreement: vec![(a, b, rate)],
        };
        let last = PieceRef::Segment {
            index: 2,
            start_ms: 1_440_000,
            end_ms: 2_160_000,
        };
        let report = |pages, whole| ComparisonReport {
            scores: Vec::new(),
            pages,
            whole,
            against: None,
        };
        let recording = report(vec![page(2, last, 0.5)], vec![(a, b, 0.031)]);
        assert_eq!(
            agreement_lines(&recording, &labels),
            [
                "  00:24:00 to 00:36:00: voxtral and gemini differ by 50.0%",
                "  whole recording, cut otherwise: voxtral and gemini differ by 3.1%",
            ]
        );
        let scan = report(vec![page(1, PieceRef::page(2), 0.0)], Vec::new());
        assert_eq!(
            agreement_lines(&scan, &labels),
            ["  piece 2: voxtral and gemini differ by 0.0%"]
        );
    }
}
