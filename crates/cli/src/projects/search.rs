//! `kalamu-cli projects search`, `prepare-search` and `rebuild-search-index`: a project's text,
//! as the review shows it corrected, searched with the filters of the *Search* tab, by the same
//! code (`kalamu_search`, opened through `crates/shell/src/search.rs` as the app opens it). Nothing is
//! sent: the index is a file of its own in the data folder, brought up to date with the job
//! database before each search, and emptied without losing anything.

use std::future::Future;
use std::sync::Arc;

use clap::{Args, ValueEnum};
use kalamu_core::VectorIndex;
use kalamu_search::{MatchMode, ResultPolicy, ReviewFilter, Search, SearchError, SearchRequest};
use serde_json::json;

use super::{Ctx, find};
use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::{Out, short};
use crate::shell::Shell;

/// What `projects search` takes: the words, and the filters the *Search* tab offers.
#[derive(Args)]
pub struct SearchArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The words looked for; `OR` between two words or phrases makes them alternatives.
    #[arg(required = true, value_name = "WORDS")]
    words: Vec<String>,
    /// How the words are found: as one phrase, every word anywhere in a page, or words near
    /// each other.
    #[arg(long, value_enum, default_value_t = Mode::Phrase)]
    mode: Mode,
    /// With --mode near, how many words may stand between the first word found and the last.
    #[arg(long, default_value_t = 10)]
    near: u32,
    #[command(flatten)]
    filters: Filters,
    /// Also search what models wrote about the documents: analyses' answers and reasons, tables
    /// of contents.
    #[arg(long)]
    generated: bool,
}

/// The filters a word search and a search by meaning share.
#[derive(Args)]
pub struct Filters {
    /// Only this collection's documents.
    #[arg(long, conflicts_with = "tag")]
    collection: Option<String>,
    /// Only the documents with this tag.
    #[arg(long)]
    tag: Option<String>,
    /// Only the results of this task (text_extraction, audio_transcription, analysis…).
    #[arg(long)]
    task: Option<String>,
    /// Only pages reviewed, or only pages not reviewed.
    #[arg(long, value_enum, default_value_t = Review::Any)]
    review: Review,
    /// Every result of each document, not only the preferred one where you chose one.
    #[arg(long)]
    all_results: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    Phrase,
    AllWords,
    Near,
}

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Review {
    Any,
    Reviewed,
    NotReviewed,
}

impl From<Review> for ReviewFilter {
    fn from(asked: Review) -> Self {
        match asked {
            Review::Any => Self::Any,
            Review::Reviewed => Self::Reviewed,
            Review::NotReviewed => Self::NotReviewed,
        }
    }
}

/// A project's tag by its name, in any case.
pub(super) fn tag(view: &kalamu_projects::ProjectView, asked: &str) -> Result<String, CliError> {
    let wanted = asked.trim().to_lowercase();
    view.tags
        .iter()
        .find(|t| t.name.to_lowercase() == wanted)
        .map(|t| t.name.clone())
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "no tag “{asked}” in “{}”: `kalamu-cli projects show` lists them",
                view.project.name
            ))
        })
}

/// The filters read against the project: its collection, the task named.
pub(super) struct Filtered {
    pub collection: Option<kalamu_core::CollectionId>,
    pub tag: Option<String>,
    pub task: Option<kalamu_core::Task>,
    pub review: ReviewFilter,
    pub results: ResultPolicy,
}

impl Filters {
    pub(super) fn read(self, view: &kalamu_projects::ProjectView) -> Result<Filtered, CliError> {
        Ok(Filtered {
            collection: self
                .collection
                .map(|c| find::collection(view, &c))
                .transpose()?,
            tag: self.tag.map(|t| tag(view, &t)).transpose()?,
            task: self.task.as_deref().map(choose::task).transpose()?,
            review: self.review.into(),
            results: if self.all_results {
                ResultPolicy::All
            } else {
                ResultPolicy::Preferred
            },
        })
    }
}

/// The project search, and the search by meaning's vectors, opened as the app opens them at
/// launch; passages of jobs deleted since are forgotten first, as the app does then.
pub(super) struct Opened {
    pub search: Arc<Search>,
    pub vectors: Arc<dyn VectorIndex>,
}

pub(crate) fn open_search(shell: &Shell) -> Result<Arc<Search>, CliError> {
    if let Some(search) = &shell.search {
        return Ok(search.clone());
    }
    Ok(open(shell)?.search)
}

pub(super) fn open(shell: &Shell) -> Result<Opened, CliError> {
    let index = kalamu_shell::search::index(&shell.data)?;
    let vectors = kalamu_shell::search::vectors(&shell.data)?;
    let search = kalamu_shell::search::search(&shell.store, index, vectors.clone());
    if let Err(e) = search.prune() {
        tracing::warn!(error = %e, "search index not pruned");
    }
    Ok(Opened { search, vectors })
}

/// A search's refusal as the command line says it.
pub(super) fn refused(e: SearchError) -> CliError {
    match e {
        SearchError::NotFound => CliError::NotFound(e.to_string()),
        SearchError::Undecided => {
            CliError::Usage(format!("{e}, with `kalamu-cli projects prefer`"))
        }
        SearchError::TooShort
        | SearchError::NoWord
        | SearchError::Date(_)
        | SearchError::PassageGone
        | SearchError::PassageShort { .. } => CliError::Usage(e.to_string()),
        _ => CliError::Other(e.to_string()),
    }
}

/// Waits for the engine's asynchronous work from the projects' synchronous dispatch, on the
/// program's runtime (several threads, as `#[tokio::main]` and the tests make it). Preserves an
/// active IPC session across the nested `block_on`.
pub(super) fn wait<F: Future>(work: F) -> F::Output {
    let sess = crate::session::current();
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            match sess {
                Some(s) => crate::session::scope(s, work).await,
                None => work.await,
            }
        })
    })
}

/// Searches a project's text and lists every match, document by document.
pub fn search(ctx: &Ctx, args: SearchArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let filters = args.filters.read(&view)?;
    let request = SearchRequest {
        query: args.words.join(" "),
        mode: match args.mode {
            Mode::Phrase => MatchMode::Phrase,
            Mode::AllWords => MatchMode::AllWords,
            Mode::Near => MatchMode::Near,
        },
        near: args.near,
        collection: filters.collection,
        tag: filters.tag,
        task: filters.task,
        review: filters.review,
        results: filters.results,
        generated: args.generated,
    };
    let search = open_search(ctx.shell)?;
    let mut found = search
        .search(view.project.id, &request, &|| false, &|_, _| {})
        .map_err(refused)?;
    kalamu_shell::search::mark_stale(&ctx.shell.engine, &mut found);
    for document in &found.documents {
        out.note(format!(
            "{} ({})",
            document.title,
            short(document.document_id)
        ));
        for result in &document.results {
            let file = super::file_told_apart(
                &result.file_name,
                (result.job_id, result.setup_id, result.source_id),
                document
                    .results
                    .iter()
                    .map(|r| (r.job_id, r.setup_id, r.source_id)),
            );
            let mut about = vec![result.task.as_str().to_string()];
            if result.preferred {
                about.push("preferred".into());
            }
            if result.stale {
                about.push("text corrected since".into());
            }
            out.note(format!(
                "  {} › {}{file} [{}]",
                result.job_name,
                result.setup_label,
                about.join(", ")
            ));
            for hit in &result.hits {
                let place = match (&hit.field, hit.piece.label()) {
                    (Some(field), _) => field.label.clone(),
                    (None, label) if label.is_empty() => format!("piece {}", hit.index + 1),
                    (None, label) => label,
                };
                out.note(format!(
                    "    {place}: …{}[{}]{}…",
                    hit.before, hit.words, hit.after
                ));
            }
        }
        out.say(
            "",
            json!({ "event": "search_document", "document": document }),
        );
    }
    let more = if found.listed < found.matches {
        format!(" ({} listed)", found.listed)
    } else {
        String::new()
    };
    let cov = &found.coverage;
    let mut lines = vec![format!(
        "{} match(es) in {} document(s){more}; {} of {} document(s) searched",
        found.matches, found.documents_matched, cov.searched, cov.documents
    )];
    if cov.unread > 0 {
        lines.push(format!("{} document(s) with nothing read yet", cov.unread));
    }
    if cov.pieces_unread > 0 {
        lines.push(format!(
            "{} piece(s) not read (still to do, or failed)",
            cov.pieces_unread
        ));
    }
    if !found.ignored.is_empty() {
        lines.push(format!("too short, left out: {}", found.ignored.join(", ")));
    }
    out.say(
        lines.join("; "),
        json!({
            "event": "search_done",
            "matches": found.matches,
            "documents_matched": found.documents_matched,
            "listed": found.listed,
            "terms": found.terms,
            "ignored": found.ignored,
            "coverage": found.coverage,
        }),
    );
    Ok(Code::Done)
}

/// Prepares the text of every result of a project ahead of its first search.
pub fn prepare(ctx: &Ctx, project: &str, out: Out) -> Result<Code, CliError> {
    let project = find::project(ctx, project)?;
    let search = open_search(ctx.shell)?;
    let prepared = search
        .prepare(project.id, &|| false, &|_, _| {})
        .map_err(refused)?;
    out.say(
        format!(
            "“{}” is ready to search: {prepared} piece(s) prepared now",
            project.name
        ),
        json!({ "event": "search_prepared", "project": project.id, "pieces": prepared }),
    );
    Ok(Code::Done)
}

/// Empties the search index; the next search makes again what it needs from the results.
pub fn rebuild(ctx: &Ctx, out: Out) -> Result<Code, CliError> {
    open_search(ctx.shell)?.rebuild().map_err(refused)?;
    out.say(
        "The search index is emptied: the next search makes again what it needs",
        json!({ "event": "search_index_rebuilt" }),
    );
    Ok(Code::Done)
}
