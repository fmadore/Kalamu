//! `kalamu-cli calibrate`: a finished quick decision's thresholds checked on a sample of its
//! files decided by hand, as *Check the thresholds* on the job's page checks them and by the
//! same code (`crates/shell/src/decided.rs`, over the engine's `DecisionSort::calibrate`). It
//! names the files to decide, which `projects decide` decides, then says how many of them each
//! threshold gets right and which two thresholds would leave the fewest to check. It tags
//! nothing and sends nothing.

use std::path::PathBuf;

use clap::Args;
use kalamu_core::Task;
use kalamu_core::decision::{CalibrationAsked, Judged};
use serde_json::json;

use crate::decide::{Questions, criteria, places};
use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup};
use crate::output::{Out, short};
use crate::shell::Shell;
use kalamu_shell::decided::{self, NotDecided};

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
    /// questions, which are suggested none, once for all of them or once for each; not needed
    /// with --to-decide.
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
    #[arg(long)]
    pub(crate) to_decide: bool,
    /// With --to-decide: write them to this text file instead.
    #[arg(long, value_name = "FILE", requires = "to_decide")]
    pub(crate) out: Option<PathBuf>,
    /// With --out: replace the file when one is already there.
    #[arg(long, requires = "out")]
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

/// Runs `kalamu-cli calibrate`.
pub fn calibrate(shell: &Shell, asked: CalibrateArgs, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    if job.task != Task::QuickDecision {
        return Err(CliError::Usage(format!(
            "job {} is not a quick decision: `calibrate` checks a quick decision's thresholds",
            short(id)
        )));
    }
    let setup = find_setup(&job, asked.setup.as_deref())?.id;
    let several = asked.by.question.len() > 1;
    let sort = if !asked.keep_at.is_empty() {
        asked.by.at(&asked.keep_at, &asked.set_aside_below)?
    } else if several && !asked.to_decide {
        return Err(CliError::Usage(
            "with several questions, give --keep-at and --set-aside-below: the sample says how \
             many files they get right together, and suggests none"
                .into(),
        ));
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
    let [by] = view.sort.criteria.as_slice() else {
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
        out.note(
            "These are your questions together. Try other thresholds of any of them: the sample \
             stays the same.",
        );
        return Ok(Code::Done);
    };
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
                "Suggested: --keep-at {:.places$} --set-aside-below {:.places$}. Kept: {}. Set \
                 aside: {}. Left to check: {}.",
                s.keep_at,
                s.set_aside_below,
                side(&s.measured.kept),
                side(&s.measured.set_aside),
                s.measured.check
            ),
            json!({ "event": "thresholds_suggested", "suggested": s }),
        ),
        None => out.note(
            "No thresholds to suggest: the sample needs files kept and files set aside by hand, \
             and answers that tell them apart well enough for --most-wrong.",
        ),
    }
    Ok(Code::Done)
}
