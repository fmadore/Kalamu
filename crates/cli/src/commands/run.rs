//! `run`: what it is asked, and a job made of it as New job makes one, refused as the app
//! refuses it, started and followed.

use std::path::PathBuf;

use kalamu_core::{OutputDestination, SourceFile};
use kalamu_engine::NewJob;
use serde_json::json;

use super::{Begin, agree, estimate_only, estimate_usd, follow, frozen, inspect};
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// What `run` takes.
#[derive(clap::Args)]
pub struct RunArgs {
    /// The saved pipeline, by name (any case) or id. Without it, the set-up is made of
    /// --task, --model, --prompt and the rest, as `pipelines new` takes them.
    #[arg(long, short, conflicts_with_all = ["task", "models", "prompts", "reasoning", "languages", "pace", "formats"])]
    pipeline: Option<String>,
    #[command(flatten)]
    choices: crate::pipelines::Choices,
    /// The files to read, folders of them (walked as New job walks a folder dropped on it), or
    /// public YouTube videos by their https:// link (results then need --out or a pipeline that
    /// names a folder).
    #[arg(
        value_name = "FILE",
        required_unless_present = "text_of",
        conflicts_with = "text_of"
    )]
    files: Vec<PathBuf>,
    /// Read a finished job's text instead of files: its corrected text, frozen as the app's
    /// *Use this text* freezes it, so later corrections do not change what this job reads.
    #[arg(long, value_name = "JOB")]
    text_of: Option<String>,
    /// With --text-of: the set-up of a comparison whose text to read, by its label.
    #[arg(long, value_name = "LABEL", requires = "text_of")]
    setup: Option<String>,
    /// With --text-of: only this file of the job, by its name.
    #[arg(long, value_name = "FILE", requires = "text_of")]
    source: Option<String>,
    /// The job's name; the pipeline's by default.
    #[arg(long)]
    name: Option<String>,
    /// Write the results into this folder, rather than where the pipeline says.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// The most the job may spend, in US dollars; Settings' default ceiling otherwise.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
    /// Agree, for this run, to send the files to the providers the pipeline names.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
    /// Read the files and say their warnings and the estimate, then stop: no job is made and
    /// nothing is sent.
    #[arg(long)]
    dry_run: bool,
    /// Try a sample first: only this many pages of each document, then `kalamu-cli sample
    /// rest` reads the rest without paying for them again.
    #[arg(long, value_name = "PAGES")]
    sample: Option<u32>,
    /// With --sample: pages spread through each document rather than the first ones.
    #[arg(long, requires = "sample")]
    spread: bool,
}

impl RunArgs {
    pub fn asked(self) -> Result<RunAsked, CliError> {
        if self.pipeline.is_none() && !self.choices.any() {
            return Err(CliError::Usage(
                "name a saved pipeline with --pipeline, or the task with --task (and the model \
                 with --model)"
                    .into(),
            ));
        }
        Ok(RunAsked {
            pipeline: self.pipeline.unwrap_or_default(),
            choices: self.choices,
            files: self.files,
            text_of: self.text_of.map(|job| TextOf {
                job,
                setup: self.setup,
                source: self.source,
            }),
            name: self.name,
            out: self.out,
            ceiling: crate::checked_ceiling(self.ceiling)?,
            allow_send: self.allow_send,
            dry_run: self.dry_run,
            sample: crate::sample::pages(self.sample, self.spread)?,
        })
    }
}

/// What `run` was asked.
#[derive(Default)]
pub struct RunAsked {
    /// The saved pipeline's name (any case) or id; none (empty) for a set-up made of
    /// `choices`.
    pub pipeline: String,
    /// The set-up's choices when no pipeline is named, as `pipelines new` takes them.
    pub choices: crate::pipelines::Choices,
    /// Files, folders and YouTube links; none with `text_of`.
    pub files: Vec<PathBuf>,
    /// A finished job's corrected text to read instead of files.
    pub text_of: Option<TextOf>,
    /// The job's name; the pipeline's when absent.
    pub name: Option<String>,
    /// Results into this folder rather than where the pipeline says.
    pub out: Option<PathBuf>,
    /// The most the job may spend, in US dollars; Settings' default ceiling when absent.
    pub ceiling: Option<f64>,
    pub allow_send: bool,
    /// The warnings and the estimate only: nothing made, nothing sent.
    pub dry_run: bool,
    /// A sample of so many pages of each document, spread through it when `true`.
    pub sample: Option<(u32, bool)>,
}

/// The finished job whose corrected text a new job reads (`run --text-of`).
#[derive(Default)]
pub struct TextOf {
    pub job: String,
    /// A comparison's set-up, by its label; the job's only one otherwise.
    pub setup: Option<String>,
    /// One of its files, by name; all of them otherwise.
    pub source: Option<String>,
}

/// A saved pipeline, or a set-up made of what was typed, run on `files` (or on a finished
/// job's text): a job made as New job makes one, refused as the app refuses it, started, and
/// followed until it ends. With `dry_run`, only what New job shows before Start: each file's
/// warnings and the estimate.
pub async fn run(shell: &Shell, asked: RunAsked, out: Out) -> Result<Code, CliError> {
    let saved = match asked.pipeline.trim() {
        "" => None,
        name => Some(crate::pipelines::find(shell, name)?),
    };
    let task = match &saved {
        Some(pipeline) => pipeline.task,
        None => crate::pipelines::task_of(shell, &asked.choices)?,
    };
    let sources = match &asked.text_of {
        Some(of) => frozen(shell, of, out)?,
        None => inspect(&shell.engine, &asked.files, task, out)?,
    };
    let pipeline = match saved {
        Some(pipeline) => pipeline,
        None => {
            let needs = kalamu_catalog::needs_of(task, &sources);
            let mut made = crate::pipelines::made(shell, &asked.choices, &needs)?;
            made.name = suggested_name(&asked.files, &sources, asked.text_of.is_some());
            made
        }
    };
    let what = with_what(&pipeline);
    let mut new = NewJob::from_pipeline(&pipeline, sources);
    // The export choices New job takes from Settings › Export.
    new.output.options = shell.settings.export_options.clone();
    if let Some(name) = asked.name.filter(|n| !n.trim().is_empty()) {
        new.name = name;
    }
    if let Some(folder) = &asked.out {
        let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.clone());
        new.output.destination = OutputDestination::Folder(folder.display().to_string());
    }
    crate::sample::apply(shell, &mut new, asked.sample)?;
    // A project kept on this computer first: its refusal says more than the consent's.
    shell.engine.check_kept_new(&new, None)?;
    let pipeline_id = (!pipeline.id.is_empty()).then_some(pipeline.id.as_str());
    if asked.dry_run {
        return estimate_only(shell, &new, (&what, pipeline_id), out);
    }
    agree(
        shell,
        NewJob::providers_of(&new.setups),
        asked.allow_send,
        out,
    )?;
    let estimate_usd = estimate_usd(shell, &new);
    let job = shell.engine.create_job_for(new, None)?;
    if asked.ceiling.is_some() {
        shell.engine.set_job_ceiling(job.id, asked.ceiling)?;
    }
    out.say(
        format!(
            "Job {} “{}”: {} file(s) with {what}, estimated {}",
            short(job.id),
            job.name,
            job.sources.len(),
            usd(estimate_usd)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "pipeline": pipeline_id,
            "files": job.sources.len(),
            "estimate_usd": estimate_usd,
        }),
    );
    follow(shell, &job, Begin::Start, out).await
}

/// What a job runs with, in words: a saved pipeline's name, or its models.
fn with_what(pipeline: &kalamu_prompts::Pipeline) -> String {
    if !pipeline.id.is_empty() {
        return format!("“{}”", pipeline.name);
    }
    pipeline
        .setups
        .iter()
        .map(|s| format!("{}/{}", s.provider.as_str(), s.model))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// The name New job suggests for what was added: a folder's name when one folder gave several
/// files, else the first file's (a video's title, a frozen text's name without its `.txt` or
/// `.pdf`).
fn suggested_name(added: &[PathBuf], sources: &[SourceFile], frozen: bool) -> String {
    if let [folder] = added
        && sources.len() > 1
        && folder.is_dir()
        && let Some(name) = folder.file_name()
    {
        return name.to_string_lossy().into_owned();
    }
    let Some(first) = sources.first() else {
        return String::new();
    };
    if let Some(title) = first.title.as_deref().filter(|t| !t.is_empty()) {
        return title.to_string();
    }
    let name = first.file_name.as_str();
    if frozen {
        for end in [".txt", ".pdf"] {
            if let Some(stem) = name.strip_suffix(end) {
                return stem.to_string();
            }
        }
    }
    name.to_string()
}
