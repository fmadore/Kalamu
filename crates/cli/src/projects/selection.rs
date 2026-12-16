//! A project's documents chosen together, as the *Projects* page chooses them: compared with
//! another model from the one job their texts were read by (`selection_comparison`, then the
//! comparison `kalamu-cli compare with` makes); and the review list's pages drawn at random
//! (`set_review_sample`), for `kalamu-cli sample review`. Whether a selection can be compared is
//! the project's to say ([`kalamu_projects::Projects::selection_comparison`]); the comparison is
//! the engine's, refused for a project kept on this computer.

use clap::Args;
use kalamu_core::SampleCounts;
use kalamu_engine::CompareDocuments;
use kalamu_projects::{QueueSelection, SelectionComparison};
use serde_json::json;

use super::search::wait;
use super::{Ctx, find};
use crate::compare::{self, Go};
use crate::exit::{CliError, Code};
use crate::headless::projects::NotRead;
use crate::output::{Out, short};
use crate::shell::Shell;

/// What `projects compare` takes.
#[derive(Args)]
pub struct CompareArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The documents, by title or file name (any case) or the first characters of their ids.
    #[arg(required = true, value_name = "DOCUMENT")]
    documents: Vec<String>,
    /// Compare them with this model, as `models` lists it; without it, only say
    /// whether they can be compared, and from which job.
    #[arg(long)]
    model: Option<String>,
    /// Another prompt than the earlier job's, as `prompts` lists them: its id or name, or the
    /// end of a ready-made one's id.
    #[arg(long, requires = "model")]
    prompt: Option<String>,
    /// How much the model thinks, among the levels `models` lists for it; otherwise the level
    /// `models --task` stars for the job's task, whatever level the earlier job used.
    #[arg(long, value_name = "LEVEL", requires = "model")]
    reasoning: Option<String>,
    #[command(flatten)]
    go: Go,
}

/// Whether the chosen documents of a project can be compared with another model from the one
/// job their texts were read by; with a model, the comparison made on them, started and
/// followed, as the app's selection bar makes it.
pub fn compare(ctx: &Ctx, asked: CompareArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &asked.project)?;
    let documents = find::documents(&view, &asked.documents)?;
    let found = ctx
        .projects
        .selection_comparison(view.project.id, &documents)
        .map_err(find::refused)?;
    let SelectionComparison::OneJob { job_id, sources } = &found else {
        let why = why_not(&found);
        if asked.model.is_some() {
            return Err(CliError::Usage(why));
        }
        out.say(
            &why,
            json!({ "event": "selection_comparison", "project": view.project.id, "comparison": found }),
        );
        return Ok(Code::Done);
    };
    let earlier = ctx.shell.engine.job(*job_id)?;
    let Some(model) = asked.model else {
        out.say(
            format!(
                "These {} document(s) can be compared from job {} “{}”, on {} of its files: add \
                 --model.",
                documents.len(),
                short(earlier.id),
                earlier.name,
                sources.len()
            ),
            json!({ "event": "selection_comparison", "project": view.project.id, "comparison": found }),
        );
        return Ok(Code::Done);
    };
    let choice = compare::Choice {
        model,
        prompt: asked.prompt,
        reasoning: asked.reasoning,
    };
    let documents = CompareDocuments::Chosen {
        sources: sources.clone(),
    };
    let request = compare::request(
        ctx.shell,
        &earlier,
        &choice,
        documents,
        asked.go.name.as_deref(),
        out,
    )?;
    wait(compare::make(ctx.shell, &earlier, request, &asked.go, out))
}

/// Why a selection cannot be compared at once, as the selection bar says it.
fn why_not(found: &SelectionComparison) -> String {
    match found {
        SelectionComparison::OneJob { .. } => String::new(),
        SelectionComparison::SeveralJobs => "The texts of these documents were read by different \
                                             jobs: choose documents read by one job."
            .into(),
        SelectionComparison::Undecided { titles } => format!(
            "{} {} read more than once, with no reading preferred: choose one with `kalamu-cli \
             projects prefer` first.",
            titles.join(", "),
            if titles.len() == 1 { "was" } else { "were" }
        ),
        SelectionComparison::NoText { titles } => format!(
            "Nothing has been read into text from {} yet.",
            if titles.is_empty() {
                "these documents".to_string()
            } else {
                titles.join(", ")
            }
        ),
    }
}

/// What `sample review` takes.
#[derive(Args)]
pub struct DrawArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// How many pages to draw (1 to 1,000).
    #[arg(long, required_unless_present = "remove", conflicts_with = "remove")]
    size: Option<u32>,
    /// The seed of a sample, read in a manifest or an article, to draw the same pages again; a
    /// new one otherwise.
    #[arg(long, requires = "size")]
    seed: Option<u32>,
    /// Only this collection's documents.
    #[arg(long, conflicts_with = "documents")]
    collection: Option<String>,
    /// Only this document, by title or file name (any case) or the first characters of its id;
    /// repeated for several.
    #[arg(long = "document", value_name = "DOCUMENT")]
    documents: Vec<String>,
    /// Remove the sample drawn over these documents.
    #[arg(long)]
    remove: bool,
}

/// The review list's pages drawn at random over the documents chosen, as its *Draw at random*
/// draws them, or the sample removed; then the sample as the list now counts it.
pub fn draw(shell: &Shell, asked: DrawArgs, out: Out) -> Result<Code, CliError> {
    let ctx = Ctx::new(shell);
    let view = find::view(&ctx, &asked.project)?;
    let selection = match (asked.collection, asked.documents.is_empty()) {
        (Some(c), _) => QueueSelection::Collection {
            id: find::collection(&view, &c)?,
        },
        (None, false) => QueueSelection::Documents {
            ids: find::documents(&view, &asked.documents)?,
        },
        (None, true) => QueueSelection::Project,
    };
    let project = view.project.id;
    let Some(size) = asked.size.filter(|_| !asked.remove) else {
        ctx.projects
            .clear_sample(project, &selection)
            .map_err(find::refused)?;
        out.say(
            "The sample was removed.",
            json!({ "event": "review_sample_removed", "project": project, "scope": selection.key() }),
        );
        return Ok(Code::Done);
    };
    let spec = ctx
        .projects
        .draw_sample(project, &selection, size, asked.seed)
        .map_err(find::refused)?;
    let (_, queue) =
        crate::headless::projects::review_queue(&ctx.projects, &shell.engine, project, &selection)
            .map_err(not_read)?;
    let counts: Option<SampleCounts> = queue.sample;
    let drawn = counts.map_or(0, |c| c.drawn);
    let candidates = counts.map_or(0, |c| c.candidates);
    if candidates == 0 {
        out.note("No page here is read and free of flags, so there is nothing to draw.");
    }
    out.say(
        format!(
            "Drew {drawn} of the {candidates} page(s) nothing flags, with seed {}: the same seed \
             draws the same pages from the same documents.",
            spec.seed
        ),
        json!({
            "event": "review_sample",
            "project": project,
            "scope": selection.key(),
            "sample": spec,
            "drawn": drawn,
            "candidates": candidates,
        }),
    );
    Ok(Code::Done)
}

fn not_read(e: NotRead) -> CliError {
    match e {
        NotRead::Project(e) => find::refused(e),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => CliError::Other(e.to_string()),
    }
}
