//! `kalamu-cli sample`: after a sample (#215), what its job's page offers, by the same code: the
//! rest of its documents read with one of its set-ups, the pages it read taken from the cache
//! at no cost ([`kalamu_engine::Engine::rest_of_sample`]); or another model on its pages beside
//! its set-ups, as the banner's *Compare with another model* asks it (`compare with`'s request,
//! [`kalamu_engine::Engine::compare_request`]). Each is refused for a project kept
//! on this computer, priced, agreed to, then started and followed. And the review list's pages
//! drawn at random (*Drawn at random*), kept with a project for the review and its manifest.
//! A sample itself is made by `run --sample`.

use clap::{Args, Subcommand};
use kalamu_core::{Job, ProviderId};
use kalamu_engine::NewJob;
use serde_json::json;

use crate::commands::agree;
use crate::compare::{self, Go, at_pace, nothing_to_pay};
use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// What `kalamu-cli sample` takes.
#[derive(Args)]
pub struct SampleArgs {
    #[command(subcommand)]
    action: SampleAction,
}

#[derive(Subcommand)]
enum SampleAction {
    /// Read every page of a sample's documents with one of its set-ups, then follow the job
    /// until it ends; the pages the sample read cost nothing. With --estimate, only say what it
    /// would cost.
    Rest {
        /// The sample's job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The set-up to read the rest with, by its label as `status` lists it; the sample's
        /// only one by default.
        #[arg(long, value_name = "LABEL")]
        setup: Option<String>,
        #[command(flatten)]
        go: Go,
    },
    /// Read the sample's pages again with another model beside its set-ups, asked the same
    /// thing, on the files you corrected or reviewed if there are any, then follow the job until
    /// it ends; only the new model is paid for. With --estimate, only say what it would cost.
    Compare {
        /// The sample's job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The model, as `kalamu-cli models` lists it: its id, or provider/id.
        #[arg(long)]
        model: String,
        /// Every file of the sample, even when some were corrected or reviewed: by default only
        /// those are compared, as the app's dialog offers first.
        #[arg(long)]
        all: bool,
        #[command(flatten)]
        go: Go,
    },
    /// Draw pages at random from those nothing flags in a project's review list, to see how the
    /// rest reads; kept with the project, and written in `projects export review`. With
    /// --remove, the sample is removed.
    Review(crate::projects::selection::DrawArgs),
}

/// Runs `kalamu-cli sample`.
pub async fn dispatch(shell: &Shell, args: SampleArgs, out: Out) -> Result<Code, CliError> {
    match args.action {
        SampleAction::Rest { job, setup, go } => {
            rest(shell, &job, setup.as_deref(), &go, out).await
        }
        SampleAction::Compare {
            job,
            model,
            all,
            go,
        } => {
            let earlier = a_sample(shell, &job)?;
            let choice = compare::Choice {
                model,
                ..compare::Choice::default()
            };
            let documents = compare::scope(all);
            let request =
                compare::request(shell, &earlier, &choice, documents, go.name.as_deref(), out)?;
            compare::make(shell, &earlier, request, &go, out).await
        }
        SampleAction::Review(asked) => crate::projects::selection::draw(shell, asked, out),
    }
}

/// What `run --sample` and `--spread` ask: so many pages of each document, spread through it
/// or the first ones.
pub fn pages(sample: Option<u32>, spread: bool) -> Result<Option<(u32, bool)>, CliError> {
    match sample {
        Some(0) => Err(CliError::Usage(
            "a sample is one page of each document or more".into(),
        )),
        Some(n) => Ok(Some((n, spread))),
        None => Ok(None),
    }
}

/// A sample set on a job about to be made, as New job's *Try a sample first* sets it, for a
/// task that reads page by page; refused for one that does not.
pub fn apply(shell: &Shell, new: &mut NewJob, sample: Option<(u32, bool)>) -> Result<(), CliError> {
    let Some((pages, spread)) = sample else {
        return Ok(());
    };
    let samples = shell
        .engine
        .task_rules()
        .into_iter()
        .find(|r| r.task == new.task)
        .is_some_and(|r| r.samples);
    if !samples {
        return Err(CliError::Usage(format!(
            "a {} job does not read page by page: leave out --sample",
            new.task.as_str()
        )));
    }
    new.settings.sample_pages = Some(pages);
    new.settings.sample_spread = spread;
    Ok(())
}

/// The job `asked` names, refused unless it is a sample.
fn a_sample(shell: &Shell, asked: &str) -> Result<Job, CliError> {
    let id = find_job(&shell.engine, asked)?;
    let job = shell.engine.job(id)?;
    if job.settings.sample_pages.is_none() {
        return Err(CliError::Usage(format!(
            "job {} is not a sample: `kalamu-cli compare with` compares any finished job",
            short(id)
        )));
    }
    Ok(job)
}

/// The rest of the sample `job` with its set-up `setup`: refused for a project kept on this
/// computer first, then priced, agreed to, made, started and followed.
async fn rest(
    shell: &Shell,
    job: &str,
    setup: Option<&str>,
    go: &Go,
    out: Out,
) -> Result<Code, CliError> {
    let ceiling = crate::checked_ceiling(go.ceiling)?;
    let sample = a_sample(shell, job)?;
    let setup = find_setup(&sample, setup)?.clone();
    let providers: Vec<ProviderId> = std::iter::once(setup.provider.clone())
        .chain(setup.merge.as_ref().map(|m| m.provider.clone()))
        .collect();
    shell
        .engine
        .check_kept_from_job(sample.id, None, &providers)?;
    let rest = shell.engine.rest_estimate(sample.id, setup.id)?;
    let price = at_pace(sample.settings.pace, &rest.estimate);
    let cost = if nothing_to_pay(&rest.estimate) {
        "nothing to pay: it runs on this computer".to_string()
    } else {
        format!("about {}", usd(price))
    };
    let needs_consent = shell
        .engine
        .unconsented(&shell.settings.ai_consent, providers.clone());
    for provider in &needs_consent {
        out.note(format!(
            "  sends the files to {}: running it needs --allow-send, or your consent in Kalamu",
            provider.as_str()
        ));
    }
    out.say(
        format!(
            "Every page of “{}” with “{}” ({}/{}): {cost}; the {} page(s) already read cost nothing.",
            sample.name,
            setup.label,
            setup.provider.as_str(),
            setup.model,
            rest.cached_pages
        ),
        json!({
            "event": "rest_estimate",
            "job": sample.id,
            "setup": setup.label,
            "provider": setup.provider,
            "model": setup.model,
            "estimate_usd": price,
            "cached_pages": rest.cached_pages,
            "needs_consent": needs_consent,
            "estimate": rest.estimate,
        }),
    );
    if go.estimate {
        return Ok(Code::Done);
    }
    agree(shell, providers, go.allow_send, out)?;
    let name = go
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{} (every page)", sample.name));
    let made = shell.engine.rest_of_sample(sample.id, setup.id, name)?;
    compare::started(shell, &sample, &made, ceiling, price, out).await
}
