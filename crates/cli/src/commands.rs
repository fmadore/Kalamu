//! The commands that make and run work, each at the engine's level and through it alone: what
//! the app's New job, Start and *Retry* do, with the same refusals, which live in the engine (a
//! project kept on this computer, a spending ceiling, a missing key) or are asked of it (consent
//! to send).

use std::collections::HashMap;
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use kalamu_core::{
    Job, JobId, JobStatus, OutputDestination, Pace, PieceStatus, ProgressEvent, ProviderId,
    SourceFile, Task,
};
use kalamu_engine::{Engine, EstimateRequest, NewJob};
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup, find_source, status_words, summary};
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

/// What `resume` and `retry` take.
#[derive(clap::Args)]
pub struct ResumeArgs {
    /// The job's id, or its first characters as `jobs` lists them.
    job: String,
    /// A new ceiling for the job, in US dollars.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
    /// Agree, for this run, to send the files to the job's providers.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
}

impl ResumeArgs {
    pub fn asked(self) -> Result<ResumeAsked, CliError> {
        Ok(ResumeAsked {
            job: self.job,
            ceiling: crate::checked_ceiling(self.ceiling)?,
            allow_send: self.allow_send,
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

/// What `resume` and `retry` were asked.
pub struct ResumeAsked {
    pub job: String,
    pub ceiling: Option<f64>,
    pub allow_send: bool,
}

/// How a job followed to its end is set going.
#[derive(Clone, Copy)]
pub(crate) enum Begin {
    /// Started or resumed where it stopped.
    Start,
    /// Its failed pieces put back, then started.
    Retry,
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

/// The estimate New job shows for `new`.
pub(crate) fn estimate(shell: &Shell, new: &NewJob) -> kalamu_engine::Estimate {
    shell.engine.estimate(&EstimateRequest {
        task: new.task,
        sources: new.sources.clone(),
        setups: new.setups.clone(),
        sample_pages: new.settings.sample_pages,
        sample_spread: new.settings.sample_spread,
    })
}

/// The whole job's price at its pace: economy mode's batches cost less than the usual price.
fn at_pace(new: &NewJob, estimate: &kalamu_engine::Estimate) -> Option<f64> {
    match new.settings.pace {
        Pace::Fast => estimate.total_usd,
        Pace::Economy => estimate.total_economy_usd,
    }
}

pub(crate) fn estimate_usd(shell: &Shell, new: &NewJob) -> Option<f64> {
    at_pace(new, &estimate(shell, new))
}

/// `run --dry-run`: the estimate New job shows, set-up by set-up, and the providers that would
/// still need the researcher's consent; no job made, nothing sent.
pub(crate) fn estimate_only(
    shell: &Shell,
    new: &NewJob,
    (what, pipeline): (&str, Option<&str>),
    out: Out,
) -> Result<Code, CliError> {
    let estimate = estimate(shell, new);
    let total = at_pace(new, &estimate);
    for row in &estimate.rows {
        let price = if row.nothing_to_pay {
            "nothing to pay".to_string()
        } else {
            usd(match new.settings.pace {
                Pace::Fast => row.estimate.usd,
                // Work the run sends at once whatever the pace is at the usual price.
                Pace::Economy => row.estimate.economy_usd.or(row.estimate.usd),
            })
        };
        let step = if row.merge { " (combining step)" } else { "" };
        out.note(format!(
            "  {}/{}{step}: {} page(s) or piece(s), {price}",
            row.provider.as_str(),
            row.model,
            row.pages
        ));
        for long in &row.too_long {
            out.note(format!(
                "  {}: too long for {}, which would refuse the job",
                long.file, row.model
            ));
        }
    }
    for provider in &providers_needing_consent(shell, new) {
        out.note(format!(
            "  sends the files to {provider}: running it needs --allow-send, or your consent in \
             Kalamu"
        ));
    }
    out.say(
        format!(
            "Would make “{}”: {} file(s) with {what}, estimated {}. Nothing made, nothing sent.",
            new.name,
            new.sources.len(),
            usd(total)
        ),
        json!({
            "event": "estimate",
            "name": new.name,
            "pipeline": pipeline,
            "files": new.sources.len(),
            "estimate_usd": total,
            "pace": new.settings.pace,
            "needs_consent": providers_needing_consent(shell, new),
            "estimate": estimate,
        }),
    );
    Ok(Code::Done)
}

/// The names of the providers `new` sends to that the researcher has not agreed to in Kalamu.
fn providers_needing_consent(shell: &Shell, new: &NewJob) -> Vec<String> {
    let ask = shell.engine.unconsented(
        &shell.settings.ai_consent,
        NewJob::providers_of(&new.setups),
    );
    ask.iter()
        .map(|id| provider_names(&shell.engine, std::slice::from_ref(id)))
        .collect()
}

/// A paused, interrupted or unfinished job started again where it stopped: nothing done is sent
/// again, as from the app's Start.
pub async fn resume(shell: &Shell, asked: ResumeAsked, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    let job = ready(shell, id, &asked, out)?;
    follow(shell, &job, Begin::Start, out).await
}

/// A job's failed pieces put back and the job started again, as the app's *Retry* does, then
/// followed until it ends; refused, as `resume` is, before any piece is touched.
pub async fn retry(shell: &Shell, asked: ResumeAsked, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    if summary(&shell.engine, id)?.pieces_failed == 0 {
        return Err(CliError::Usage(format!(
            "job {} has no failed pieces: `kalamu-cli resume` goes on with a paused or \
             unfinished one",
            short(id)
        )));
    }
    let job = ready(shell, id, &asked, out)?;
    follow(shell, &job, Begin::Retry, out).await
}

/// A job about to be resumed or retried, refused as the app's Start refuses it (a project kept
/// on this computer, then consent), its new ceiling set.
fn ready(shell: &Shell, id: JobId, asked: &ResumeAsked, out: Out) -> Result<Job, CliError> {
    shell.engine.check_kept_job(id)?;
    agree(
        shell,
        shell.engine.providers_ahead(id)?,
        asked.allow_send,
        out,
    )?;
    if asked.ceiling.is_some() {
        shell.engine.set_job_ceiling(id, asked.ceiling)?;
    }
    Ok(shell.engine.job(id)?)
}

/// Whether the researcher, asked `question` at a terminal, says yes; never asked of a script
/// (`--json`, or no terminal), which says so with a flag instead.
pub(crate) fn confirmed(out: Out, question: &str) -> bool {
    if out.json || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return false;
    }
    eprint!("{question}");
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().lock().read_line(&mut answer);
    matches!(answer.trim(), "y" | "Y" | "yes" | "Yes")
}

/// Refuses work that would send files to a provider the researcher has not agreed to, unless
/// `allow_send` (`--allow-send`, `--yes`) or, at a terminal, their answer agrees for this run;
/// or that names a provider the engine does not know (a server since removed). Consent given in
/// the app's Settings counts here too; consent given here is for this run only, and never
/// written.
pub(crate) fn agree(
    shell: &Shell,
    providers: Vec<ProviderId>,
    allow_send: bool,
    out: Out,
) -> Result<(), CliError> {
    for provider in &providers {
        shell.engine.provider(provider)?;
    }
    let ask = shell
        .engine
        .unconsented(&shell.settings.ai_consent, providers);
    if ask.is_empty() || allow_send {
        return Ok(());
    }
    let names = provider_names(&shell.engine, &ask);
    if confirmed(
        out,
        &format!("This job sends your files to {names}. Send them? [y/N] "),
    ) {
        return Ok(());
    }
    Err(CliError::Consent(names))
}

/// The providers' names as the catalogue gives them, a server of one's own by its name.
fn provider_names(engine: &Engine, ids: &[ProviderId]) -> String {
    let catalog = engine.catalog();
    ids.iter()
        .map(|id| {
            catalog
                .providers
                .iter()
                .find(|p| p.id == *id)
                .map_or_else(|| id.as_str().to_string(), |p| p.name.clone())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// A YouTube link named among the files (`https://…`), read as New job reads a pasted link: the
/// video is not fetched, and its title is not asked of YouTube (#476).
fn youtube_link(file: &std::path::Path) -> Option<&str> {
    file.to_str()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
}

/// A finished job's corrected text frozen as the app's *Use this text* freezes it
/// ([`Engine::snapshot_sources`]), for a new job to read.
pub(crate) fn frozen(shell: &Shell, of: &TextOf, out: Out) -> Result<Vec<SourceFile>, CliError> {
    let id = find_job(&shell.engine, &of.job)?;
    let job = shell.engine.job(id)?;
    let setup = find_setup(&job, of.setup.as_deref())?;
    let only = of
        .source
        .as_deref()
        .map(|s| find_source(&job, s).map(|s| s.id))
        .transpose()?;
    let sources = shell.engine.snapshot_sources(id, setup.id, only)?;
    if sources.is_empty() {
        return Err(CliError::Usage(format!(
            "job {} has no text read yet to freeze",
            short(id)
        )));
    }
    for source in &sources {
        out.say(
            format!(
                "{}: the text of job {} as corrected, frozen",
                source.file_name,
                short(id)
            ),
            json!({
                "event": "frozen",
                "file": source.file_name,
                "path": source.path,
                "from_job": id,
                "setup": setup.label,
            }),
        );
    }
    Ok(sources)
}

/// The files read as New job reads them, folders walked as it walks a folder dropped on it
/// ([`kalamu_media::expand`]), and YouTube links as its *Read a YouTube video* does, the videos
/// first; one that cannot be found or read stops the command before any job is made. What a
/// folder or a file gave the pipeline's task nothing to read is set aside and said, as New job
/// sets it aside; each file's warnings (a page too small, a recording too quiet) are said.
pub(crate) fn inspect(
    engine: &Engine,
    files: &[PathBuf],
    task: Task,
    out: Out,
) -> Result<Vec<SourceFile>, CliError> {
    if files.is_empty() {
        return Err(CliError::Usage("name at least one file to read".into()));
    }
    let (links, files): (Vec<&PathBuf>, Vec<&PathBuf>) =
        files.iter().partition(|f| youtube_link(f).is_some());
    let mut sources = Vec::new();
    for link in links.iter().filter_map(|l| youtube_link(l)) {
        let video = engine
            .inspect_links(&[link])
            .pop()
            .ok_or_else(|| CliError::Other(format!("{link} cannot be read")))?
            .map_err(|e| CliError::Other(format!("{link} cannot be read: {e}")))?;
        sources.push(video);
    }
    if files.is_empty() {
        return Ok(sources);
    }
    // Resolve relative paths to absolute before storing in SQLite so `resume` from another
    // working directory, `BesideSources`, and the desktop app always find the files.
    let mut named = Vec::new();
    for path in files {
        let path = std::path::absolute(path).unwrap_or_else(|_| path.clone());
        if !path.exists() {
            return Err(CliError::NotFound(format!(
                "{} cannot be found",
                path.display()
            )));
        }
        named.push(path.display().to_string());
    }
    let expanded = kalamu_media::expand(named, task);
    for refused in &expanded.refused {
        set_aside(refused, task, out);
    }
    if expanded.paths.is_empty() {
        if !sources.is_empty() {
            return Ok(sources);
        }
        return Err(CliError::Usage(format!(
            "nothing named holds a file a {} job reads",
            task.as_str()
        )));
    }
    for (path, inspected) in expanded.paths.iter().zip(engine.inspect(&expanded.paths)) {
        let (source, warnings) =
            inspected.map_err(|e| CliError::Other(format!("{path} cannot be read: {e}")))?;
        for warning in warnings {
            // The interface words each warning in the researcher's language; here, its kind.
            let value = serde_json::to_value(&warning.kind).unwrap_or_default();
            let kind = value["kind"]
                .as_str()
                .unwrap_or("warning")
                .replace('_', " ");
            out.say(
                format!("{}: warning, {kind}", source.file_name),
                json!({ "event": "warning", "file": source.file_name, "warning": warning }),
            );
        }
        sources.push(source);
    }
    Ok(sources)
}

/// A file or folder named that gave the task nothing to read, said as New job sets it aside:
/// a file of a kind another task reads, a file Kalamu does not read, or a folder with nothing
/// the task reads inside.
fn set_aside(refused: &kalamu_media::Refused, task: Task, out: Out) {
    let kind = refused
        .kind
        .and_then(|k| serde_json::to_value(k).ok())
        .and_then(|v| v.as_str().map(str::to_string));
    let why = match (&kind, refused.folder) {
        (_, true) => format!("nothing inside that a {} job reads", task.as_str()),
        (Some(kind), false) => {
            format!("a {kind} file, which a {} job does not read", task.as_str())
        }
        (None, false) => "a kind of file Kalamu does not read".to_string(),
    };
    out.say(
        format!("{}: set aside, {why}", refused.file_name),
        json!({
            "event": "set_aside",
            "path": refused.path,
            "file": refused.file_name,
            "folder": refused.folder,
            "kind": kind,
        }),
    );
}

/// Starts the job (its failed pieces put back first, for [`Begin::Retry`]) and writes its
/// progress until it ends; Ctrl+C pauses it, waits for the pieces in flight to finish (Ctrl+C
/// again stops them at once), and ends with [`Code::Interrupted`].
pub(crate) async fn follow(
    shell: &Shell,
    job: &Job,
    begin: Begin,
    out: Out,
) -> Result<Code, CliError> {
    let engine = &shell.engine;
    let files: HashMap<_, _> = job
        .sources
        .iter()
        .map(|s| (s.id, s.file_name.clone()))
        .collect();
    let labels: HashMap<_, _> = job.setups.iter().map(|s| (s.id, s.label.clone())).collect();
    // Subscribed before the start, so that no event is missed.
    let mut events = engine.subscribe();
    match begin {
        Begin::Start => engine.start(job.id)?,
        Begin::Retry => engine.retry_failed(job.id)?,
    }
    let mut interrupted = false;
    let (mut total, mut finished) = (0u32, 0u32);
    let status = loop {
        let event = tokio::select! {
            event = events.recv() => event,
            _ = tokio::signal::ctrl_c() => {
                // The engine's own rule (#388): a first pause lets the pieces in flight finish
                // and keeps them, a second stops work on this computer at once.
                out.note(if interrupted {
                    "Stopping now: a piece cut short is done again on resume…"
                } else {
                    "Pausing the job: the pieces in progress finish first, and are kept. \
                     Ctrl+C again stops now…"
                });
                interrupted = true;
                engine.pause(job.id);
                continue;
            }
        };
        let event = match event {
            Ok(event) => event,
            Err(RecvError::Lagged(_)) => {
                if !engine.is_running(job.id) {
                    break shell.engine.job(job.id)?.status;
                }
                continue;
            }
            Err(RecvError::Closed) => break shell.engine.job(job.id)?.status,
        };
        if !belongs(&event, job.id) {
            continue;
        }
        if out.json {
            out.say("", json!({ "event": "progress", "progress": event }));
        }
        match event {
            ProgressEvent::JobStarted {
                pieces_total,
                pieces_finished,
                ..
            } => {
                (total, finished) = (pieces_total, pieces_finished);
                out.note(format!(
                    "Started: {finished} of {total} pieces already done"
                ));
            }
            ProgressEvent::PieceUpdated {
                setup_id,
                source_id,
                piece,
                status,
                error,
                ..
            } if matches!(
                status,
                PieceStatus::Done | PieceStatus::Cached | PieceStatus::Failed
            ) =>
            {
                finished += 1;
                total = total.max(finished);
                let file = files.get(&source_id).map_or("?", String::as_str);
                let setup = if labels.len() > 1 {
                    format!(" ({})", labels.get(&setup_id).map_or("?", String::as_str))
                } else {
                    String::new()
                };
                let what = match (status, error) {
                    (PieceStatus::Failed, Some(e)) => format!("failed: {e}"),
                    (PieceStatus::Failed, None) => "failed".into(),
                    (PieceStatus::Cached, _) => "done (already read)".into(),
                    _ => "done".into(),
                };
                let piece = match piece.label() {
                    label if label.is_empty() => String::new(),
                    label => format!(" {label}"),
                };
                out.note(format!("[{finished}/{total}] {file}{piece}{setup}: {what}"));
            }
            ProgressEvent::SourceExported { files: written, .. } => {
                for file in written {
                    out.note(format!("  wrote {file}"));
                }
            }
            ProgressEvent::SourceFailed {
                source_id, error, ..
            } => {
                let file = files.get(&source_id).map_or("?", String::as_str);
                out.note(format!("{file}: {error}"));
            }
            ProgressEvent::BatchWaiting { pieces, .. } => out.note(format!(
                "{pieces} piece(s) sent to the provider's batch service: waiting for its answer"
            )),
            ProgressEvent::JobFinished { status, .. } => break status,
            _ => {}
        }
    };
    let summary = summary(engine, job.id)?;
    out.say(
        format!(
            "Job {} {}: {} of {} pieces done, {} failed, cost {}",
            short(job.id),
            status_words(summary.status, summary.hold.as_ref()),
            summary.pieces_finished,
            summary.pieces_total,
            summary.pieces_failed,
            usd(summary.cost_usd)
        ),
        json!({ "event": "job_finished", "job": summary }),
    );
    Ok(match status {
        JobStatus::Completed => Code::Done,
        JobStatus::Paused if interrupted => Code::Interrupted,
        JobStatus::Paused | JobStatus::Pending | JobStatus::Running => Code::Paused,
        JobStatus::Interrupted => Code::Error,
        JobStatus::CompletedWithErrors | JobStatus::Cancelled => Code::Unfinished,
    })
}

/// Whether `event` is about job `id`.
fn belongs(event: &ProgressEvent, id: JobId) -> bool {
    match event {
        ProgressEvent::JobStarted { job_id, .. }
        | ProgressEvent::SourcePrepared { job_id, .. }
        | ProgressEvent::PieceUpdated { job_id, .. }
        | ProgressEvent::SourceExported { job_id, .. }
        | ProgressEvent::SourceFailed { job_id, .. }
        | ProgressEvent::CostUpdated { job_id, .. }
        | ProgressEvent::BatchWaiting { job_id, .. }
        | ProgressEvent::JobPausing { job_id }
        | ProgressEvent::JobFinished { job_id, .. }
        | ProgressEvent::ModelLoaded { job_id, .. } => *job_id == id,
        ProgressEvent::StepStarted { .. } | ProgressEvent::RunChanged { .. } => false,
    }
}

/// The models the catalogue offers for new work, the researcher's servers' among them, for one
/// task or all, with the reasoning levels each takes.
pub fn models(shell: &Shell, task: Option<&str>, out: Out) -> Result<Code, CliError> {
    let task: Option<Task> = task.map(crate::choose::task).transpose()?;
    // As Settings says under its list's date: the list kept from the last check is not used.
    if crate::headless::catalog::kept_refused(&shell.data.join("catalog.json")) {
        out.note(
            "The latest model list from Kalamu's repository failed Kalamu's checks, so it is not \
             used: the list bundled with Kalamu is.",
        );
    }
    let catalog = shell.engine.catalog();
    for model in catalog
        .models
        .iter()
        .filter(|m| m.is_offered() && task.is_none_or(|t| m.does(t)))
    {
        let tasks: Vec<&str> = model.tasks.iter().map(|t| t.as_str()).collect();
        // The levels `pipelines new --reasoning` takes, the one a job of the task starts at
        // marked with a star when a task is named.
        let suggested = task.and_then(|t| model.reasoning.as_ref()?.suggested(t));
        let levels = model.reasoning.as_ref().map(|r| {
            r.levels
                .iter()
                .map(|l| {
                    if Some(l.as_str()) == suggested {
                        format!("{l}*")
                    } else {
                        l.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        });
        out.say(
            format!(
                "{:<12} {:<36} {:<46} {}",
                model.provider.as_str(),
                model.id,
                tasks.join(", "),
                levels.map_or_else(String::new, |l| format!("reasoning: {l}"))
            ),
            json!({
                "event": "model",
                "provider": model.provider,
                "id": model.id,
                "name": model.name,
                "tasks": model.tasks,
                "status": model.status,
                "reasoning": model.reasoning.as_ref().map(|r| &r.levels),
                "suggested_reasoning": suggested,
            }),
        );
    }
    Ok(Code::Done)
}
