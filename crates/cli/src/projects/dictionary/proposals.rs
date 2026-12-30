//! A model's proposals of merges among a field's rows, asked as the *Dictionary* tab asks them:
//! the rows written as texts (`crates/shell/src/dictionary.rs`), their estimate, the job made for the
//! project with the dictionary's own prompt and followed to its end as `run` follows a job. A
//! project kept on this computer is refused, consent is asked for this run only, and the job's
//! ceiling and the month's apply. Proposals are only listed: one is applied when the researcher
//! accepts it, through the same merge as by hand.

use clap::Subcommand;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::{CollectionId, SetupRequest, Task};
use kalamu_dictionary::{Proposal, ProposalsView};
use kalamu_engine::EstimateRequest;
use serde_json::json;

use super::{Opened, refused};
use crate::commands::{self, ResumeAsked};
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::projects::search::wait;
use crate::projects::{Ctx, find};
use kalamu_shell::dictionary::{self as shared, NotProposed};

/// What `dictionary propose` takes.
#[derive(clap::Args)]
pub struct ProposeArgs {
    /// The field whose rows are compared, by its key or its label.
    #[arg(long)]
    field: Option<String>,
    /// Only the rows this collection's documents list.
    #[arg(long)]
    collection: Option<String>,
    /// The model, as `models --task analysis` lists it: its id, or provider/id.
    #[arg(long)]
    model: String,
    /// fast, or economy (batch) for the provider's batch service where it has one: about half
    /// the price, results within a day.
    #[arg(long, default_value = "fast")]
    pace: String,
    /// Only say what it would send and cost; nothing is made or sent.
    #[arg(long)]
    estimate: bool,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the rows to the model's provider.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
    /// The most the job may spend, in US dollars; Settings' default ceiling otherwise.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
}

#[derive(Subcommand)]
pub enum ProposalAction {
    /// Merge a proposal's rows under its label, as the tab's *Merge* does.
    #[command(override_usage = usage("accept [OPTIONS] <PROPOSAL>"))]
    Accept {
        /// The proposal, by the first characters of its reference as `proposals` lists it.
        proposal: String,
        /// Another label than the model's.
        #[arg(long)]
        label: Option<String>,
        /// A row of the proposal to leave out of the merge, repeated.
        #[arg(long = "leave-out", value_name = "ROW")]
        leave_out: Vec<String>,
    },
    /// Turn a proposal down; with --undo, take that back.
    #[command(override_usage = usage("dismiss [OPTIONS] <PROPOSAL>"))]
    Dismiss {
        /// The proposal, by the first characters of its reference as `proposals` lists it.
        proposal: String,
        /// Take back a proposal turned down: it is open again.
        #[arg(long)]
        undo: bool,
    },
    /// Forget a request and its proposals; its job stays among the jobs.
    #[command(override_usage = usage("forget [OPTIONS] <REQUEST>"))]
    Forget {
        /// The request, by the first characters of its id as `proposals` lists it.
        request: String,
    },
}

/// The usage line of one of `proposals`' commands, `rest` being the command and what it takes
/// as clap writes them. Clap puts a parent's arguments in a command's usage line but not a
/// grandparent's, so these would leave out the project the dictionary takes, which every other
/// nested command's line names; the program's name is the one it was started by, as clap
/// writes it.
fn usage(rest: &str) -> String {
    let program = std::env::args_os()
        .next()
        .and_then(|first| {
            std::path::Path::new(&first)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "kalamu-cli".into());
    format!("{program} projects dictionary <PROJECT> proposals {rest}")
}

fn not_proposed(e: NotProposed) -> CliError {
    match e {
        NotProposed::Dictionary(e) => refused(e),
        NotProposed::Engine(e) => e.into(),
        NotProposed::Folder(e) => CliError::Other(format!(
            "the folder of the request's provenance cannot be made: {e}"
        )),
    }
}

/// A proposal's short reference: the start of the fingerprint of its field and key, the same each
/// time the same rows of the field are proposed together.
fn reference(proposal: &Proposal) -> String {
    sha256_hex(format!("{}\u{1f}{}", proposal.namespace, proposal.key).as_bytes())
        .chars()
        .take(8)
        .collect()
}

/// Asks the model for proposals among a field's rows: the estimate, then, unless only that is
/// asked, the job made once the project may send its rows and the researcher agreed, then
/// followed to its end.
pub fn propose(ctx: &Ctx, d: &Opened, args: ProposeArgs, out: Out) -> Result<Code, CliError> {
    let shell = ctx.shell;
    let namespace = d.field(args.field.as_deref())?;
    let label = d
        .view
        .namespaces
        .iter()
        .find(|n| n.key == namespace)
        .map_or_else(|| namespace.clone(), |n| n.label.clone());
    let collection: Option<CollectionId> = match &args.collection {
        Some(c) => {
            let view = ctx.projects.view(d.project).map_err(find::refused)?;
            Some(find::collection(&view, c)?)
        }
        None => None,
    };
    let pace = crate::choose::pace(&args.pace)?;
    let catalog = shell.engine.catalog();
    let model = crate::choose::model(&catalog, &args.model)?;
    let setup = SetupRequest {
        question_set: None,
        provider: model.provider.clone(),
        model: model.id.clone(),
        preset_id: Some(kalamu_prompts::DICTIONARY_MERGES.to_string()),
        label: None,
        options: Default::default(),
        merge: None,
    };
    // A project kept on this computer first, as the app asks it: its rows go to no model off
    // it, and the engine asks again when the job is made.
    shell.engine.check_kept_project(d.project, &setup)?;
    let plan = shared::plan(
        &d.dictionary,
        &shell.engine,
        d.project,
        collection,
        &namespace,
        &setup,
    )
    .map_err(not_proposed)?;
    let estimate = shell.engine.estimate(&EstimateRequest {
        task: Task::Analysis,
        sources: plan.sources.clone(),
        setups: vec![setup.clone()],
        sample_pages: None,
        sample_spread: false,
    });
    let row = estimate.rows.first();
    let price = row.and_then(|r| match pace {
        kalamu_core::Pace::Fast => r.estimate.usd,
        kalamu_core::Pace::Economy => r.estimate.economy_usd,
    });
    let cost = if row.is_some_and(|r| r.nothing_to_pay) {
        "on this computer, nothing to pay".to_string()
    } else {
        format!("about {}", usd(price))
    };
    out.say(
        format!(
            "Sends {} row(s) of “{label}” in {} text(s) to {}: {cost}",
            plan.rows,
            plan.sources.len(),
            model.id
        ),
        json!({
            "event": "estimate",
            "field": namespace,
            "rows": plan.rows,
            "texts": plan.sources.len(),
            "estimate_usd": price,
            "pace": pace,
            "estimate": estimate,
        }),
    );
    if args.estimate {
        return Ok(Code::Done);
    }
    if pace == kalamu_core::Pace::Economy && row.is_some_and(|r| r.estimate.economy_usd.is_none()) {
        return Err(CliError::Usage(format!(
            "{} has no batch service for this: ask with --pace fast",
            model.id
        )));
    }
    commands::agree(shell, vec![setup.provider.clone()], args.allow_send, out)?;
    let job = shared::proposal_job(
        &d.dictionary,
        &shell.engine,
        &shell.data,
        d.project,
        collection,
        &namespace,
        shared::job_name(&label),
        setup,
        pace,
    )
    .map_err(not_proposed)?;
    out.say(
        format!(
            "Job {} “{}”: {} text(s), estimated {}",
            short(job.id),
            job.name,
            job.sources.len(),
            usd(price)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "field": namespace,
            "files": job.sources.len(),
            "estimate_usd": price,
        }),
    );
    // Started and followed as `resume` does, which asks again what the app's Start asks; the
    // researcher agreed above.
    wait(commands::resume(
        shell,
        ResumeAsked {
            job: job.id.to_string(),
            ceiling: args.ceiling,
            allow_send: true,
            ..ResumeAsked::default()
        },
        out,
    ))
}

/// The proposals listed, or one accepted or turned down, or a request forgotten.
pub fn dispatch(d: &Opened, action: Option<ProposalAction>, out: Out) -> Result<Code, CliError> {
    let view = d.dictionary.proposals(d.project).map_err(refused)?;
    match action {
        None => list(&view, out),
        Some(ProposalAction::Accept {
            proposal,
            label,
            leave_out,
        }) => {
            let x = one(&view, &proposal, d)?;
            let left: Vec<String> = leave_out
                .iter()
                .map(|asked| member(x, asked))
                .collect::<Result<_, _>>()?;
            let items: Vec<_> = x
                .members
                .iter()
                .filter(|m| !left.contains(&m.key))
                .map(|m| m.item.clone())
                .collect();
            let label = label.unwrap_or_else(|| x.label.clone());
            let entry = d
                .dictionary
                .merge(d.project, &x.namespace, &items, label.trim())
                .map_err(refused)?;
            out.say(
                format!(
                    "merged into “{}” ({}): {}",
                    entry.label,
                    short(entry.id),
                    entry.forms.join(", ")
                ),
                json!({ "event": "entry", "entry": entry }),
            );
            Ok(Code::Done)
        }
        Some(ProposalAction::Dismiss { proposal, undo }) => {
            let x = one(&view, &proposal, d)?;
            d.dictionary
                .dismiss(d.project, &x.namespace, &x.key, !undo)
                .map_err(refused)?;
            out.say(
                format!(
                    "proposal {} “{}” {}",
                    reference(x),
                    x.label,
                    if undo { "offered again" } else { "turned down" }
                ),
                json!({ "event": "proposal", "proposal": reference(x), "dismissed": !undo }),
            );
            Ok(Code::Done)
        }
        Some(ProposalAction::Forget { request }) => {
            let wanted = request.trim().to_lowercase();
            let found: Vec<_> = view
                .requests
                .iter()
                .filter(|r| !wanted.is_empty() && r.id.starts_with(&wanted))
                .collect();
            let r = match found.as_slice() {
                [one] => *one,
                [] => {
                    return Err(CliError::NotFound(format!(
                        "no request “{request}”: `{} proposals` lists them",
                        d.listed_by()
                    )));
                }
                _ => {
                    return Err(CliError::Usage(format!(
                        "several requests answer to “{request}”: give more of the id"
                    )));
                }
            };
            d.dictionary
                .forget_request(d.project, &r.id)
                .map_err(refused)?;
            out.say(
                format!(
                    "request {} forgotten; job {} stays among the jobs",
                    short(&r.id),
                    short(r.job_id)
                ),
                json!({ "event": "forgotten", "request": r.id, "job": r.job_id }),
            );
            Ok(Code::Done)
        }
    }
}

/// The requests, newest first, then the proposals still open and those turned down.
fn list(view: &ProposalsView, out: Out) -> Result<Code, CliError> {
    if view.requests.is_empty() {
        out.note("No proposals asked yet: `dictionary <project> propose` asks a model.");
    }
    for r in &view.requests {
        out.say(
            format!(
                "request {} ({}): job {} {:?}, {} row(s) in {} group(s), {} answered, {} \
                 proposal(s){}",
                short(&r.id),
                r.namespace,
                short(r.job_id),
                r.status,
                r.rows,
                r.groups,
                r.answered,
                r.proposals,
                if r.unknown > 0 {
                    format!(", {} reference(s) to no row dropped", r.unknown)
                } else {
                    String::new()
                }
            ),
            json!({ "event": "request", "request": r }),
        );
    }
    for x in &view.proposals {
        let members: Vec<&str> = x.members.iter().map(|m| m.label.as_str()).collect();
        out.say(
            format!(
                "{} {} “{}” ({}{}): {} — {}",
                reference(x),
                x.namespace,
                x.label,
                x.certainty,
                if x.dismissed { ", turned down" } else { "" },
                members.join(" + "),
                x.reason
            ),
            json!({ "event": "proposal", "reference": reference(x), "proposal": x }),
        );
    }
    Ok(Code::Done)
}

/// The proposal `asked` names: the start of its reference, or its key.
fn one<'a>(view: &'a ProposalsView, asked: &str, d: &Opened) -> Result<&'a Proposal, CliError> {
    let wanted = asked.trim().to_lowercase();
    let found: Vec<&Proposal> = view
        .proposals
        .iter()
        .filter(|x| x.key == asked || (!wanted.is_empty() && reference(x).starts_with(&wanted)))
        .collect();
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(CliError::NotFound(format!(
            "no proposal “{asked}”: `{} proposals` lists them",
            d.listed_by()
        ))),
        _ => Err(CliError::Usage(format!(
            "several proposals answer to “{asked}”: give more of the reference"
        ))),
    }
}

/// The key of the proposal's row `asked` names, by its label (any case) or one of its forms.
fn member(x: &Proposal, asked: &str) -> Result<String, CliError> {
    let wanted = asked.trim().to_lowercase();
    x.members
        .iter()
        .find(|m| {
            m.label.to_lowercase() == wanted || m.forms.iter().any(|f| f.to_lowercase() == wanted)
        })
        .map(|m| m.key.clone())
        .ok_or_else(|| {
            CliError::NotFound(format!("the proposal “{}” holds no row “{asked}”", x.label))
        })
}
