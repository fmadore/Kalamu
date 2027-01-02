//! `kalamu-cli calibrate`: a finished quick decision's thresholds checked on a sample of its
//! files decided by hand, as *Check the thresholds* on the job's page checks them and by the
//! same code (`crates/shell/src/decided.rs`, over the engine's `DecisionSort::calibrate`). It
//! names the files to decide, which `projects decide` decides, then says how many of them each
//! threshold gets right and which thresholds would leave the fewest to check (for one question
//! or several together). It can also export the blind sample or your hand decisions as CSV, and
//! compare your hand decisions against a colleague's CSV/TSV file for inter-rater agreement
//! (exact agreement and Cohen's kappa). It tags nothing and sends nothing.

use std::path::PathBuf;

use clap::Args;
use kalamu_core::Task;
use kalamu_core::decision::{CalibrationAsked, Judged, SampleAgreement};
use serde_json::json;

use crate::decide::{Questions, criteria, places};
use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup};
use crate::output::{Out, short};
use crate::session;
use crate::shell::Shell;
use kalamu_shell::decided::{self, NotDecided, SampleCompareError};

/// What `calibrate` takes.
#[derive(Args, Default)]
pub struct CalibrateArgs {
    /// The quick decision job, by its id or its first characters as `jobs` lists them.
    pub(crate) job: String,
    #[command(flatten)]
    pub(crate) by: Questions,
    /// The job's set-up, by label or id, when it ran several.
    #[arg(long)]
    pub(crate) setup: Option<String>,
    /// How many files to decide by hand, drawn evenly from the lowest answer to the highest.
    #[arg(long, value_name = "FILES", default_value_t = kalamu_core::decision::SAMPLE_SIZE,
          value_parser = clap::value_parser!(u32).range(1..))]
    pub(crate) sample: u32,
    /// The most wrong files, in a hundred, the thresholds suggested may keep or set aside.
    #[arg(long, value_name = "PERCENT", default_value_t = 5,
          value_parser = clap::value_parser!(u32).range(0..=50))]
    pub(crate) most_wrong: u32,
    /// Also say what this threshold for keeping gets right; with --set-aside-below. With several
    /// questions, once for all of them or once for each.
    #[arg(
        long,
        value_name = "NUMBER",
        requires = "set_aside_below",
        allow_negative_numbers = true
    )]
    pub(crate) keep_at: Vec<f64>,
    /// The threshold for setting aside that goes with --keep-at.
    #[arg(
        long,
        value_name = "NUMBER",
        requires = "keep_at",
        allow_negative_numbers = true
    )]
    pub(crate) set_aside_below: Vec<f64>,
    /// Print the paths of the sample's files not decided yet, one a line, and nothing else.
    #[arg(long, conflicts_with_all = ["export_sample", "export_decisions", "compare_with"])]
    pub(crate) to_decide: bool,
    /// With --to-decide: write them to this text file instead.
    #[arg(long, value_name = "FILE", requires = "to_decide")]
    pub(crate) out: Option<PathBuf>,
    /// Export the sample as a blank CSV (`file,decision,source_id`, no probabilities) for a
    /// colleague to decide blindly.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["export_decisions", "compare_with"])]
    pub(crate) export_sample: Option<PathBuf>,
    /// Export the sample as a CSV with your current hand decisions (`keep` / `set_aside`).
    #[arg(long, value_name = "FILE", conflicts_with = "compare_with")]
    pub(crate) export_decisions: Option<PathBuf>,
    /// Compare your hand decisions on the sample against a colleague's CSV or TSV file
    /// (exact agreement, Cohen's kappa and disagreements).
    #[arg(long, value_name = "FILE")]
    pub(crate) compare_with: Option<PathBuf>,
    /// With --out, --export-sample or --export-decisions: replace the file when one is already
    /// there.
    #[arg(long)]
    pub(crate) replace: bool,
}

/// `19 right, 1 wrong (at most 24 % wrong among all files)`.
fn side(judged: &Judged) -> String {
    match judged.wrong_at_most {
        Some(most) => format!(
            "{} right, {} wrong (at most {:.0} % wrong among all files, at 95 % confidence)",
            judged.right,
            judged.wrong,
            (most * 100.0).ceil()
        ),
        None => "no file of the sample".into(),
    }
}

/// Converts a sample sheet read/parse error into its CLI exit code.
pub(crate) fn compare_failed(path: &std::path::Path, e: SampleCompareError) -> CliError {
    match e {
        SampleCompareError::Sheet(sheet) => CliError::Usage(format!("{}: {sheet}", path.display())),
        SampleCompareError::Io(io) if io.kind() == std::io::ErrorKind::NotFound => {
            CliError::NotFound(format!("{} cannot be found", path.display()))
        }
        SampleCompareError::Io(io) => {
            CliError::Other(format!("{} cannot be read: {io}", path.display()))
        }
    }
}

/// Prints inter-rater agreement between two people deciding the same sample.
fn say_agreement(agreed: &SampleAgreement, out: Out) {
    let summary = match agreed.agreement {
        Some(rate) => {
            let same = agreed.both_kept + agreed.both_set_aside;
            let kappa = match agreed.kappa {
                Some(k) => format!(", Cohen's kappa {k:.2}"),
                None => String::new(),
            };
            format!(
                "Agreement on {} of {} sample files decided by both: {:.0} % ({same} of {}{kappa}; \
                 {} both kept, {} both set aside, {} disagreed).",
                agreed.both,
                agreed.sampled,
                rate * 100.0,
                agreed.both,
                agreed.both_kept,
                agreed.both_set_aside,
                agreed.disagreements.len()
            )
        }
        None => format!(
            "No sample file was decided by both people ({} only by you, {} only in the file).",
            agreed.only_first, agreed.only_second
        ),
    };
    out.say(
        summary,
        json!({ "event": "sample_agreement", "agreement": agreed }),
    );
    if agreed.only_first > 0 || agreed.only_second > 0 {
        out.note(format!(
            "Decided by one person only: {} by you, {} in the colleague's file.",
            agreed.only_first, agreed.only_second
        ));
    }
    if agreed.unmatched > 0 {
        out.note(format!(
            "{} row(s) in the file matched no file of this sample.",
            agreed.unmatched
        ));
    }
    for d in &agreed.disagreements {
        let word = |keep| if keep { "keep" } else { "set aside" };
        out.say(
            format!(
                "Disagreed: {} (you: {}, colleague: {})",
                d.file_name,
                word(d.first_keep),
                word(d.second_keep)
            ),
            json!({ "event": "sample_disagreement", "disagreement": d }),
        );
    }
}

/// Runs `kalamu-cli calibrate`.
pub fn calibrate(shell: &Shell, asked: CalibrateArgs, out: Out) -> Result<Code, CliError> {
    if asked.replace
        && asked.out.is_none()
        && asked.export_sample.is_none()
        && asked.export_decisions.is_none()
    {
        return Err(CliError::Usage(
            "--replace goes with --out, --export-sample or --export-decisions".into(),
        ));
    }
    let id = find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    if job.task != Task::QuickDecision {
        return Err(CliError::Usage(format!(
            "job {} is not a quick decision: `calibrate` checks a quick decision's thresholds",
            short(id)
        )));
    }
    let setup = find_setup(&job, asked.setup.as_deref())?.id;
    let sort = if !asked.keep_at.is_empty() {
        asked.by.at(&asked.keep_at, &asked.set_aside_below)?
    } else {
        // Asked for none, any that every kind of question takes: a probability of 1, or a
        // scale's first level. The sample is the same at any, and what they get right is then
        // not said.
        asked.by.at(&[1.0], &[1.0])?
    };
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let words = decided::words_for_setting(&shell.settings.language);
    let view = decided::view(&shell.engine, &projects, id, Some(setup), &sort, &words)
        .map_err(crate::decide::refused)?;
    if view.projects.is_empty() {
        return Err(crate::decide::refused(NotDecided::NoProject));
    }

    if let Some((to, include_decisions)) = asked
        .export_sample
        .as_deref()
        .map(|p| (p, false))
        .or_else(|| asked.export_decisions.as_deref().map(|p| (p, true)))
    {
        let to = session::resolve(to);
        crate::not_over(&to, asked.replace)?;
        let rows = decided::export_sample_sheet(&view, asked.sample, include_decisions, &to)
            .map_err(|e| CliError::Other(format!("{} could not be written: {e}", to.display())))?;
        out.say(
            format!("Wrote {rows} sample file(s) to {}", to.display()),
            json!({ "event": "written", "path": to, "files": rows }),
        );
        return Ok(Code::Done);
    }

    if let Some(other) = &asked.compare_with {
        let path = session::resolve(other);
        let agreed = decided::compare_sample_file(&view, asked.sample, &path)
            .map_err(|e| compare_failed(&path, e))?;
        say_agreement(&agreed, out);
        return Ok(Code::Done);
    }

    let found = decided::calibration(
        &view,
        &CalibrationAsked {
            size: asked.sample,
            most_wrong: f64::from(asked.most_wrong) / 100.0,
        },
    );

    let mut to_decide = Vec::new();
    for source in &found.files {
        let Some((file, decision)) = view
            .sort
            .files
            .iter()
            .zip(&view.decisions)
            .find(|(f, _)| f.source_id == *source)
        else {
            continue;
        };
        let by_hand = decision.by_hand.then_some(decision.decision).flatten();
        if asked.to_decide && by_hand.is_none() && asked.out.is_some() {
            to_decide.push(file.path.as_str());
        } else if asked.to_decide && by_hand.is_none() {
            out.say(
                &file.path,
                json!({ "event": "file", "file": file.file_name, "path": file.path,
                        "source": file.source_id }),
            );
        } else if out.json && !asked.to_decide {
            out.say(
                "",
                json!({ "event": "file", "file": file.file_name, "path": file.path,
                        "source": file.source_id, "decision": by_hand }),
            );
        }
    }
    if let Some(to) = &asked.out {
        return crate::listed::write(to, asked.replace, to_decide.into_iter(), out);
    }
    if asked.to_decide {
        return Ok(Code::Done);
    }

    let m = &found.measured;
    out.say(
        format!(
            "{} of the sample's {} files decided by hand, drawn from {}.",
            m.decided, m.sampled, found.drawn_from
        ),
        json!({ "event": "threshold_sample", "decided": m.decided, "sampled": m.sampled,
                "drawn_from": found.drawn_from }),
    );
    if m.decided < m.sampled {
        out.note(
            "Decide the others with `kalamu-cli projects decide`: --to-decide prints their paths.",
        );
    }
    if m.decided == 0 {
        return Ok(Code::Done);
    }
    for step in &found.steps {
        out.say(
            format!(
                "{:.2}  at or above: {} right, {} wrong; below: {} right, {} wrong",
                step.at, step.above.right, step.above.wrong, step.below.right, step.below.wrong
            ),
            json!({ "event": "threshold_step", "step": step }),
        );
    }
    if let [by] = view.sort.criteria.as_slice() {
        let places = places(&by.question.kind);
        if !asked.keep_at.is_empty() {
            out.say(
                format!(
                    "Kept at or above {:.places$}: {}. Set aside below {:.places$}: {}. Left to \
                     check: {}.",
                    by.keep_at,
                    side(&m.kept),
                    by.set_aside_below,
                    side(&m.set_aside),
                    m.check
                ),
                json!({ "event": "thresholds_measured", "keep_at": by.keep_at,
                        "set_aside_below": by.set_aside_below, "measured": m }),
            );
        }
        match &found.suggested {
            Some(s) => out.say(
                format!(
                    "Suggested: --keep-at {:.places$} --set-aside-below {:.places$}. Kept: {}. \
                     Set aside: {}. Left to check: {}.",
                    s.keep_at,
                    s.set_aside_below,
                    side(&s.measured.kept),
                    side(&s.measured.set_aside),
                    s.measured.check
                ),
                json!({ "event": "thresholds_suggested", "suggested": s }),
            ),
            None => out.note(
                "No thresholds to suggest: the sample needs files kept and files set aside by \
                 hand, and answers that tell them apart well enough for --most-wrong.",
            ),
        }
        return Ok(Code::Done);
    }

    if !asked.keep_at.is_empty() {
        out.say(
            format!(
                "Kept: {}. Set aside: {}. Left to check: {}.",
                side(&m.kept),
                side(&m.set_aside),
                m.check
            ),
            json!({ "event": "thresholds_measured", "criteria": criteria(&view.sort),
                    "together": view.sort.together, "measured": m }),
        );
    }
    match &found.suggested {
        Some(s) => {
            let keep_flags: Vec<String> = view
                .sort
                .criteria
                .iter()
                .zip(&s.criteria)
                .map(|(by, th)| {
                    let p = places(&by.question.kind);
                    format!("--keep-at {:.p$}", th.keep_at)
                })
                .collect();
            let aside_flags: Vec<String> = view
                .sort
                .criteria
                .iter()
                .zip(&s.criteria)
                .map(|(by, th)| {
                    let p = places(&by.question.kind);
                    format!("--set-aside-below {:.p$}", th.set_aside_below)
                })
                .collect();
            let suggested_criteria: Vec<_> = view
                .sort
                .criteria
                .iter()
                .zip(&s.criteria)
                .map(|(by, th)| {
                    json!({
                        "question": by.question.key,
                        "option": by.option,
                        "keep_at": th.keep_at,
                        "set_aside_below": th.set_aside_below,
                    })
                })
                .collect();
            out.say(
                format!(
                    "Suggested: {} {}. Kept: {}. Set aside: {}. Left to check: {}.",
                    keep_flags.join(" "),
                    aside_flags.join(" "),
                    side(&s.measured.kept),
                    side(&s.measured.set_aside),
                    s.measured.check
                ),
                json!({
                    "event": "thresholds_suggested",
                    "criteria": suggested_criteria,
                    "together": view.sort.together,
                    "suggested": s,
                }),
            );
        }
        None => out.note(
            "No thresholds to suggest: the sample needs files kept and files set aside by hand, \
             and answers that tell them apart well enough for --most-wrong.",
        ),
    }
    Ok(Code::Done)
}
