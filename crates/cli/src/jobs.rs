//! The jobs already made: listed, looked at, paused, cancelled, renamed, deleted, their text
//! read and their results exported again, each through the engine alone.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::{
    Job, JobHold, JobId, JobStatus, JobSummary, ResultWarning, Setup, SourceFile, Task,
};
use kalamu_engine::{Engine, Unplaced};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::pipelines::format_words;
use crate::shell::Shell;

/// The jobs, newest first, as the app's list shows them.
pub fn jobs(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let jobs = shell.engine.jobs()?;
    if jobs.is_empty() {
        out.note("No jobs yet.");
    }
    for job in jobs {
        out.say(
            format!(
                "{}  {:<22}  {:>5}/{:<5}  {:>9}  {}",
                short(job.id),
                status_words(job.status, job.hold.as_ref()),
                job.pieces_finished,
                job.pieces_total,
                usd(job.cost_usd),
                job.name
            ),
            json!({ "event": "job", "job": job }),
        );
    }
    Ok(Code::Done)
}

/// One job: where it stands, what it read with, what it cost.
pub fn status(shell: &Shell, job: &str, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let summary = summary(&shell.engine, id)?;
    let job = shell.engine.job(id)?;
    let ceiling = shell.engine.job_ceiling(id)?;
    let warnings = shell.engine.job_warnings(id)?;
    let unplaced = shell.engine.unplaced(&job);
    let files: HashMap<_, _> = job
        .sources
        .iter()
        .map(|s| (s.id, s.file_name.as_str()))
        .collect();
    let labels: HashMap<_, _> = job
        .setups
        .iter()
        .map(|s| (s.id, s.label.as_str()))
        .collect();
    if out.json {
        let mut payload = json!({
            "event": "job",
            "job": summary,
            "setups": job.setups.iter().map(|s| json!({
                "label": s.label, "provider": s.provider, "model": s.model,
            })).collect::<Vec<_>>(),
            "files": job.sources.iter().map(|s| &s.file_name).collect::<Vec<_>>()
        });
        if !warnings.is_empty()
            && let Some(obj) = payload.as_object_mut()
        {
            obj.insert(
                "warnings".into(),
                json!(
                    warnings
                        .iter()
                        .map(|w| json!({
                            "file": files.get(&w.source_id).copied().unwrap_or("?"),
                            "piece": w.piece.label(),
                            "setup": labels.get(&w.setup_id).copied().unwrap_or("?"),
                            "warning": w.warning,
                            "message": warning_words(w.warning),
                        }))
                        .collect::<Vec<_>>()
                ),
            );
        }
        if let Some(left) = &unplaced {
            payload["not_written"] = unplaced_json(&job, left);
        }
        out.say("", payload);
        return Ok(Code::Done);
    }
    out.note(format!("Job {} “{}”", job.id, job.name));
    out.note(format!("  task      {}", job.task.as_str()));
    out.note(format!(
        "  status    {}",
        status_words(summary.status, summary.hold.as_ref())
    ));
    out.note(format!(
        "  pieces    {} of {} done, {} failed",
        summary.pieces_finished, summary.pieces_total, summary.pieces_failed
    ));
    out.note(format!(
        "  cost      {} (ceiling {})",
        usd(summary.cost_usd),
        usd(ceiling)
    ));
    for setup in &job.setups {
        out.note(format!(
            "  model     {} ({}, {})",
            setup.label,
            setup.provider.as_str(),
            setup.model
        ));
    }
    for source in &job.sources {
        out.note(format!("  file      {}", source.file_name));
    }
    for w in &warnings {
        out.note(format!(
            "  warning   {}",
            format_warning(w, &files, &labels, job.setups.len() > 1)
        ));
    }
    if let Some(left) = &unplaced {
        out.note(format!("  warning   {}", unplaced_words(&job, left)));
    }
    Ok(Code::Done)
}

/// Quality warnings carried by a finished job's pieces (#466), printed once the run ends.
pub(crate) fn print_warnings(engine: &Engine, job: &Job, out: Out) -> Result<(), CliError> {
    let warnings = engine.job_warnings(job.id)?;
    if warnings.is_empty() {
        return Ok(());
    }
    let files: HashMap<_, _> = job
        .sources
        .iter()
        .map(|s| (s.id, s.file_name.as_str()))
        .collect();
    let labels: HashMap<_, _> = job
        .setups
        .iter()
        .map(|s| (s.id, s.label.as_str()))
        .collect();
    let multi = job.setups.len() > 1;
    for w in &warnings {
        let line = format_warning(w, &files, &labels, multi);
        out.say(
            format!("Warning: {line}"),
            json!({
                "event": "warning",
                "file": files.get(&w.source_id).copied().unwrap_or("?"),
                "piece": w.piece.label(),
                "setup": labels.get(&w.setup_id).copied().unwrap_or("?"),
                "warning": w.warning,
                "message": warning_words(w.warning),
            }),
        );
    }
    Ok(())
}

/// Says which of the formats asked for a job does not write, for some of its set-ups or files or
/// for any, as they do not report where their text sits on the page.
pub(crate) fn say_unplaced(job: &Job, left: &Unplaced, out: Out) {
    let mut event = unplaced_json(job, left);
    event["event"] = json!("not_written");
    out.say(unplaced_words(job, left), event);
}

/// Who a job's formats are not written for: the labels of its set-ups, the names of its files.
fn unplaced_names<'a>(job: &'a Job, left: &Unplaced) -> (Vec<&'a str>, Vec<&'a str>) {
    let setups = job.setups.iter().filter(|s| left.setups.contains(&s.id));
    let files = job.sources.iter().filter(|s| left.files.contains(&s.id));
    (
        setups.map(|s| s.label.as_str()).collect(),
        files.map(|s| s.file_name.as_str()).collect(),
    )
}

pub(crate) fn unplaced_json(job: &Job, left: &Unplaced) -> serde_json::Value {
    let (setups, files) = unplaced_names(job, left);
    json!({ "formats": left.formats, "setups": setups, "files": files })
}

pub(crate) fn unplaced_words(job: &Job, left: &Unplaced) -> String {
    let (setups, files) = unplaced_names(job, left);
    let formats = format_words(&left.formats);
    match (setups.as_slice(), files.as_slice()) {
        ([], []) => format!("No {formats}: this job's text comes without its place on the page"),
        ([], [file]) => {
            format!("No {formats} for {file}: its text came without its place on the page")
        }
        ([], files) => format!(
            "No {formats} for {}: their text came without its place on the page",
            files.join(", ")
        ),
        ([setup], _) => format!(
            "No {formats} from {setup}: this model does not report where its text sits on the page"
        ),
        (setups, _) => format!(
            "No {formats} from {}: these models do not report where their text sits on the page",
            setups.join(", ")
        ),
    }
}

fn format_warning(
    w: &kalamu_engine::PieceWarning,
    files: &HashMap<kalamu_core::SourceId, &str>,
    labels: &HashMap<kalamu_core::SetupId, &str>,
    multi_setup: bool,
) -> String {
    let file = files.get(&w.source_id).copied().unwrap_or("?");
    let piece = match w.piece.label() {
        label if label.is_empty() => String::new(),
        label => format!(" {label}"),
    };
    let setup = if multi_setup {
        format!(" ({})", labels.get(&w.setup_id).copied().unwrap_or("?"))
    } else {
        String::new()
    };
    format!("{file}{piece}{setup}: {}", warning_words(w.warning))
}

/// Plain English for a stored [`ResultWarning`] (#466).
pub(crate) fn warning_words(warning: ResultWarning) -> &'static str {
    match warning {
        ResultWarning::NoSpeakers => {
            "speakers were requested, but the model returned no speaker labels"
        }
        ResultWarning::EmptyTranscript => "the model returned no text for this piece",
        ResultWarning::BadTimestamps => "some timestamps fall outside the piece or jump backwards",
    }
}

/// Where `export` writes, and whether over files of the same names already there.
pub struct ExportTo {
    pub folder: PathBuf,
    pub replace: bool,
}

/// A finished job's results written again in one format, into a folder, from what is stored: the
/// researcher's corrections applied, nothing sent. The engine names and writes the files, as
/// the app's own writes do ([`Engine::export_to`]); `source`, one of the job's files by name or
/// id, writes that one alone. Files already there under those names are replaced only when
/// asked, as the app asks first.
pub fn export(
    shell: &Shell,
    job: &str,
    format: &str,
    to: &ExportTo,
    source: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let format = crate::choose::format(format)?;
    let exporter = kalamu_export::exporter(format)
        .ok_or_else(|| CliError::NotFound(format!("no exporter for {format:?}")))?;
    let job = shell.engine.job(id)?;
    if !exporter.supports(job.task) {
        return Err(CliError::Usage(format!(
            "a {} job has no {} files",
            job.task.as_str(),
            format.extension()
        )));
    }
    let only = source.map(|s| find_source(&job, s)).transpose()?;
    // Absolute, as `run --out` makes it, so that a file is never written over its source.
    let folder = crate::kept_path(&to.folder)?;
    let exported = shell.engine.export_to(
        id,
        format,
        Path::new(&folder),
        only.map(|s| s.id),
        to.replace,
    )?;
    if !exported.there.is_empty() {
        return Err(CliError::Usage(format!(
            "already in {folder}: {}. Add --replace to replace them, or choose another folder \
             with --to",
            some_names(&exported.there)
        )));
    }
    for path in &exported.files {
        out.say(
            format!("wrote {}", path.display()),
            json!({ "event": "written", "file": path }),
        );
    }
    // Said beside the files written for the others; with none at all, the error below says why.
    if let Some(left) = &exported.unplaced
        && !exported.files.is_empty()
    {
        say_unplaced(&job, left, out);
    }
    if !exported.problems.is_empty() {
        return Err(CliError::Other(exported.problems.join("; ")));
    }
    if exported.files.is_empty() {
        let state = summary(&shell.engine, id)?;
        if matches!(
            state.status,
            JobStatus::Completed | JobStatus::CompletedWithErrors
        ) && state.pieces_finished > 0
        {
            return Err(CliError::Usage(format!(
                "this job has no {} files (its model or sources do not produce them)",
                format.extension()
            )));
        }
        out.note("Nothing to write: the job has no results yet.");
    }
    Ok(Code::Done)
}

/// The names of a few of `files`, and how many more there are.
fn some_names(files: &[PathBuf]) -> String {
    const NAMED: usize = 5;
    let names: Vec<_> = files
        .iter()
        .take(NAMED)
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy())
        .collect();
    let more = files.len().saturating_sub(NAMED);
    let rest = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    format!("{}{rest}", names.join(", "))
}

/// What `text` takes.
#[derive(clap::Args)]
pub struct TextArgs {
    /// The job, by its id or its first characters as `jobs` lists them.
    pub job: String,
    /// Only this file of the job, by its name as `status` lists it.
    #[arg(long, value_name = "FILE")]
    pub source: Option<String>,
    /// The set-up of a comparison, by label or id, as `status` lists it.
    #[arg(long, value_name = "SETUP")]
    pub setup: Option<String>,
    /// The text of the file itself, as Kalamu read it (a text, Markdown, CSV or Word file),
    /// rather than the result.
    #[arg(long)]
    pub original: bool,
}

/// What `delete` takes.
#[derive(clap::Args)]
pub struct DeleteArgs {
    /// The jobs, each by its id or its first characters as `jobs` lists them.
    #[arg(required = true, value_name = "JOB")]
    pub jobs: Vec<String>,
    /// Do not ask for confirmation first.
    #[arg(long, short = 'y')]
    pub yes: bool,
}

/// A job's name changed, as the app's job page renames it: only its label, the files it wrote
/// keep theirs.
pub fn rename(shell: &Shell, job: &str, name: &str, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(CliError::Usage("a job's name cannot be blank".into()));
    }
    shell.engine.rename_job(id, name)?;
    out.say(
        format!("Job {} renamed “{name}”", short(id)),
        json!({ "event": "renamed", "job": id, "name": name }),
    );
    Ok(Code::Done)
}

/// A running job paused as the app's *Pause* pauses it ([`Engine::pause`]): asked again while
/// its pages in progress finish, it stops them at once. Not waited for, as the button is not.
pub fn pause(shell: &Shell, job: &str, out: Out) -> Result<Code, CliError> {
    let id = running(shell, job)?;
    shell.engine.pause(id);
    out.say(
        format!(
            "Pausing job {}: the pages in progress finish first, and are kept. Asked again, \
             `pause` stops them at once.",
            short(id)
        ),
        json!({ "event": "job_pausing", "job": id }),
    );
    Ok(Code::Done)
}

/// A running job cancelled as the app's *Cancel* cancels it ([`Engine::cancel`]): what was read
/// is kept, and `resume` goes on with the rest.
pub fn cancel(shell: &Shell, job: &str, out: Out) -> Result<Code, CliError> {
    let id = running(shell, job)?;
    shell.engine.cancel(id);
    out.say(
        format!(
            "Cancelling job {}: the pages already sent finish first, and are paid for.",
            short(id)
        ),
        json!({ "event": "job_cancelling", "job": id }),
    );
    Ok(Code::Done)
}

/// The job named, refused unless it runs now. Only the open app's can: `kalamu-cli` runs its
/// own no longer than it follows them, holding the data folder.
fn running(shell: &Shell, job: &str) -> Result<JobId, CliError> {
    let id = find_job(&shell.engine, job)?;
    if shell.engine.is_running(id) {
        return Ok(id);
    }
    let found = summary(&shell.engine, id)?;
    Err(CliError::Usage(format!(
        "job {} does not run now: it is {}",
        short(id),
        status_words(found.status, found.hold.as_ref())
    )))
}

/// Jobs deleted as the app's Jobs page deletes them, all or none: their batches still waiting
/// at a provider stopped there first ([`Engine::delete_jobs_and_batches`]), and their text taken
/// out of the search's index. What they wrote is left on the disk. Asked first at a terminal;
/// refused without `--yes` elsewhere.
pub async fn delete(shell: &Shell, asked: DeleteArgs, out: Out) -> Result<Code, CliError> {
    let mut ids: Vec<JobId> = Vec::new();
    for job in &asked.jobs {
        let id = find_job(&shell.engine, job)?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let names: Vec<String> = ids
        .iter()
        .map(|id| Ok(format!("“{}”", summary(&shell.engine, *id)?.name)))
        .collect::<Result<_, CliError>>()?;
    let question = format!(
        "Delete {}? Their results leave Kalamu; the files they wrote stay. [y/N] ",
        names.join(", ")
    );
    if !asked.yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing deleted: run again with --yes to delete without being asked".into(),
        ));
    }
    shell.engine.delete_jobs_and_batches(&ids).await?;
    match crate::projects::open_search(shell) {
        Ok(search) => kalamu_shell::search::forget(&search, &ids),
        Err(e) => tracing::warn!(error = %e, "passages not removed from the search index"),
    }
    for id in &ids {
        out.say(
            format!("Job {} deleted", short(id)),
            json!({ "event": "deleted", "job": id }),
        );
    }
    Ok(Code::Done)
}

/// A job's text on the standard output, as the review's *Copy text* copies it: what the `.txt`
/// export writes, the researcher's corrections and speakers' names applied
/// ([`Engine::plain_text`]); or, `original`, a text file's own text as Kalamu read it. Several
/// files are each headed by their name, as `head` heads them.
pub fn text(shell: &Shell, asked: TextArgs, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    let sources: Vec<&SourceFile> = match asked.source.as_deref() {
        Some(s) => vec![find_source(&job, s)?],
        None => job.sources.iter().collect(),
    };
    let setup = if asked.original {
        None
    } else {
        Some(find_setup(&job, asked.setup.as_deref())?)
    };
    // A quick decision has no text: its answers, file by file, as `run` said them when it ended.
    if job.task == Task::QuickDecision
        && let Some(setup) = setup
    {
        let only = asked.source.as_ref().and(sources.first().map(|s| s.id));
        let named = asked.setup.as_ref().map(|_| setup.id);
        for (human, machine) in crate::commands::decision_lines_of(shell, id, only, named)? {
            out.say(human, machine);
        }
        return Ok(Code::Done);
    }
    let headed = sources.len() > 1;
    for (n, source) in sources.iter().enumerate() {
        let text = match setup {
            None => shell
                .engine
                .source_text(id, source.id)
                .map_err(|e| match e {
                    kalamu_engine::EngineError::Media(_) => CliError::Usage(format!(
                        "{} is not a text file Kalamu reads (a text, Markdown, CSV or Word \
                         file): it has no text of its own",
                        source.file_name
                    )),
                    e => e.into(),
                })?,
            Some(setup) => shell.engine.plain_text(id, setup.id, source.id, None)?,
        };
        if headed {
            out.note(format!(
                "{}==> {} <==",
                if n > 0 { "\n" } else { "" },
                source.file_name
            ));
        }
        out.say(
            &text,
            json!({
                "event": "text",
                "job": id,
                "file": source.file_name,
                "source": source.id,
                "setup": setup.map(|s| &s.label),
                "original": asked.original,
                "text": text,
            }),
        );
    }
    Ok(Code::Done)
}

/// One of a job's files: by its name (any case), as `status` lists it, or the start of its
/// source id; refused when none or several answer.
pub fn find_source<'a>(job: &'a Job, asked: &str) -> Result<&'a SourceFile, CliError> {
    let wanted = asked.trim().to_lowercase();
    let by_name: Vec<&SourceFile> = job
        .sources
        .iter()
        .filter(|s| s.file_name.to_lowercase() == wanted)
        .collect();
    let found = if by_name.is_empty() && !wanted.is_empty() {
        job.sources
            .iter()
            .filter(|s| s.id.to_string().starts_with(&wanted))
            .collect()
    } else {
        by_name
    };
    match found.as_slice() {
        [source] => Ok(source),
        [] => Err(CliError::NotFound(format!(
            "job {} has no file “{asked}”: `kalamu-cli status {}` lists them",
            short(job.id),
            short(job.id)
        ))),
        _ => Err(CliError::Usage(format!(
            "several files of job {} answer to “{asked}”: give its source id",
            short(job.id)
        ))),
    }
}

/// The set-up named `asked` by its label (any case) or the start of its id; the job's only one
/// when none is named. A comparison's set-up must be named.
pub fn find_setup<'a>(job: &'a Job, asked: Option<&str>) -> Result<&'a Setup, CliError> {
    let labels = || {
        job.setups
            .iter()
            .map(|s| format!("“{}”", s.label))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let Some(asked) = asked else {
        return match job.setups.as_slice() {
            [setup] => Ok(setup),
            _ => Err(CliError::Usage(format!(
                "job {} compares several set-ups: name one with --setup ({})",
                short(job.id),
                labels()
            ))),
        };
    };
    let wanted = asked.trim().to_lowercase();
    job.setups
        .iter()
        .find(|s| s.label.to_lowercase() == wanted)
        .or_else(|| {
            let started: Vec<&Setup> = job
                .setups
                .iter()
                .filter(|s| !wanted.is_empty() && s.id.to_string().starts_with(&wanted))
                .collect();
            match started.as_slice() {
                [setup] => Some(*setup),
                _ => None,
            }
        })
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "job {} has no set-up “{asked}”: {}",
                short(job.id),
                labels()
            ))
        })
}

/// The job whose id starts with `asked` (as `jobs` shows it, or whole); refused when none or
/// several do.
pub fn find_job(engine: &Arc<Engine>, asked: &str) -> Result<JobId, CliError> {
    let asked = asked.trim().to_lowercase();
    if asked.is_empty() {
        return Err(CliError::Usage(
            "name a job: `kalamu-cli jobs` lists them".into(),
        ));
    }
    let found: Vec<JobId> = engine
        .jobs()?
        .into_iter()
        .map(|j| j.id)
        .filter(|id| id.to_string().starts_with(&asked))
        .collect();
    match found.as_slice() {
        [id] => Ok(*id),
        [] => Err(CliError::NotFound(format!(
            "no job “{asked}”: `kalamu-cli jobs` lists them"
        ))),
        _ => Err(CliError::Usage(format!(
            "several jobs start with “{asked}”: give more of the id"
        ))),
    }
}

/// The job as the list shows it, with Kalamu's reason when it paused the job itself.
pub(crate) fn summary(engine: &Engine, id: JobId) -> Result<JobSummary, CliError> {
    engine
        .jobs()?
        .into_iter()
        .find(|j| j.id == id)
        .ok_or_else(|| CliError::NotFound(format!("no job {id}")))
}

/// A job's state in a few words, with why Kalamu paused it.
pub(crate) fn status_words(status: JobStatus, hold: Option<&JobHold>) -> String {
    let why = match hold {
        Some(JobHold::Ceiling { limit_usd, .. }) => {
            format!(" (its ceiling of ${limit_usd:.2} reached)")
        }
        Some(JobHold::PastEstimate { estimate_usd, .. }) => {
            format!(" (past its estimate of ${estimate_usd:.2})")
        }
        Some(JobHold::Month {
            limit_usd,
            batches_usd,
            ..
        }) => {
            let with = batches_usd.map_or("", |_| " with the batches of other jobs still out");
            format!(" (the month's ceiling of ${limit_usd:.2} reached{with})")
        }
        Some(JobHold::Unreachable { provider }) => {
            format!(" ({} cannot be reached)", provider.as_str())
        }
        Some(JobHold::DiskFull { .. }) => " (the disk is full)".into(),
        Some(JobHold::NotDownloaded { model, .. }) => format!(" ({model} not downloaded)"),
        Some(JobHold::NoConsent { provider }) => {
            format!(" ({} needs consent)", provider.as_str())
        }
        None => String::new(),
    };
    let words = match status {
        JobStatus::Pending => "not started",
        JobStatus::Running => "running",
        JobStatus::Paused => "paused",
        JobStatus::Interrupted => "interrupted",
        JobStatus::Completed => "completed",
        JobStatus::CompletedWithErrors => "completed with errors",
        JobStatus::Cancelled => "cancelled",
    };
    format!("{words}{why}")
}
