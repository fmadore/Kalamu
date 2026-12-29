//! `projects matrix`, `projects export matrix` and `projects export evidence`: a project's
//! documents side by side, one row each, with what its analyses answered of them in columns
//! (#675). By the code of the app's *Comparison table* (`kalamu_shell::matrix`): the same
//! documents, the same reading of each, the same states and the same files. What is stored is
//! read; no model is called and nothing is kept.

mod named;
mod said;

use std::path::Path;

use clap::{Args, ValueEnum};
use kalamu_core::{CollectionId, DocumentId, ProjectId};
use kalamu_projects::{AnswerMatrix, MatrixDecision, MatrixOrder, MatrixState};
use kalamu_prompts::Pipeline;
use kalamu_shell::exports::Asked;

use super::Ctx;
use super::files::{not_read, table};
use crate::exit::{CliError, Code};
use crate::output::Out;

/// Which documents, analyses and columns a comparison table holds, and which of its rows.
#[derive(Args)]
pub struct MatrixArgs {
    /// Only this collection's documents.
    #[arg(long)]
    collection: Option<String>,
    /// Only the documents that carry this tag.
    #[arg(long)]
    tag: Option<String>,
    /// The documents decided so; otherwise those kept, or all of them where none is.
    #[arg(long, value_enum, value_name = "DECISION")]
    decision: Option<DecidedAs>,
    /// An analysis to show, by its name (any case) or the first characters of its id as
    /// `projects matrix` lists them; repeated to set several side by side. The one that read the
    /// most of these documents otherwise.
    #[arg(long = "analysis", value_name = "ANALYSIS")]
    analyses: Vec<String>,
    /// The reading that stands where a document was read several times and none is preferred, by
    /// the first characters of its id as `projects matrix` lists them; repeated, the first of
    /// them that read the document. `projects prefer` chooses for one document.
    #[arg(long = "reading", value_name = "READING")]
    stands: Vec<String>,
    /// Only this column, by its label or its key (any case); repeated for several.
    #[arg(long = "column", value_name = "COLUMN")]
    columns: Vec<String>,
    /// Every column but this one, by its label or its key (any case); repeated for several.
    #[arg(
        long = "without-column",
        value_name = "COLUMN",
        conflicts_with = "columns"
    )]
    without: Vec<String>,
    /// Only the documents where each of these words is found, in what they are or in the columns
    /// shown; accents and capitals are set aside.
    #[arg(long)]
    words: Option<String>,
    /// Only the documents in this state; repeated for those in any of several.
    #[arg(long = "state", value_enum, value_name = "STATE")]
    states: Vec<State>,
    /// Only the documents with this answer: COLUMN=VALUE, or COLUMN/FIELD=VALUE for what one
    /// answer says in a column that quotes its text; nothing after the = for those left without
    /// an answer. Repeated, all of them, and of one column in one same answer.
    #[arg(long = "answer", value_name = "COLUMN=VALUE")]
    answers: Vec<String>,
    /// The order of the documents.
    #[arg(long, value_enum, default_value = "title")]
    order: Order,
}

/// The decision documents are chosen by.
#[derive(Clone, Copy, ValueEnum)]
enum DecidedAs {
    /// Kept.
    Kept,
    /// Set aside.
    SetAside,
    /// With no decision, or two that contradict each other.
    Undecided,
    /// All of them, whatever was decided.
    All,
}

impl From<DecidedAs> for MatrixDecision {
    fn from(d: DecidedAs) -> Self {
        match d {
            DecidedAs::Kept => Self::Kept,
            DecidedAs::SetAside => Self::SetAside,
            DecidedAs::Undecided => Self::Undecided,
            DecidedAs::All => Self::All,
        }
    }
}

/// What a document is looked for by, of its readings by the analyses shown.
#[derive(Clone, Copy, ValueEnum)]
enum State {
    /// A reading stands.
    Read,
    /// Read several times, and no reading is chosen.
    ToChoose,
    /// Given to a job that has not read it yet.
    Waiting,
    /// Given to a job that could not read it.
    Failed,
    /// No such analysis was given it.
    NotRead,
    /// Read from a text that lacks pages, or not to its end.
    Incomplete,
    /// Its text or its file has changed since it was read.
    Changed,
    /// Read under an earlier version of the prompt.
    EarlierVersion,
    /// Not marked as reviewed.
    ToReview,
    /// Marked as reviewed.
    Reviewed,
}

impl From<State> for MatrixState {
    fn from(s: State) -> Self {
        match s {
            State::Read => Self::Read,
            State::ToChoose => Self::ToChoose,
            State::Waiting => Self::Waiting,
            State::Failed => Self::Failed,
            State::NotRead => Self::NotRead,
            State::Incomplete => Self::Incomplete,
            State::Changed => Self::Changed,
            State::EarlierVersion => Self::EarlierVersion,
            State::ToReview => Self::ToReview,
            State::Reviewed => Self::Reviewed,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum Order {
    /// By title.
    Title,
    /// By the first author's family name, then the year.
    Author,
    /// The oldest first.
    Year,
}

impl From<Order> for MatrixOrder {
    fn from(o: Order) -> Self {
        match o {
            Order::Title => Self::Title,
            Order::Author => Self::Author,
            Order::Year => Self::Year,
        }
    }
}

/// The table asked for, as the app reads it.
fn read(ctx: &Ctx, project: &str, asked: MatrixArgs) -> Result<AnswerMatrix, CliError> {
    let shell = ctx.shell;
    let words = kalamu_shell::decided::words_for_setting(&shell.settings.language);
    let ask = named::ask(ctx, project, asked, &words)?;
    kalamu_shell::matrix::read(
        &shell.engine,
        &ctx.projects,
        &shell.pipelines.list(),
        &words,
        &ask,
    )
    .map_err(not_read)
}

/// Runs `kalamu-cli projects matrix`: what is compared, then a line for each document, with its
/// answers when they are asked for.
pub fn show(
    ctx: &Ctx,
    project: &str,
    asked: MatrixArgs,
    answers: bool,
    out: Out,
) -> Result<Code, CliError> {
    let matrix = read(ctx, project, asked)?;
    said::matrix(ctx.shell, matrix, answers, out);
    Ok(Code::Done)
}

/// Runs `kalamu-cli projects export matrix`: the comparison, or the documents shown through the
/// columns of a saved export profile.
pub fn export(
    ctx: &Ctx,
    project: &str,
    file: &Path,
    asked: MatrixArgs,
    profile: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let profile = profile
        .map(|named| super::profiles::named(ctx.shell, named))
        .transpose()?;
    let matrix = read(ctx, project, asked)?;
    let Some(profile) = profile else {
        return table(ctx, file, Asked::Workbook, &matrix.comparison(), out);
    };
    let store = ctx.shell.store.clone();
    let dictionary = kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store);
    let (json, rows) = kalamu_shell::projects::profiled(
        &ctx.projects,
        &dictionary,
        matrix.project.id,
        &matrix,
        &profile,
    )
    .map_err(not_read)?;
    table(ctx, file, Asked::Json(json), &rows, out)
}

/// Runs `kalamu-cli projects export evidence`: the answers that quote the text, a row for each
/// passage.
pub fn export_evidence(
    ctx: &Ctx,
    project: &str,
    file: &Path,
    asked: MatrixArgs,
    out: Out,
) -> Result<Code, CliError> {
    let matrix = read(ctx, project, asked)?;
    if !matrix.cites() {
        return Err(CliError::Usage(
            "no column shown quotes the text it was answered from: there is no evidence to \
             write. `projects matrix` lists the analyses and their columns"
                .into(),
        ));
    }
    table(ctx, file, Asked::Workbook, &matrix.evidence(), out)
}

/// The documents that `pipeline`'s analysis lacks, for `projects continue --lacking`.
pub fn lacking(
    ctx: &Ctx,
    of: (ProjectId, Option<CollectionId>),
    pipeline: &Pipeline,
    outdated: bool,
) -> Result<Vec<DocumentId>, CliError> {
    let shell = ctx.shell;
    let words = kalamu_shell::decided::words_for_setting(&shell.settings.language);
    kalamu_shell::matrix::lacking(&shell.engine, &ctx.projects, &words, of, pipeline, outdated)
        .map_err(not_read)
}
