//! The estimate New job shows before Start, and `--dry-run`'s report of it.

use kalamu_core::Pace;
use kalamu_engine::{EstimateRequest, NewJob};
use serde_json::json;

use super::consent::provider_names;
use crate::exit::{CliError, Code};
use crate::output::{Out, usd};
use crate::shell::Shell;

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
