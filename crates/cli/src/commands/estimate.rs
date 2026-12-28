//! The estimate New job shows before Start, and `--dry-run`'s report of it.

use kalamu_core::Pace;
use kalamu_engine::NewJob;
use serde_json::json;

use super::consent::provider_names;
use crate::exit::{CliError, Code};
use crate::output::{Out, usd};
use crate::shell::Shell;

/// The price of the estimate New job shows for `new`.
pub(crate) fn estimate_usd(shell: &Shell, new: &NewJob) -> Option<f64> {
    shell.engine.estimate_of(new).at(new.settings.pace)
}

/// `run --dry-run`: the estimate New job shows, set-up by set-up, and the providers that would
/// still need the researcher's consent; no job made, nothing sent.
pub(crate) fn estimate_only(
    shell: &Shell,
    new: &NewJob,
    (what, pipeline): (&str, Option<&str>),
    out: Out,
) -> Result<Code, CliError> {
    let estimate = shell.engine.estimate_of(new);
    let total = estimate.at(new.settings.pace);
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
    let ask = shell.engine.unconsented(NewJob::providers_of(&new.setups));
    ask.iter()
        .map(|id| provider_names(&shell.engine, std::slice::from_ref(id)))
        .collect()
}
