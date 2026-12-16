//! `resume` and `retry`: a job started again where it stopped, refused as the app's Start
//! refuses it.

use kalamu_core::{Job, JobId};

use super::{Begin, agree, follow};
use crate::exit::{CliError, Code};
use crate::jobs::{find_job, summary};
use crate::output::{Out, short};
use crate::shell::Shell;

/// What `resume` and `retry` take.
#[derive(clap::Args)]
pub struct ResumeArgs {
    /// The job, by its id or its first characters as `jobs` lists them.
    job: String,
    /// A new ceiling for the job, in US dollars.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the files to the job's providers.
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

/// What `resume` and `retry` were asked.
pub struct ResumeAsked {
    pub job: String,
    pub ceiling: Option<f64>,
    pub allow_send: bool,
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
