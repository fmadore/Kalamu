//! Workflow runs: started on files or a project's documents, followed until nothing more runs
//! on its own, listed, shown, a step that waits approved, resumed, cancelled and deleted, each
//! through the engine as the app's Workflows does it. Each step is a job the engine starts, so
//! consent, a project kept on this computer, the spending ceilings and Ctrl+C's pause hold as
//! for `run`.
//!
//! The command line holds the data folder only while it runs, and a step's job runs only while a
//! `kalamu-cli` follows it: starting a run, approving a step and resuming all follow the run
//! until it finishes or waits for the researcher. A run left by a closed terminal is gone on
//! with by `runs resume`, which does what the app does at launch (the jobs of steps whose input
//! became ready made, [`Engine::resume_run`]) and then starts the run's unfinished jobs.
//!
//! [`Engine::resume_run`]: kalamu_engine::Engine::resume_run

use clap::{Args, Subcommand};
use kalamu_core::{JobId, JobStatus, ProviderId, RunId, StepState};
use kalamu_engine::RunView;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::{Out, short};
use crate::shell::Shell;

mod follow;
mod start;
mod words;

use follow::ended;
pub(crate) use follow::follow;
#[cfg(test)]
pub use start::StartAsked;
pub use start::{StartArgs, start};
use words::{describe, run_words, step_words, steps_json};

/// What `runs` takes.
#[derive(Args)]
pub struct RunsArgs {
    #[command(subcommand)]
    action: Option<RunsAction>,
}

impl RunsArgs {
    /// Whether it may make a project.
    pub fn makes_project(&self) -> bool {
        matches!(&self.action, Some(RunsAction::Start(asked)) if asked.makes_project())
    }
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
        /// Show the run a job is a step of, and which step: the job by its id or its first
        /// characters as `jobs` lists them.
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
        /// Agree, for this run only, to send to providers you have not agreed to in the app. It
        /// sends the files to the providers the later steps name.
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
        /// Agree, for this run only, to send to providers you have not agreed to in the app. It
        /// sends the files to the run's providers.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// Stop a run: no further step starts; what was read is kept.
    Cancel {
        /// The run's id, its first characters, or its name.
        run: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Forget a run; its jobs and their results stay.
    Delete {
        /// The run's id, its first characters, or its name.
        run: String,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

/// `runs` and its subcommands.
pub async fn dispatch(shell: &Shell, asked: RunsArgs, out: Out) -> Result<Code, CliError> {
    match asked.action {
        None => list(shell, out),
        Some(RunsAction::Start(a)) => start(shell, a.asked()?, out).await,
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
    // Subscribed first, so that the start of a step whose job this makes is heard.
    let events = shell.engine.subscribe();
    shell.engine.resume_run(id)?;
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
    crate::commands::may_delete(out, yes, &question)?;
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
