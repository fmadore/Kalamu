//! A comparison made from finished work, as the app's dialog makes it: what was typed read into
//! the researcher's choices, made into the request by the engine as the app's command makes it
//! ([`kalamu_engine::Engine::compare_request`]), refused for a project kept on this computer
//! before anything else, priced (the new model alone, the earlier results from the cache),
//! agreed to, made by the engine, joined to the earlier job's projects, then started and
//! followed as the app starts it.

use kalamu_core::{Job, ProviderId, SourceId};
use kalamu_engine::{CompareAsked, CompareDocuments, CompareEstimate, CompareRequest};
use serde_json::json;

use super::{Choice, Go, nothing_to_pay};
use crate::choose;
use crate::commands::{Begin, Unreachable, agree, follow};
use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_source};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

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
    let documents = if !files.is_empty() {
        let mut ids: Vec<SourceId> = Vec::new();
        for file in files {
            let found = find_source(&earlier, file)?.id;
            if !ids.contains(&found) {
                ids.push(found);
            }
        }
        CompareDocuments::Chosen { sources: ids }
    } else {
        scope(all)
    };
    let request = request(shell, &earlier, choice, documents, go.name.as_deref(), out)?;
    make(shell, &earlier, request, &go, out).await
}

/// The files a comparison reads unless some are named: those corrected or reviewed, as the app's
/// dialog offers first (every one when there are none), or with `all` every one.
pub(crate) fn scope(all: bool) -> CompareDocuments {
    if all {
        CompareDocuments::All
    } else {
        CompareDocuments::Reviewed
    }
}

/// The name the app gives a comparison: the earlier job's, with what it is.
pub(crate) fn compared_name(earlier: &Job) -> String {
    format!("{} (compared)", earlier.name)
}

/// The request the app's dialog sends for the same choices: what was typed read into them
/// (the model, which must do the earlier job's task; the prompt, refused for a model that takes
/// none; the thinking level among the model's), named `name` or the earlier job's with what it
/// is, then made into the request by the engine as the app's command makes it.
pub(crate) fn request(
    shell: &Shell,
    earlier: &Job,
    choice: &Choice,
    documents: CompareDocuments,
    name: Option<&str>,
    out: Out,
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
            Some(choose::prompt(&prompts, asked, std::slice::from_ref(&earlier.task))?.id)
        }
    };
    let name = name
        .filter(|n| !n.trim().is_empty())
        .map_or_else(|| compared_name(earlier), String::from);
    let reviewed_first = documents == CompareDocuments::Reviewed;
    let request = shell.engine.compare_request(CompareAsked {
        job: earlier.id,
        provider: model.provider.clone(),
        model: model.id.clone(),
        preset_id,
        reasoning: choose::reasoning(model, choice.reasoning.as_deref())?,
        documents,
        name,
    })?;
    if let Some(sources) = request.sources.as_ref().filter(|_| reviewed_first) {
        out.note(format!(
            "On the {} file(s) you corrected or marked as reviewed: --all compares every file.",
            sources.len()
        ));
    }
    Ok(request)
}

/// The comparison `request` asks of `earlier`: refused first for a project kept on this
/// computer, as the app's command refuses it; priced; then, unless only the estimate was asked,
/// agreed to (every provider the comparison sends to once started, as the app asks before it
/// starts it), made, joined to the earlier job's projects, started and followed.
pub(crate) async fn make(
    shell: &Shell,
    earlier: &Job,
    request: CompareRequest,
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
    if estimate.same_setup {
        // As the app's dialog keeps Start off, before a price is given or anything agreed to.
        return Err(kalamu_engine::EngineError::SameSetup(request.model).into());
    }
    let providers = sent_to(shell, earlier, &request);
    let price = estimate.estimate.at(earlier.settings.pace);
    say_estimate(shell, earlier, &request, &estimate, &providers, out);
    if go.estimate {
        return Ok(Code::Done);
    }
    agree(shell, providers, go.allow_send, out)?;
    let made = shell.engine.compare_job(request)?;
    started(shell, earlier, &made, ceiling, price, out).await
}

/// The providers a comparison sends to once started: the new model's, and every earlier
/// set-up's with the step that combines its answers. The app asks the same of the job made
/// before it starts it (`start_job`, through [`kalamu_engine::Engine::providers_ahead`]), the
/// earlier pages the cache holds or not, so the command line asks it before the job is made.
fn sent_to(shell: &Shell, earlier: &Job, request: &CompareRequest) -> Vec<ProviderId> {
    let mut providers = vec![request.provider.clone()];
    for sends in earlier.sends() {
        // A provider since removed is sent nothing: its pages stay unread.
        if shell.engine.provider(&sends.provider).is_ok() && !providers.contains(&sends.provider) {
            providers.push(sends.provider);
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
    let price = estimate.estimate.at(earlier.settings.pace);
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
            "  {} piece(s) read before are no longer kept, or lack something: read again with the \
             earlier model, at its own price, on top of the price above",
            estimate.read_again_pieces
        ));
    }
    let needs_consent: Vec<ProviderId> = shell.engine.unconsented(providers.to_vec());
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
    kalamu_shell::projects::join_projects(&projects, earlier, made);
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
    follow(shell, made, Begin::Start, Unreachable::Ends, out).await
}
