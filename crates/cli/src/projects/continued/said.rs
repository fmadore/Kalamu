//! A reviewed selection in lines: as it stands before it is approved, and as its record keeps
//! it. Each document stands under what becomes of it, with whose decision it carries and what a
//! model answered, which is never said to be a decision.

use kalamu_catalog::CannotRun;
use kalamu_core::handoff::RemovedWhy;
use kalamu_core::{
    AskedOf, CannotReadWhy, DecidedBy, Handoff, HandoffDocument, HandoffInput, HandoffPipeline,
    HandoffQuestion, HandoffSort, HandoffSummary, InputFrom, Outcome, ProviderId, SinceEarlier,
    TagDecision,
};
use kalamu_shell::handoff::{HandoffBlocker, HandoffPreview};
use serde_json::json;

use crate::commands::provider_names;
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// The selection as it stands: one JSON line with all of it, or its documents in groups, then
/// what changed since the last one, what keeps it, what it costs and where it goes.
pub fn preview(shell: &Shell, shown: &HandoffPreview, out: Out) {
    if out.json {
        out.say(
            "",
            json!({ "event": "selection_preview", "preview": shown }),
        );
        return;
    }
    let n = &shown.counts;
    let of = shown
        .collection
        .as_ref()
        .map_or_else(String::new, |c| format!(", collection “{}”", c.name));
    let named = match n.named {
        0 => String::new(),
        named => format!(", {named} named with no decision"),
    };
    out.note(format!(
        "“{}”{of}: {} document(s), {} kept ({} by hand{named}), {} set aside ({} by hand), {} \
         undecided",
        shown.project_name,
        n.documents,
        n.kept,
        n.kept_by_hand,
        n.set_aside,
        n.set_aside_by_hand,
        n.undecided
    ));
    asked_with(shown.question.as_ref(), &shown.sorts, &shown.pipeline, out);
    documents(&shown.documents, None, out);
    if let Some(since) = &shown.since {
        compared(since, out);
    }
    for blocker in &shown.blockers {
        out.note(self::blocker(shell, blocker));
    }
    let mut away: Vec<ProviderId> = Vec::new();
    for setup in shown.pipeline.setups.iter().filter(|s| s.leaves) {
        if !away.contains(&setup.provider) {
            away.push(setup.provider.clone());
        }
    }
    let sends = if away.is_empty() {
        "nothing leaves this computer".to_string()
    } else {
        let first = match shown.sent_first {
            0 => String::new(),
            n => format!(", {n} of them leaving this computer for the first time"),
        };
        format!(
            "sends the documents to {}{first}",
            provider_names(&shell.engine, &away)
        )
    };
    if shown.counts.reads > 0 {
        out.note(format!("Estimated {}; {sends}.", usd(shown.total_usd)));
    }
    let unconsented = shell.engine.unconsented(away);
    if !unconsented.is_empty() {
        out.note(format!(
            "You have not agreed to {} in Kalamu: going on needs --allow-send.",
            provider_names(&shell.engine, &unconsented)
        ));
    }
}

/// A selection that went on, with each of its documents.
pub fn record(record: &Handoff, out: Out) {
    if out.json {
        out.say("", json!({ "event": "selection_record", "record": record }));
        return;
    }
    summary(&record.summary(), out);
    asked_with(
        record.question.as_ref(),
        &record.sorts,
        &record.pipeline,
        out,
    );
    documents(&record.documents, Some(&record.job_name), out);
}

/// A selection that went on, in a line.
pub fn summary(s: &HandoffSummary, out: Out) {
    let n = &s.counts;
    let of = s
        .collection
        .as_ref()
        .map_or_else(String::new, |c| format!(" of “{}”", c.name));
    out.say(
        format!(
            "{}  {}  {} document(s){of}{} to “{}”, job {} “{}”; {} left behind, {} set aside, {} \
             undecided",
            short(s.id),
            s.approved_at.utc_date(),
            n.reads,
            if s.named { ", named one by one," } else { "" },
            s.pipeline_name,
            short(s.job_id),
            s.job_name,
            n.left_behind(),
            n.set_aside,
            n.undecided
        ),
        json!({ "event": "selection", "selection": s }),
    );
}

/// The question shown beside the decisions, the thresholds that gave some of them, and the
/// pipeline with its models and prompts.
fn asked_with(
    question: Option<&HandoffQuestion>,
    sorts: &[HandoffSort],
    pipeline: &HandoffPipeline,
    out: Out,
) {
    match question {
        Some(q) => out.note(format!(
            "  question   {} ({}, {}, job {})",
            q.text,
            q.task.as_str(),
            q.model,
            short(q.job_id)
        )),
        None => out.note("  question   none asked of a model"),
    }
    for sort in sorts {
        out.note(format!(
            "  thresholds “{}”, applied on {}",
            sort.title,
            sort.applied_at.utc_date()
        ));
    }
    let models: Vec<String> = pipeline
        .setups
        .iter()
        .map(|s| {
            let combines = if s.combines { ", combines" } else { "" };
            format!("{} with “{}”{combines}", s.model, s.prompt_name)
        })
        .collect();
    out.note(format!(
        "  pipeline   {} ({}: {})",
        pipeline.name,
        pipeline.task.as_str(),
        models.join("; ")
    ));
}

/// The documents under what becomes of them; `job` is the job made of them, once there is one.
fn documents(all: &[HandoffDocument], job: Option<&str>, out: Out) {
    let read = match job {
        Some(job) => format!("Given to “{job}”"),
        None => "To be read".to_string(),
    };
    let groups = [
        (read.as_str(), "read_by_the_job"),
        (
            "Read already by an earlier selection's job, unchanged since (--again gives them again)",
            "read_by_an_earlier_job",
        ),
        (
            "Kept, and read several times with no reading preferred (`projects prefer` chooses one)",
            "no_reading_chosen",
        ),
        ("Kept, and cannot be read as asked", "cannot_be_read"),
        ("Set aside", "set_aside"),
        ("Undecided", "undecided"),
    ];
    for (heading, outcome) in groups {
        let found: Vec<&HandoffDocument> = all
            .iter()
            .filter(|d| d.outcome.as_str() == outcome)
            .collect();
        if found.is_empty() {
            continue;
        }
        out.note(format!("{heading}, {}:", found.len()));
        for d in found {
            out.note(format!("  {}: {}", d.title, about(d)));
        }
    }
}

/// What is said of a document beside its title: what it gives or why nothing, whose decision it
/// carries, and what a model answered.
fn about(d: &HandoffDocument) -> String {
    let mut parts = Vec::new();
    match &d.outcome {
        Outcome::Reads { input, .. } | Outcome::ReadBefore { input, .. } => {
            parts.push(given(input));
        }
        Outcome::NoReadingChosen { readings } => {
            let names: Vec<String> = readings.iter().map(reading).collect();
            parts.push(names.join(" or "));
        }
        Outcome::CannotRead { why } => parts.push(cannot_read(*why).into()),
        Outcome::SetAside | Outcome::Undecided => {}
    }
    match (d.decision, d.decided_by) {
        (Some(TagDecision::Both), _) => parts.push("tagged both kept and set aside".into()),
        (Some(_), Some(DecidedBy::Hand)) => parts.push("decided by hand".into()),
        (Some(_), Some(DecidedBy::Sort { .. })) => parts.push("decided by the thresholds".into()),
        (None, Some(DecidedBy::Named)) => parts.push("named, with no decision".into()),
        _ => {}
    }
    // Named, it is read whatever the model answered: nothing waits for a decision.
    let waits = d.decision.is_none() && d.decided_by.is_none();
    match &d.asked {
        Some(AskedOf::Answer { value, .. }) => parts.push(answered(value, waits)),
        Some(AskedOf::Decision { said, .. }) => parts.push(answered(&said.words(""), waits)),
        Some(AskedOf::Failed { .. }) => parts.push("the question could not be answered".into()),
        Some(AskedOf::Waiting { .. }) => parts.push("the question is not answered yet".into()),
        None if waits => parts.push("not asked".into()),
        None => {}
    }
    if d.changed {
        parts.push("its text or file changed since this answer".into());
    }
    parts.join("; ")
}

fn answered(value: &str, waits: bool) -> String {
    let waits = if waits {
        ", waiting for your decision"
    } else {
        ""
    };
    format!("the model answered {value}{waits}")
}

fn given(input: &HandoffInput) -> String {
    let from = match &input.from {
        InputFrom::File => "its own file".to_string(),
        from => format!("the text of {}", reading(from)),
    };
    if input.missing.is_empty() {
        from
    } else {
        let pages: Vec<String> = input.missing.iter().map(u32::to_string).collect();
        format!("{from}, pages or parts not read: {}", pages.join(", "))
    }
}

fn reading(from: &InputFrom) -> String {
    match from {
        InputFrom::Reading {
            job_id,
            job_name,
            model,
            ..
        } => {
            // An imported transcript was read by no model.
            let by = if model.is_empty() { "imported" } else { model };
            format!("“{job_name}” ({by}, job {})", short(job_id))
        }
        InputFrom::File => "its own file".into(),
    }
}

fn cannot_read(why: CannotReadWhy) -> &'static str {
    match why {
        CannotReadWhy::NoText => "nothing was read of it into text yet",
        CannotReadWhy::OtherKind => "a file of a kind this pipeline does not read",
        CannotReadWhy::FileMissing => "its file is no longer there",
        CannotReadWhy::FileChanged => "its file is no longer the one that was added",
        CannotReadWhy::TooLong => "too long for the model",
    }
}

fn compared(since: &SinceEarlier, out: Out) {
    out.note(format!(
        "Since the selection of {} (job {} “{}”): {} added, {} changed, {} unchanged, {} \
         given then and never read, {} no longer in it.",
        since.approved_at.utc_date(),
        short(since.job_id),
        since.job_name,
        since.added.len(),
        since.changed.len(),
        since.unchanged.len(),
        since.unread.len(),
        since.removed.len()
    ));
    for gone in &since.removed {
        let why = match gone.why {
            RemovedWhy::SetAside => "set aside since",
            RemovedWhy::Undecided => "undecided now",
            RemovedWhy::NotReadable => "cannot be read as asked now",
            RemovedWhy::Gone => "no longer among these documents",
        };
        out.note(format!("  {}: {why}", gone.title));
    }
    if since.pipeline_changed {
        out.note(
            "  The pipeline asks otherwise than it did then: what it read before that is given \
             again.",
        );
    }
}

/// What keeps a selection from going on, in a sentence.
pub fn blocker(shell: &Shell, blocker: &HandoffBlocker) -> String {
    match blocker {
        HandoffBlocker::Nothing => {
            "Nothing to read: no document kept here has something new to give this pipeline.".into()
        }
        HandoffBlocker::Model(missing) => {
            let model = model_name(shell, &missing.provider, &missing.model);
            let provider = provider_names(&shell.engine, std::slice::from_ref(&missing.provider));
            match missing.why {
                CannotRun::KeyMissing => {
                    format!("{model} cannot run now: no API key is saved for {provider}.")
                }
                CannotRun::NotDownloaded => {
                    format!("{model} cannot run now: it is not downloaded.")
                }
                CannotRun::Unavailable => format!("{model} cannot run here now."),
            }
        }
        HandoffBlocker::KeptHere { project, provider } => format!(
            "“{project}” is kept on this computer, and this pipeline would send its documents to \
             {provider}."
        ),
        HandoffBlocker::NoFolder => {
            "Its results have no folder to go beside: say where with --out.".into()
        }
    }
}

/// A model by the name the catalogue gives it.
pub fn model_name(shell: &Shell, provider: &ProviderId, model: &str) -> String {
    shell
        .engine
        .catalog()
        .model(provider, model)
        .map_or_else(|| model.to_string(), |m| m.name.clone())
}
