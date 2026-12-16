//! A comparison made from finished work, as the app's dialog makes it: the request read from
//! what was typed, refused for a project kept on this computer before anything else, priced
//! (the new model alone, the earlier results from the cache), agreed to, made by the engine,
//! joined to the earlier job's projects, then started and followed as the app starts it.

use kalamu_core::{Job, ProviderId, SetupOptions, SourceId};
use kalamu_engine::{CompareEstimate, CompareRequest};
use serde_json::json;

use super::{Choice, Go, at_pace, nothing_to_pay};
use crate::choose;
use crate::commands::{Begin, agree, follow};
use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_source};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// What a comparison is made from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Earlier {
    /// Any finished job, on the files chosen (`compare with`, `projects compare`).
    Job,
    /// A sample, on its pages, with the sample's prompt and options (`sample compare`).
    Sample,
}

/// `compare with`: the finished job `job` compared with the model chosen, on the files named,
/// or those corrected or reviewed (every file when there are none, or with `all`), as the app's
/// dialog offers them first.
pub async fn with(
    shell: &Shell,
    job: &str,
    choice: &Choice,
    files: &[String],
    all: bool,
    go: Go,
    out: Out,
) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, job)?;
    let earlier = shell.engine.job(id)?;
    let sources: Option<Vec<SourceId>> = if !files.is_empty() {
        let mut ids = Vec::new();
        for file in files {
            let found = find_source(&earlier, file)?.id;
            if !ids.contains(&found) {
                ids.push(found);
            }
        }
        Some(ids)
    } else if all {
        None
    } else {
        let reviewed = shell.engine.reviewed_sources(id)?;
        if reviewed.is_empty() {
            None
        } else {
            out.note(format!(
                "On the {} file(s) you corrected or marked as reviewed: --all compares every file.",
                reviewed.len()
            ));
            Some(reviewed.iter().map(|r| r.source_id).collect())
        }
    };
    let name = go
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| compared_name(&earlier));
    let request = request(shell, &earlier, choice, sources, name)?;
    make(shell, &earlier, request, Earlier::Job, &go, out).await
}

/// The name the app gives a comparison: the earlier job's, with what it is.
pub(crate) fn compared_name(earlier: &Job) -> String {
    format!("{} (compared)", earlier.name)
}

/// The request the app's dialog sends for `choice` (`src/lib/compareWith.ts`): the model, which
/// must do the earlier job's task; its prompt only when another than the earlier one's was named
/// (and the model takes one); its options only when a thinking level was named, the earlier
/// first set-up's with that level, else the engine keeps the earlier ones and lets the new model
/// settle its level ([`CompareRequest`]'s own rule).
pub(crate) fn request(
    shell: &Shell,
    earlier: &Job,
    choice: &Choice,
    sources: Option<Vec<SourceId>>,
    name: String,
) -> Result<CompareRequest, CliError> {
    let catalog = shell.engine.catalog();
    let model = choose::model(&catalog, &choice.model)?;
    if !model.does(earlier.task) {
        return Err(CliError::Usage(format!(
            "{} does not do {}, the task of “{}”",
            model.id,
            earlier.task.as_str(),
            earlier.name
        )));
    }
    let earlier_preset = earlier
        .setups
        .iter()
        .find_map(|s| s.prompt.preset_id.clone());
    let preset_id = match choice.prompt.as_deref() {
        None => None,
        Some(_) if !model.accepts_prompt => {
            return Err(CliError::Usage(format!(
                "{} takes no prompt: leave out --prompt",
                model.id
            )));
        }
        Some(asked) => {
            let prompts = shell.engine.with_prompts(|p| p.list(None));
            let found = choose::prompt(&prompts, asked, std::slice::from_ref(&earlier.task))?;
            (Some(&found.id) != earlier_preset.as_ref()).then_some(found.id)
        }
    };
    let options = match (
        choose::reasoning(model, choice.reasoning.as_deref())?,
        earlier.setups.first(),
    ) {
        (Some(level), Some(first)) => Some(SetupOptions {
            reasoning: Some(level),
            ..first.options.clone()
        }),
        _ => None,
    };
    Ok(CompareRequest {
        job: earlier.id,
        provider: model.provider.clone(),
        model: model.id.clone(),
        preset_id,
        options,
        sources,
        name,
    })
}

/// The comparison `request` asks of `earlier`: refused first for a project kept on this
/// computer, as the app's command refuses it; priced; then, unless only the estimate was asked,
/// agreed to (the new model's provider, and the earlier ones when pages the cache no longer
/// holds are read again), made, joined to the earlier job's projects, started and followed.
pub(crate) async fn make(
    shell: &Shell,
    earlier: &Job,
    request: CompareRequest,
    from: Earlier,
    go: &Go,
    out: Out,
) -> Result<Code, CliError> {
    let ceiling = crate::checked_ceiling(go.ceiling)?;
    shell.engine.check_kept_from_job(
        earlier.id,
        request.sources.as_deref(),
        std::slice::from_ref(&request.provider),
    )?;
    let estimate = shell.engine.compare_estimate(&request)?;
    let providers = sent_to(shell, earlier, &request, &estimate);
    let price = at_pace(earlier.settings.pace, &estimate.estimate);
    say_estimate(shell, earlier, &request, &estimate, &providers, out);
    if go.estimate {
        return Ok(Code::Done);
    }
    agree(shell, providers, go.allow_send, out)?;
    let made = match from {
        Earlier::Sample => shell.engine.compare_sample(
            earlier.id,
            request.provider.clone(),
            request.model.clone(),
            request.name.clone(),
        )?,
        Earlier::Job => shell.engine.compare_job(request)?,
    };
    started(shell, earlier, &made, ceiling, price, out).await
}

/// The providers a comparison sends to: the new model's, and the earlier set-ups' when some of
/// their pages are read again because the cache no longer holds them.
fn sent_to(
    shell: &Shell,
    earlier: &Job,
    request: &CompareRequest,
    estimate: &CompareEstimate,
) -> Vec<ProviderId> {
    let mut providers = vec![request.provider.clone()];
    if estimate.read_again_pieces > 0 {
        let earlier_ones = earlier.setups.iter().flat_map(|s| {
            std::iter::once(s.provider.clone()).chain(s.merge.as_ref().map(|m| m.provider.clone()))
        });
        for provider in earlier_ones {
            // A provider since removed reads nothing again: its pages stay unread.
            if shell.engine.provider(&provider).is_ok() && !providers.contains(&provider) {
                providers.push(provider);
            }
        }
    }
    providers
}

/// What the comparison costs, said as the dialog says it before anything is sent.
fn say_estimate(
    shell: &Shell,
    earlier: &Job,
    request: &CompareRequest,
    estimate: &CompareEstimate,
    providers: &[ProviderId],
    out: Out,
) {
    let files = request
        .sources
        .as_ref()
        .map_or(earlier.sources.len(), Vec::len);
    let model = format!("{}/{}", request.provider.as_str(), request.model);
    let price = at_pace(earlier.settings.pace, &estimate.estimate);
    let cost = if nothing_to_pay(&estimate.estimate) {
        format!("nothing to pay for {model}: it runs on this computer")
    } else {
        match price {
            Some(_) => format!("about {} for {model}", usd(price)),
            None => format!("{model} has no published price"),
        }
    };
    let mut earlier_models: Vec<String> = earlier.setups.iter().map(|s| s.model.clone()).collect();
    earlier_models.dedup();
    out.note(format!(
        "  the results of {} cost nothing: {} piece(s) come from what Kalamu kept",
        earlier_models.join(", "),
        estimate.cached_pieces
    ));
    if !estimate.retired.is_empty() {
        out.note(format!(
            "  {} no longer served: results only from what Kalamu kept",
            estimate.retired.join(", ")
        ));
    }
    if estimate.read_again_pieces > 0 {
        out.note(format!(
            "  {} piece(s) read before are no longer kept: read again with the earlier model and \
             paid for, on top of the price above",
            estimate.read_again_pieces
        ));
    }
    let needs_consent: Vec<ProviderId> = shell
        .engine
        .unconsented(&shell.settings.ai_consent, providers.to_vec());
    for provider in &needs_consent {
        out.note(format!(
            "  sends the files to {}: running it needs --allow-send, or your consent in Kalamu",
            provider.as_str()
        ));
    }
    out.say(
        format!(
            "Comparing “{}” with {model} on {files} file(s): {cost}.",
            earlier.name
        ),
        json!({
            "event": "compare_estimate",
            "job": earlier.id,
            "provider": request.provider,
            "model": request.model,
            "files": files,
            "estimate_usd": price,
            "cached_pieces": estimate.cached_pieces,
            "read_again_pieces": estimate.read_again_pieces,
            "retired": estimate.retired,
            "needs_consent": needs_consent,
            "estimate": estimate.estimate,
        }),
    );
}

/// A job made from `earlier` (a comparison, the rest of a sample): joined to the projects its
/// files are documents of there, as the app's command joins it, its ceiling set, then started
/// and followed until it ends, as the app starts it.
pub(crate) async fn started(
    shell: &Shell,
    earlier: &Job,
    made: &Job,
    ceiling: Option<f64>,
    estimate_usd: Option<f64>,
    out: Out,
) -> Result<Code, CliError> {
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    crate::headless::projects::join_projects(&projects, earlier, made);
    if ceiling.is_some() {
        shell.engine.set_job_ceiling(made.id, ceiling)?;
    }
    let setups: Vec<&str> = made.setups.iter().map(|s| s.label.as_str()).collect();
    out.say(
        format!(
            "Job {} “{}”: {} file(s) with {}, from job {}, estimated {}",
            short(made.id),
            made.name,
            made.sources.len(),
            setups.join(", "),
            short(earlier.id),
            usd(estimate_usd)
        ),
        json!({
            "event": "job_created",
            "job": made.id,
            "name": made.name,
            "from_job": earlier.id,
            "setups": setups,
            "files": made.sources.len(),
            "estimate_usd": estimate_usd,
        }),
    );
    follow(shell, made, Begin::Start, out).await
}
