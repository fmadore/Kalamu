//! `kalamu-cli decide`: a finished quick decision's files kept, set aside or left to check by
//! hand at the thresholds of one question or several, as the job page's *Sort and decide* sorts
//! them and *Apply* gives them, by the same code (`crates/shell/src/decided.rs`, over the engine's
//! `decision_sort` and `kalamu_projects`' tags and record). `--dry-run` says the three counts;
//! `--list` prints one group's files, a path a line, or writes them to a file, for another
//! command to read (`run --files-from`). Nothing is ever sent: the answers are already stored.

use std::path::PathBuf;

use clap::{Args, ValueEnum};
use kalamu_core::Task;
use kalamu_core::decision::{Criterion, Group, QuestionKind, SortAsked, Together};
use kalamu_engine::{DecisionSort, SortedFile};
use serde_json::{Value, json};

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup};
use crate::output::{Out, short};
use crate::shell::Shell;
use kalamu_shell::decided::{self, ApplyChoices, NotDecided};

/// The questions a quick decision's files are sorted by, as `decide` and `calibrate` take them.
#[derive(Args, Default)]
pub(crate) struct Questions {
    /// The question to sort by, by its key (`text <job> --json` names each). KEY=OPTION measures
    /// one of its options, and KEY=no the no of a question answered by yes or no. Given again,
    /// the files are sorted by all these questions together: kept when every one keeps them,
    /// set aside as soon as one does.
    #[arg(long, value_name = "KEY[=OPTION]", required = true)]
    pub(crate) question: Vec<String>,
    /// For a single question with options, the option whose probability is measured, as
    /// KEY=OPTION says it.
    #[arg(long, value_name = "OPTION")]
    pub(crate) option: Option<String>,
    /// With several questions: keep a file as soon as one of them keeps it, and set it aside
    /// when every one does.
    #[arg(long)]
    pub(crate) any: bool,
}

impl Questions {
    /// What to sort by, each threshold given once for every question, or once for each in their
    /// order.
    pub(crate) fn at(&self, keep: &[f64], set_aside: &[f64]) -> Result<SortAsked, CliError> {
        let many = self.question.len();
        for (name, given) in [("--keep-at", keep), ("--set-aside-below", set_aside)] {
            if given.len() != 1 && given.len() != many {
                return Err(CliError::Usage(format!(
                    "{name} is given {} times for {many} question{}: give it once, or once for \
                     each question in the same order",
                    given.len(),
                    if many == 1 { "" } else { "s" }
                )));
            }
        }
        if self.option.is_some() && (many > 1 || self.question.iter().any(|q| q.contains('='))) {
            return Err(CliError::Usage(
                "--option goes with a single question: name each question's own as \
                 --question KEY=OPTION"
                    .into(),
            ));
        }
        // The one given for all, or each question's own.
        let of = |given: &[f64], n: usize| *given.get(n).unwrap_or(&given[0]);
        Ok(SortAsked {
            criteria: self
                .question
                .iter()
                .enumerate()
                .map(|(n, named)| {
                    // A key holds no `=`.
                    let (key, option) = match named.split_once('=') {
                        Some((key, option)) => (key, Some(option.to_string())),
                        None => (named.as_str(), self.option.clone()),
                    };
                    Criterion {
                        question: key.trim().to_string(),
                        option,
                        keep_at: of(keep, n),
                        set_aside_below: of(set_aside, n),
                    }
                })
                .collect(),
            together: if self.any {
                Together::Any
            } else {
                Together::Every
            },
        })
    }
}

/// What `decide` takes.
#[derive(Args, Default)]
pub struct DecideArgs {
    /// The quick decision job, by its id or its first characters as `jobs` lists them.
    pub(crate) job: String,
    #[command(flatten)]
    pub(crate) by: Questions,
    /// Keep the files at or above this: a probability from 0 to 1, or for a scale its mean
    /// level (from 1). With several questions, once for all of them or once for each.
    #[arg(
        long,
        value_name = "NUMBER",
        required = true,
        allow_negative_numbers = true
    )]
    pub(crate) keep_at: Vec<f64>,
    /// Set aside the files below this; between the two, a file is left to check by hand. The
    /// same as --keep-at to leave none.
    #[arg(
        long,
        value_name = "NUMBER",
        required = true,
        allow_negative_numbers = true
    )]
    pub(crate) set_aside_below: Vec<f64>,
    /// The job's set-up, by label or id, when it ran several.
    #[arg(long)]
    pub(crate) setup: Option<String>,
    /// Only say how many files fall in each group, and with --json each file; nothing is
    /// tagged.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Print one group's files, one path a line, and tag nothing.
    #[arg(long, value_name = "GROUP", conflicts_with = "dry_run")]
    pub(crate) list: Option<Listed>,
    /// With --list: write them to this text file instead, for `run --files-from`.
    #[arg(long, value_name = "FILE", requires = "list")]
    pub(crate) out: Option<PathBuf>,
    /// With --out: replace the file when one is already there.
    #[arg(long, requires = "out")]
    pub(crate) replace: bool,
    /// Also overwrite decisions given by hand (a screening's Keep or Set aside, a file to
    /// check decided in the app); they are left as they are otherwise.
    #[arg(long)]
    pub(crate) overwrite_by_hand: bool,
    /// Take Keep or Set aside off the files left to check; they keep it otherwise.
    #[arg(long)]
    pub(crate) clear_to_check: bool,
    /// Record what a sample of this many files, decided by hand, says of the thresholds
    /// (`calibrate` names the files).
    #[arg(long, value_name = "FILES", value_parser = clap::value_parser!(u32).range(1..))]
    pub(crate) sample: Option<u32>,
    /// With --sample: record inter-rater agreement against a colleague's CSV or TSV decisions
    /// file in the job's memo.
    #[arg(long, value_name = "FILE", requires = "sample")]
    pub(crate) compare_with: Option<PathBuf>,
}

/// A group `--list` prints.
#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Listed {
    Kept,
    Check,
    SetAside,
}

impl Listed {
    fn group(self) -> Group {
        match self {
            Self::Kept => Group::Kept,
            Self::Check => Group::Check,
            Self::SetAside => Group::SetAside,
        }
    }
}

/// A refusal to sort or decide, with its exit code.
pub(crate) fn refused(e: NotDecided) -> CliError {
    match e {
        NotDecided::Engine(e) => e.into(),
        NotDecided::Project(e) => crate::projects::refused(e),
        NotDecided::NoProject => CliError::Usage(
            "keeping and setting aside need the job's files in a project: tie the job to one \
             with `kalamu-cli projects attach`; --list names each group's files without one"
                .into(),
        ),
    }
}

/// The decimals a question's thresholds are said with: a probability's two, a level's one.
pub(crate) fn places(kind: &QuestionKind) -> usize {
    match kind {
        QuestionKind::Scale { .. } => 1,
        QuestionKind::YesNo { .. } | QuestionKind::Choice { .. } => 2,
    }
}

/// The questions sorted by and their thresholds, for a script.
pub(crate) fn criteria(sort: &DecisionSort) -> Value {
    let one = |by: &kalamu_engine::SortedBy| {
        json!({
            "question": by.question.key,
            "option": by.option,
            "keep_at": by.keep_at,
            "set_aside_below": by.set_aside_below,
            "kept": by.counts.kept,
            "check": by.counts.check,
            "set_aside": by.counts.set_aside,
        })
    };
    sort.criteria.iter().map(one).collect()
}

/// A file's line for a script: where it falls, what each question measured, and, sorted by a
/// single one, its value.
fn file_line(sort: &DecisionSort, file: &SortedFile) -> Value {
    let answers: Vec<Value> = sort
        .criteria
        .iter()
        .zip(&file.by)
        .map(|(by, placed)| {
            json!({
                "question": by.question.key,
                "option": by.option,
                "value": placed.value,
                "group": placed.group,
                "why": placed.why,
            })
        })
        .collect();
    let mut line = json!({
        "event": "file",
        "group": file.group,
        "file": file.file_name,
        "path": file.path,
        "source": file.source_id,
        "answers": answers,
    });
    if let [placed] = file.by.as_slice() {
        line["value"] = json!(placed.value);
    }
    line
}

/// How many files each question alone puts in each group, when there are several, then how many
/// they do together.
fn say_counts(sort: &DecisionSort, out: Out) {
    if sort.criteria.len() > 1 && !out.json {
        for by in &sort.criteria {
            let option = by.option.as_ref().map(|o| format!("={o}"));
            out.say(
                format!(
                    "{}{}  {}",
                    by.question.key,
                    option.unwrap_or_default(),
                    by.counts.words()
                ),
                Value::Null,
            );
        }
    }
    let together = match (sort.criteria.len(), sort.together) {
        (0 | 1, _) => "",
        (_, Together::Every) => "Every question together  ",
        (_, Together::Any) => "Any of the questions  ",
    };
    let mut line = json!({
        "event": "counts",
        "kept": sort.counts.kept,
        "check": sort.counts.check,
        "set_aside": sort.counts.set_aside,
        "criteria": criteria(sort),
        "together": sort.together,
    });
    if let [by] = sort.criteria.as_slice() {
        line["keep_at"] = json!(by.keep_at);
        line["set_aside_below"] = json!(by.set_aside_below);
    }
    out.say(format!("{together}{}", sort.counts.words()), line);
}

/// Runs `kalamu-cli decide`.
pub fn decide(shell: &Shell, asked: DecideArgs, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    if job.task != Task::QuickDecision {
        return Err(CliError::Usage(format!(
            "job {} is not a quick decision: `decide` sorts a quick decision's answers",
            short(id)
        )));
    }
    let setup = find_setup(&job, asked.setup.as_deref())?.id;
    let sort = asked.by.at(&asked.keep_at, &asked.set_aside_below)?;
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let words = decided::words_for_setting(&shell.settings.language);
    let view =
        decided::view(&shell.engine, &projects, id, Some(setup), &sort, &words).map_err(refused)?;

    if let Some(listed) = asked.list {
        let group = listed.group();
        let files = view.sort.files.iter().filter(|f| f.group == group);
        if let Some(to) = &asked.out {
            let files = files.map(|f| f.path.as_str());
            return crate::listed::write(to, asked.replace, files, out);
        }
        for file in files {
            out.say(&file.path, file_line(&view.sort, file));
        }
        return Ok(Code::Done);
    }

    // A threshold belongs to the model as it stood: said before anything is decided.
    if view.sort.models.len() > 1 {
        out.say(
            format!(
                "Note: these answers came from more than one exact model ({}): a threshold set \
                 on one does not carry to the other.",
                view.sort.models.join(", ")
            ),
            json!({ "event": "models_mixed", "models": view.sort.models }),
        );
    }
    if asked.dry_run {
        if out.json {
            for (file, decision) in view.sort.files.iter().zip(&view.decisions) {
                let mut line = file_line(&view.sort, file);
                line["why"] = json!(file.why);
                line["decision"] = json!(decision.decision);
                line["by_hand"] = json!(decision.by_hand);
                out.say("", line);
            }
        }
        say_counts(&view.sort, out);
        if view.projects.is_empty() {
            out.note("None of these files is a project's document: there is nothing to tag.");
        }
        return Ok(Code::Done);
    }

    let agreement = match (asked.sample, &asked.compare_with) {
        (Some(sample), Some(other)) => {
            let path = crate::session::resolve(other);
            Some(
                decided::compare_sample_file(&view, sample, &path)
                    .map_err(|e| crate::calibrate::compare_failed(&path, e))?,
            )
        }
        _ => None,
    };

    let applied = decided::apply(
        &shell.engine,
        &projects,
        id,
        Some(setup),
        &sort,
        ApplyChoices {
            overwrite_by_hand: asked.overwrite_by_hand,
            clear_check: asked.clear_to_check,
            sample: asked.sample,
            agreement,
        },
        &words,
    )
    .map_err(refused)?;
    say_counts(&view.sort, out);
    let how = match view.sort.criteria.as_slice() {
        [by] => {
            let places = places(&by.question.kind);
            format!(
                "kept at or above {:.places$}, set aside below {:.places$}",
                by.keep_at, by.set_aside_below
            )
        }
        several => format!("{} questions, each with its thresholds", several.len()),
    };
    for project in &applied {
        let by_hand = if asked.overwrite_by_hand {
            format!("{} decided by hand overwritten", project.overwritten)
        } else {
            format!("{} decided by hand left as they were", project.left_by_hand)
        };
        out.say(
            format!(
                "“{}”: {} kept, {} set aside, {} cleared; {by_hand}; recorded in a memo on the \
                 job ({how})",
                project.project_name, project.kept, project.set_aside, project.cleared,
            ),
            json!({ "event": "applied", "project": project.project_id, "applied": project }),
        );
    }
    Ok(Code::Done)
}
