//! Workflow runs: started on files, followed until nothing more runs on its own, listed, shown,
//! a step that waits approved, resumed, cancelled and deleted, each through the engine as the
//! app's Workflows does it. Each step is a job the engine starts, so consent, a project kept on
//! this computer, the spending ceilings and Ctrl+C's pause hold as for `run`.
//!
//! The command line holds the data folder only while it runs, and a step's job runs only while a
//! `kalamu-cli` follows it: starting a run, approving a step and resuming all follow the run
//! until it finishes or waits for the researcher. A run left by a closed terminal is gone on
//! with by `runs resume`, which does what the app does at launch (the jobs of steps whose input
//! became ready made, [`Engine::resume_runs`]) and then starts the run's unfinished jobs.
//!
//! [`Engine::resume_runs`]: kalamu_engine::Engine::resume_runs

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use clap::{Args, Subcommand};
use kalamu_core::{
    JobId, JobStatus, OutputDestination, PieceStatus, ProgressEvent, ProviderId, RunId, RunStatus,
    StepInput, StepState,
};
use kalamu_engine::{NewJob, RunView, StartRun};
use serde_json::json;
use tokio::sync::broadcast::{Receiver, error::RecvError};

use crate::exit::{CliError, Code};
use crate::jobs::status_words;
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// How often a run followed is looked at, to tell when nothing more runs on its own.
const LOOK: Duration = Duration::from_millis(300);

/// What `runs` takes.
#[derive(Args)]
pub struct RunsArgs {
    #[command(subcommand)]
    action: Option<RunsAction>,
}

#[derive(Subcommand)]
enum RunsAction {
    /// Start a saved workflow on files or folders, and follow it until it finishes or a step
    /// waits for you.
    Start(StartArgs),
    /// Show one run: each step's state and job.
    Show {
        /// The run's id, its first characters as `runs` lists them, or its name.
        #[arg(required_unless_present = "job", conflicts_with = "job")]
        run: Option<String>,
        /// The run a job is a step of, and which step.
        #[arg(long, value_name = "JOB")]
        job: Option<String>,
    },
    /// Let the steps that read a finished step go on: after your review, or with the pieces
    /// that were read when some could not be. Then follow the run.
    Approve {
        /// The run's id, its first characters, or its name.
        run: String,
        /// The step, numbered from 1 as `runs show` numbers them.
        step: u32,
        /// Agree, for this run, to send the files to the providers the later steps name.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// Go on with a run where it stopped: its paused, interrupted or unstarted steps started
    /// again, nothing done sent again. Then follow it.
    Resume {
        /// The run's id, its first characters, or its name.
        run: String,
        /// A new ceiling, in US dollars, for each step's job started again.
        #[arg(long, value_name = "USD")]
        ceiling: Option<f64>,
        /// Agree, for this run, to send the files to the run's providers.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// Stop a run: no further step starts; what was read is kept.
    Cancel {
        /// The run's id, its first characters, or its name.
        run: String,
        /// Cancel without asking.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Forget a run; its jobs and their results stay.
    Delete {
        /// The run's id, its first characters, or its name.
        run: String,
        /// Delete without asking.
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

/// What `runs start` takes.
#[derive(Args)]
pub struct StartArgs {
    /// The saved workflow, by name (any case) or id.
    workflow: String,
    /// The files to read, or folders of them (walked as New job walks a folder dropped on it).
    #[arg(value_name = "FILE", required = true)]
    files: Vec<PathBuf>,
    /// The run's name, which names each step's job; the workflow's by default.
    #[arg(long)]
    name: Option<String>,
    /// Write every step's results into this folder, rather than where each step says.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Agree, for this run, to send the files to the providers the steps name.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
}

/// What `runs start` was asked.
#[derive(Default)]
pub struct StartAsked {
    pub workflow: String,
    pub files: Vec<PathBuf>,
    pub name: Option<String>,
    pub out: Option<PathBuf>,
    pub allow_send: bool,
}

/// `runs` and its subcommands.
pub async fn dispatch(shell: &Shell, asked: RunsArgs, out: Out) -> Result<Code, CliError> {
    match asked.action {
        None => list(shell, out),
        Some(RunsAction::Start(a)) => {
            start(
                shell,
                StartAsked {
                    workflow: a.workflow,
                    files: a.files,
                    name: a.name,
                    out: a.out,
                    allow_send: a.allow_send,
                },
                out,
            )
            .await
        }
        Some(RunsAction::Show { run, job }) => match (run, job) {
            (_, Some(job)) => show_job(shell, &job, out),
            (Some(run), None) => show(shell, &run, out),
            (None, None) => Err(CliError::Usage("name a run, or a job with --job".into())),
        },
        Some(RunsAction::Approve {
            run,
            step,
            allow_send,
        }) => approve(shell, &run, step, allow_send, out).await,
        Some(RunsAction::Resume {
            run,
            ceiling,
            allow_send,
        }) => {
            resume(
                shell,
                &run,
                crate::checked_ceiling(ceiling)?,
                allow_send,
                out,
            )
            .await
        }
        Some(RunsAction::Cancel { run, yes }) => cancel(shell, &run, yes, out),
        Some(RunsAction::Delete { run, yes }) => delete(shell, &run, yes, out),
    }
}

/// A saved workflow started on files as the app's *Run* starts it: the files read as New job
/// reads them, a project kept on this computer refused, then consent asked for every provider
/// its steps send to, the workflow frozen and its first steps started; followed until nothing
/// more runs on its own.
pub async fn start(shell: &Shell, asked: StartAsked, out: Out) -> Result<Code, CliError> {
    let mut workflow = super::find(&super::library(shell)?, &asked.workflow)?;
    if let Some(folder) = &asked.out {
        let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.clone());
        for step in &mut workflow.steps {
            step.pipeline.destination = OutputDestination::Folder(folder.display().to_string());
        }
    }
    // The files are walked for the first step that reads them, as Workflows' *Run* offers
    // the files that step reads.
    let task = workflow
        .steps
        .iter()
        .find(|s| s.input == StepInput::Sources)
        .map(|s| s.pipeline.task)
        .ok_or_else(|| {
            CliError::Usage(format!(
                "no step of “{}” reads the files it is started on",
                workflow.name
            ))
        })?;
    let sources = crate::commands::inspect(&shell.engine, &asked.files, task, out)?;
    let start = StartRun {
        name: asked.name.unwrap_or_default(),
        sources,
        project: None,
        collection: None,
        workflow,
    };
    // A project kept on this computer first: its refusal says more than the consent's.
    shell.engine.check_kept_start(&start)?;
    crate::commands::agree(
        shell,
        NewJob::providers_of(start.workflow.steps.iter().flat_map(|s| &s.pipeline.setups)),
        asked.allow_send,
        out,
    )?;
    // Subscribed before the start, so that no step's event is missed.
    let events = shell.engine.subscribe();
    let run = shell.engine.start_run(start)?;
    out.say(
        format!(
            "Run {} “{}” of “{}”: {} file(s), {} step(s)",
            short(run.id),
            run.name,
            run.workflow_name,
            run.sources.len(),
            run.steps.len()
        ),
        json!({
            "event": "run_started",
            "run": run.id,
            "name": run.name,
            "workflow": run.workflow_id,
            "version": run.version,
            "files": run.sources.len(),
            "steps": run.steps.len(),
        }),
    );
    follow(shell, run.id, events, out).await
}

/// The runs, newest first, each with its state and how many steps are done.
pub fn list(shell: &Shell, out: Out) -> Result<Code, CliError> {
    let mut views = shell.engine.run_views()?;
    views.sort_by_key(|v| std::cmp::Reverse(v.run.created_at));
    if views.is_empty() {
        out.note("No workflow runs: start one with `kalamu-cli runs start`.");
    }
    for view in views {
        let done = view.steps.iter().filter(|s| s.state.is_finished()).count();
        out.say(
            format!(
                "{}  {:<30} {:<14} {}/{} steps  ({} v{})",
                short(view.run.id),
                view.run.name,
                run_words(view.status),
                done,
                view.steps.len(),
                view.run.workflow_name,
                view.run.version
            ),
            json!({
                "event": "run",
                "id": view.run.id,
                "name": view.run.name,
                "workflow": view.run.workflow_id,
                "workflow_name": view.run.workflow_name,
                "version": view.run.version,
                "status": view.status,
                "steps": steps_json(&view),
            }),
        );
    }
    Ok(Code::Done)
}

/// One run: each step's state, its job and what it waits for.
pub fn show(shell: &Shell, asked: &str, out: Out) -> Result<Code, CliError> {
    let id = find_run(shell, asked)?;
    let view = shell.engine.run_view(id)?;
    if out.json {
        out.say("", json!({ "event": "run", "view": view }));
        return Ok(Code::Done);
    }
    for line in describe(&view) {
        out.note(line);
    }
    Ok(Code::Done)
}

/// The run a job is a step of, and which step (the app's job page says it).
pub fn show_job(shell: &Shell, asked: &str, out: Out) -> Result<Code, CliError> {
    let job = crate::jobs::find_job(&shell.engine, asked)?;
    let Some(step) = shell.engine.job_step(job)? else {
        return Err(CliError::NotFound(format!(
            "job {} is not a step of a workflow run",
            short(job)
        )));
    };
    out.say(
        format!(
            "Job {} is step {} of run {} “{}”.",
            short(job),
            step.step + 1,
            short(step.view.run.id),
            step.view.run.name
        ),
        json!({ "event": "job_step", "job": job, "step": step.step + 1, "view": step.view }),
    );
    if !out.json {
        for line in describe(&step.view) {
            out.note(line);
        }
    }
    Ok(Code::Done)
}

/// The researcher's go-ahead for a step that waits (after its review, or despite pieces not
/// read), as the app's *Continue* gives it: refused for a project kept on this computer, then
/// without consent for every provider the steps it may start send to; then the run followed.
pub async fn approve(
    shell: &Shell,
    asked: &str,
    step: u32,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_run(shell, asked)?;
    let view = shell.engine.run_view(id)?;
    if view.run.cancelled {
        return Err(CliError::Usage(format!(
            "run {} was cancelled: no further step starts",
            short(id)
        )));
    }
    let index = step_index(&view, step)?;
    let state = view.steps[index as usize].state;
    if !matches!(state, StepState::Review | StepState::Attention) {
        return Err(CliError::Usage(format!(
            "step {step} does not wait for your go-ahead: it is {}",
            step_words(state)
        )));
    }
    shell.engine.check_kept_run(id)?;
    crate::commands::agree(
        shell,
        shell.engine.run_providers_ahead(id)?,
        allow_send,
        out,
    )?;
    let events = shell.engine.subscribe();
    shell.engine.approve_step(id, index)?;
    out.say(
        format!(
            "Step {step} “{}” approved: the steps that read it go on.",
            view.run.steps[index as usize].name
        ),
        json!({ "event": "step_approved", "run": id, "step": step }),
    );
    follow(shell, id, events, out).await
}

/// A run gone on with where it stopped: the jobs of steps whose input became ready since made,
/// as the app makes them at launch, then every step's job that is paused, interrupted or not
/// started is started again (with a new ceiling when asked), refused as `resume` refuses a job;
/// then the run followed.
pub async fn resume(
    shell: &Shell,
    asked: &str,
    ceiling: Option<f64>,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_run(shell, asked)?;
    if shell.engine.run_view(id)?.run.cancelled {
        return Err(CliError::Usage(format!(
            "run {} was cancelled: start the workflow again with `kalamu-cli runs start`",
            short(id)
        )));
    }
    shell.engine.resume_runs()?;
    let view = shell.engine.run_view(id)?;
    let to_start: Vec<JobId> = view
        .steps
        .iter()
        .filter_map(|s| s.job.as_ref())
        .filter(|j| {
            matches!(
                j.status,
                JobStatus::Pending | JobStatus::Paused | JobStatus::Interrupted
            ) && !shell.engine.is_running(j.id)
        })
        .map(|j| j.id)
        .collect();
    if to_start.is_empty() {
        out.note(format!("Run {} has no step to start again.", short(id)));
        return Ok(ended(&view, false, out));
    }
    shell.engine.check_kept_run(id)?;
    let mut providers: Vec<ProviderId> = shell.engine.run_providers_ahead(id)?;
    for job in &to_start {
        shell.engine.check_kept_job(*job)?;
        providers.extend(shell.engine.providers_ahead(*job)?);
    }
    crate::commands::agree(shell, providers, allow_send, out)?;
    if ceiling.is_some() {
        for job in &to_start {
            shell.engine.set_job_ceiling(*job, ceiling)?;
        }
    }
    let events = shell.engine.subscribe();
    for job in &to_start {
        shell.engine.start(*job)?;
    }
    out.say(
        format!(
            "Run {} “{}”: {} step(s) started again",
            short(id),
            view.run.name,
            to_start.len()
        ),
        json!({ "event": "run_resumed", "run": id, "jobs": to_start }),
    );
    follow(shell, id, events, out).await
}

/// A run stopped as the app's *Cancel* stops it: no further step starts, what was read is kept.
pub fn cancel(shell: &Shell, asked: &str, yes: bool, out: Out) -> Result<Code, CliError> {
    let id = find_run(shell, asked)?;
    let view = shell.engine.run_view(id)?;
    if view.run.cancelled {
        return Err(CliError::Usage(format!(
            "run {} is already cancelled",
            short(id)
        )));
    }
    let question = format!(
        "Cancel the run “{}”? No further step starts; what was read is kept. [y/N] ",
        view.run.name
    );
    if !yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing cancelled: run again with --yes to cancel without being asked".into(),
        ));
    }
    shell.engine.cancel_run(id)?;
    out.say(
        format!("Run {} “{}” cancelled.", short(id), view.run.name),
        json!({ "event": "run_cancelled", "run": id }),
    );
    Ok(Code::Done)
}

/// A run forgotten as the app's *Delete* forgets it; its jobs and their results stay.
pub fn delete(shell: &Shell, asked: &str, yes: bool, out: Out) -> Result<Code, CliError> {
    let id = find_run(shell, asked)?;
    let view = shell.engine.run_view(id)?;
    let question = format!(
        "Delete the run “{}”? Its jobs and their results stay. [y/N] ",
        view.run.name
    );
    if !yes && !crate::commands::confirmed(out, &question) {
        return Err(CliError::Usage(
            "nothing deleted: run again with --yes to delete without being asked".into(),
        ));
    }
    shell.engine.delete_run(id)?;
    out.say(
        format!("Run {} “{}” deleted.", short(id), view.run.name),
        json!({ "event": "run_deleted", "run": id }),
    );
    Ok(Code::Done)
}

/// The run whose id starts with `asked`, or named `asked` (any case); refused when none or
/// several are.
pub fn find_run(shell: &Shell, asked: &str) -> Result<RunId, CliError> {
    let wanted = asked.trim().to_lowercase();
    if wanted.is_empty() {
        return Err(CliError::Usage(
            "name a run: `kalamu-cli runs` lists them".into(),
        ));
    }
    let views = shell.engine.run_views()?;
    let mut found: Vec<RunId> = views
        .iter()
        .filter(|v| v.run.id.to_string().starts_with(&wanted))
        .map(|v| v.run.id)
        .collect();
    if found.is_empty() {
        found = views
            .iter()
            .filter(|v| v.run.name.to_lowercase() == wanted)
            .map(|v| v.run.id)
            .collect();
    }
    match found.as_slice() {
        [id] => Ok(*id),
        [] => Err(CliError::NotFound(format!(
            "no run “{asked}”: `kalamu-cli runs` lists them"
        ))),
        _ => Err(CliError::Usage(format!(
            "several runs answer to “{asked}”: give more of the id"
        ))),
    }
}

/// The engine's index of step `step`, numbered from 1.
fn step_index(view: &RunView, step: u32) -> Result<u32, CliError> {
    if step == 0 || step as usize > view.steps.len() {
        return Err(CliError::Usage(format!(
            "run {} has steps 1 to {}",
            short(view.run.id),
            view.steps.len()
        )));
    }
    Ok(step - 1)
}

/// Writes a run's progress until nothing more runs on its own: every step finished, a step
/// waiting for the researcher (a review, pieces not read, a job paused at its ceiling or by
/// Ctrl+C), or the run stopped. Each step's job is started by the engine as the step before it
/// ends, so the program stays while they run. Ctrl+C pauses the run's running jobs, as it pauses
/// a job `run` follows (Ctrl+C again stops them at once).
async fn follow(
    shell: &Shell,
    id: RunId,
    mut events: Receiver<ProgressEvent>,
    out: Out,
) -> Result<Code, CliError> {
    let engine = &shell.engine;
    // The run's jobs, by id: which step each is, and its files' names.
    let mut jobs: HashMap<JobId, (u32, HashMap<kalamu_core::SourceId, String>)> = HashMap::new();
    let know = |job: JobId, step: u32, jobs: &mut HashMap<_, _>| {
        let files = engine
            .job(job)
            .map(|j| {
                j.sources
                    .iter()
                    .map(|s| (s.id, s.file_name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        jobs.insert(job, (step, files));
    };
    let view = engine.run_view(id)?;
    for (i, step) in view.steps.iter().enumerate() {
        if let Some(job) = &step.job {
            know(job.id, i as u32, &mut jobs);
        }
    }
    let names: Vec<String> = view.run.steps.iter().map(|s| s.name.clone()).collect();
    let name = |step: u32| names.get(step as usize).map_or("?", String::as_str);
    let mut look = tokio::time::interval(LOOK);
    let mut interrupted = false;
    // The run as last seen with nothing running, to tell a settled run from a step between
    // its input finishing and its job starting: twice the same, nothing heard between.
    let mut seen: Option<RunStatus> = None;
    let view = loop {
        tokio::select! {
            event = events.recv() => {
                let event = match event {
                    Ok(event) => event,
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break engine.run_view(id)?,
                };
                match &event {
                    ProgressEvent::StepStarted { run_id, step, job_id } if *run_id == id => {
                        seen = None;
                        know(*job_id, *step, &mut jobs);
                        out.say(
                            format!(
                                "Step {} “{}” started: job {}",
                                step + 1,
                                name(*step),
                                short(job_id)
                            ),
                            json!({
                                "event": "step_started",
                                "run": id,
                                "step": step + 1,
                                "job": job_id,
                            }),
                        );
                    }
                    ProgressEvent::RunChanged { run_id } if *run_id == id => seen = None,
                    _ => {
                        let Some(job) = job_of(&event) else { continue };
                        let Some((step, files)) = jobs.get(&job) else { continue };
                        seen = None;
                        said(&event, *step, name(*step), files, id, out);
                    }
                }
            }
            _ = look.tick() => {
                let view = engine.run_view(id)?;
                let running = view
                    .steps
                    .iter()
                    .filter_map(|s| s.job.as_ref())
                    .any(|j| engine.is_running(j.id));
                if view.status == RunStatus::Running || running {
                    seen = None;
                } else if seen == Some(view.status) {
                    break view;
                } else {
                    seen = Some(view.status);
                }
            }
            _ = tokio::signal::ctrl_c() => {
                out.note(if interrupted {
                    "Stopping now: a piece cut short is done again on resume…"
                } else {
                    "Pausing the run: the pieces in progress finish first, and are kept. \
                     Ctrl+C again stops now…"
                });
                interrupted = true;
                for job in jobs.keys() {
                    if engine.is_running(*job) {
                        engine.pause(*job);
                    }
                }
            }
        }
    };
    Ok(ended(&view, interrupted, out))
}

/// The job an event is about, if any.
fn job_of(event: &ProgressEvent) -> Option<JobId> {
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
        | ProgressEvent::ModelLoaded { job_id, .. } => Some(*job_id),
        ProgressEvent::StepStarted { .. } | ProgressEvent::RunChanged { .. } => None,
    }
}

/// One event of a step's job: a JSON line with `--json`, a few words for a person when a piece
/// ends, a file is written or the job ends.
fn said(
    event: &ProgressEvent,
    step: u32,
    name: &str,
    files: &HashMap<kalamu_core::SourceId, String>,
    run: RunId,
    out: Out,
) {
    if out.json {
        out.say(
            "",
            json!({ "event": "progress", "run": run, "step": step + 1, "progress": event }),
        );
        return;
    }
    let file = |id: &kalamu_core::SourceId| files.get(id).map_or("?", String::as_str);
    match event {
        ProgressEvent::PieceUpdated {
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
            out.note(format!(
                "[step {}] {}{piece}: {what}",
                step + 1,
                file(source_id)
            ));
        }
        ProgressEvent::SourceExported { files: written, .. } => {
            for f in written {
                out.note(format!("  wrote {f}"));
            }
        }
        ProgressEvent::SourceFailed {
            source_id, error, ..
        } => out.note(format!("[step {}] {}: {error}", step + 1, file(source_id))),
        ProgressEvent::BatchWaiting { pieces, .. } => out.note(format!(
            "[step {}] {pieces} piece(s) sent to the provider's batch service: waiting for its \
             answer",
            step + 1
        )),
        ProgressEvent::JobFinished { status, .. } => out.note(format!(
            "Step {} “{name}” ended: {}",
            step + 1,
            status_words(*status, None)
        )),
        _ => {}
    }
}

/// The run as it ended: each step's state, what the researcher can do next, and the exit code
/// a script reads: done, waiting for a review (9), unfinished (6), paused (7), or stopped with
/// Ctrl+C (130).
fn ended(view: &RunView, interrupted: bool, out: Out) -> Code {
    let states: Vec<StepState> = view.steps.iter().map(|s| s.state).collect();
    let has = |state: StepState| states.contains(&state);
    let code = match view.status {
        _ if interrupted && has(StepState::Paused) => Code::Interrupted,
        RunStatus::NeedsYou if has(StepState::Paused) => Code::Paused,
        RunStatus::NeedsYou if has(StepState::Attention) => Code::Unfinished,
        RunStatus::NeedsYou => Code::Waiting,
        RunStatus::Finished if has(StepState::DoneWithErrors) => Code::Unfinished,
        RunStatus::Finished => Code::Done,
        RunStatus::Stopped => Code::Unfinished,
        RunStatus::Running => Code::Paused,
    };
    let cost: f64 = view
        .steps
        .iter()
        .filter_map(|s| s.job.as_ref()?.cost_usd)
        .sum();
    if !out.json {
        for line in describe(view).into_iter().skip(1) {
            out.note(line);
        }
        for (i, step) in view.steps.iter().enumerate() {
            let n = i + 1;
            let run = short(view.run.id);
            let hint = match step.state {
                StepState::Review => format!(
                    "Step {n} waits for your review: check its results in Kalamu (or with \
                     `kalamu-cli text`), then `kalamu-cli runs approve {run} {n}`."
                ),
                StepState::Attention => format!(
                    "Step {n} has pieces that could not be read: `kalamu-cli retry {}` reads \
                     them again, or `kalamu-cli runs approve {run} {n}` goes on with what was \
                     read.",
                    step.job.as_ref().map(|j| short(j.id)).unwrap_or_default()
                ),
                StepState::Paused => {
                    format!("Step {n} is paused: `kalamu-cli runs resume {run}` goes on.")
                }
                _ => continue,
            };
            out.note(hint);
        }
    }
    out.say(
        format!(
            "Run {} “{}” {}: cost {}",
            short(view.run.id),
            view.run.name,
            run_words(view.status),
            usd(Some(cost))
        ),
        json!({
            "event": "run_ended",
            "run": view.run.id,
            "name": view.run.name,
            "status": view.status,
            "cost_usd": cost,
            "steps": steps_json(view),
        }),
    );
    code
}

/// Each step's number, name, state and job, for a JSON line.
fn steps_json(view: &RunView) -> Vec<serde_json::Value> {
    view.steps
        .iter()
        .zip(&view.run.steps)
        .enumerate()
        .map(|(i, (s, step))| {
            json!({
                "step": i + 1,
                "name": step.name,
                "state": s.state,
                "needs_you": s.needs_you,
                "job": s.job.as_ref().map(|j| j.id),
                "error": step.progress.error,
            })
        })
        .collect()
}

/// A run in lines: its name and workflow, then each step's state and job.
fn describe(view: &RunView) -> Vec<String> {
    let mut lines = vec![format!(
        "Run {} “{}” of “{}” v{}: {}",
        short(view.run.id),
        view.run.name,
        view.run.workflow_name,
        view.run.version,
        run_words(view.status)
    )];
    let mut seen: HashSet<JobId> = HashSet::new();
    for (i, (s, step)) in view.steps.iter().zip(&view.run.steps).enumerate() {
        let job = match &s.job {
            Some(j) if seen.insert(j.id) => format!(
                ", job {} ({} of {} pieces, {})",
                short(j.id),
                j.pieces_finished,
                j.pieces_total,
                usd(j.cost_usd)
            ),
            _ => String::new(),
        };
        let error = step
            .progress
            .error
            .as_deref()
            .map_or_else(String::new, |e| format!(" ({e})"));
        lines.push(format!(
            "  {}. {}: {}{error}{job}",
            i + 1,
            step.name,
            step_words(s.state)
        ));
    }
    lines
}

fn run_words(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Running => "running",
        RunStatus::NeedsYou => "waits for you",
        RunStatus::Finished => "finished",
        RunStatus::Stopped => "stopped",
    }
}

fn step_words(state: StepState) -> &'static str {
    match state {
        StepState::Waiting => "waiting for the step it reads",
        StepState::Running => "running",
        StepState::Paused => "paused",
        StepState::Review => "finished, waiting for your review",
        StepState::Attention => "finished with pieces not read",
        StepState::Done => "done",
        StepState::DoneWithErrors => "done, some pieces not read",
        StepState::Cancelled => "cancelled",
        StepState::Blocked => "cannot start: the step it reads was cancelled or deleted",
        StepState::Failed => "could not start",
    }
}
