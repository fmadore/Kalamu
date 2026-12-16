//! `kalamu-cli projects`: the app's projects, organised from the command line by the same code
//! as the *Projects* page (`kalamu_projects`, and `headless/projects.rs` for what the app's
//! commands do around each call): listed, made, renamed, archived, kept on this computer and
//! deleted; their documents added, renamed, merged and deleted; jobs tied to them; collections,
//! tags, memos; a project saved as one file and opened; its descriptions, answers and review
//! list exported. Organising never calls a model; the search, the search by meaning and the
//! themes (`search`, `meaning`, `themes`) send only what the researcher agreed to send.

pub(crate) mod chosen;
mod descriptions;
mod dictionary;
mod files;
mod find;
mod meaning;
mod organise;
pub(crate) mod profiles;
mod pseudonyms;
mod screen;
pub(crate) mod qda;
mod search;
pub(crate) mod selection;
pub(crate) mod themes;
mod ties;

use std::path::PathBuf;
use std::sync::Arc;

use clap::{Args, Subcommand};
use kalamu_core::ProjectArchive;
use kalamu_projects::Projects;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

pub(crate) use find::{project as find_project, refused};

/// What `kalamu-cli projects` takes: an action, or none to list the projects.
#[derive(Args)]
pub struct ProjectsArgs {
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// List the projects, newest first; archived ones only with --archived.
    List {
        /// List the archived projects too.
        #[arg(long)]
        archived: bool,
    },
    /// Show a project: its collections, tags, documents and the jobs that read them.
    Show {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Make a project.
    New {
        /// Its name.
        name: String,
        /// A line saying what it holds.
        #[arg(long, default_value = "")]
        description: String,
    },
    /// Rename a project or change its description.
    Update {
        project: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
    },
    /// Put a project away, out of the list; nothing in it changes.
    Archive { project: String },
    /// Bring an archived project back to the list.
    Restore { project: String },
    /// Keep a project on this computer: its documents are then read only by engines on this
    /// computer, and work that would send them elsewhere is refused.
    Keep { project: String },
    /// Lift the lock that keeps a project on this computer.
    LiftLock { project: String },
    /// Delete a project and how it organised its documents; the jobs, their results and your
    /// files stay. Originals Kalamu copied in when it was opened from a file are removed.
    Delete { project: String },
    /// Add files to a project as documents.
    Add {
        project: String,
        #[arg(required = true, value_name = "FILE")]
        files: Vec<PathBuf>,
        /// Put them in this collection too.
        #[arg(long)]
        collection: Option<String>,
    },
    /// Show one document: its description, collections and every result read from it.
    Document {
        project: String,
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
    },
    /// Give a document another title.
    RenameDocument {
        project: String,
        document: String,
        title: String,
    },
    /// Take documents out of a project; their jobs, results and files stay.
    DeleteDocuments {
        project: String,
        #[arg(required = true)]
        documents: Vec<String>,
    },
    /// Merge a document into another, its results and ties with it.
    MergeDocuments {
        project: String,
        from: String,
        into: String,
    },
    /// Choose the result a document is read through for a task, or none.
    Prefer {
        project: String,
        document: String,
        /// The task (text_extraction, analysis…).
        #[arg(long)]
        task: String,
        /// The job whose result is preferred.
        #[arg(long, required_unless_present = "none", conflicts_with = "none")]
        job: Option<String>,
        /// The job's set-up, by label or id, when it ran several.
        #[arg(long, requires = "job")]
        setup: Option<String>,
        /// Prefer no result: the document is read through all of them again.
        #[arg(long)]
        none: bool,
    },
    /// Tie an existing job's files to a project's documents, as *Add to project* proposes;
    /// with --plan, only show what would be tied.
    Attach {
        project: String,
        job: String,
        /// Show the proposal and tie nothing.
        #[arg(long)]
        plan: bool,
        /// FILE=DOCUMENT, FILE=new or FILE=skip for one of the job's files (by file name or
        /// source id), repeated; the others follow the proposal.
        #[arg(long = "choose", value_name = "FILE=DOCUMENT")]
        choices: Vec<String>,
        /// Put the new documents in this collection.
        #[arg(long)]
        collection: Option<String>,
    },
    /// Tie jobs to a project, each file to the document it is, or a new one, all or none.
    Link {
        project: String,
        #[arg(required = true)]
        jobs: Vec<String>,
        /// Put the new documents in this collection.
        #[arg(long)]
        collection: Option<String>,
    },
    /// Untie a job from a document; the job and its results stay.
    Detach {
        project: String,
        document: String,
        job: String,
        /// The job's file, when several of its files are tied to the document.
        #[arg(long)]
        file: Option<String>,
    },
    /// List a project's collections, or make, rename or delete one, or put documents in it.
    Collections {
        project: String,
        #[command(subcommand)]
        action: Option<CollectionAction>,
    },
    /// Tag documents.
    Tag {
        project: String,
        tag: String,
        #[arg(required = true)]
        documents: Vec<String>,
    },
    /// Take a tag off documents.
    Untag {
        project: String,
        tag: String,
        #[arg(required = true)]
        documents: Vec<String>,
    },
    /// Rename a tag on every document of a project.
    RenameTag {
        project: String,
        from: String,
        to: String,
    },
    /// Save a project as one file, to open on another computer; with --plan, only say what it
    /// would hold.
    Save {
        project: String,
        /// The file to write (.kalamu).
        file: PathBuf,
        /// Put the original files in it too.
        #[arg(long)]
        with_originals: bool,
        #[arg(long)]
        plan: bool,
    },
    /// Open a project file as a new project; with --check, only check it.
    Open {
        file: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Look in a folder for a project's original files that are not where they were; with
    /// --relink, point its documents and jobs at the files found.
    FindOriginals {
        project: String,
        folder: PathBuf,
        #[arg(long)]
        relink: bool,
    },
    /// List a project's memos, or write, delete or export them.
    Memos {
        project: String,
        #[command(subcommand)]
        action: Option<MemoAction>,
    },
    /// Write a project's descriptions, an analysis's answers, its review list or the whole
    /// project for QDA software to files.
    Export {
        #[command(subcommand)]
        what: ExportAction,
    },
    /// Search a project's text, as the review shows it corrected; nothing is sent.
    Search(Box<search::SearchArgs>),
    /// Prepare a project's text for searching ahead of its first search.
    PrepareSearch { project: String },
    /// Empty the search index; the next search makes again what it needs.
    RebuildSearchIndex,
    /// The project's search by meaning: its model and what preparing would cost; or a model
    /// chosen, the text prepared, a question asked, a document's neighbours, vectors removed.
    Meaning {
        project: String,
        #[command(subcommand)]
        action: Option<meaning::MeaningAction>,
    },
    /// The project's themes across its interviews; or the matrix or its quotations written, a
    /// theme synthesised, the next interview's brief.
    Themes {
        project: String,
        #[command(subcommand)]
        action: Option<themes::ThemesAction>,
    },
    /// Whether documents chosen together can be compared with another model, from the one job
    /// that read them; with --model, the comparison made on them and followed.
    Compare(Box<selection::CompareArgs>),
    /// Show a document's description, or the one its project's documents share; with --set or
    /// --clear, write its parts.
    Describe(Box<descriptions::DescribeArgs>),
    /// Fill documents' descriptions from a bibliography file: read it first, nothing written;
    /// then fill, and take back.
    References {
        project: String,
        #[command(subcommand)]
        action: descriptions::ReferencesAction,
    },
    /// The project's dictionary: the names its analyses listed, field by field; or rows
    /// merged, split, renamed, reviewed, kept apart; a model's proposals; the dictionary
    /// written as files.
    Dictionary {
        project: String,
        #[command(subcommand)]
        action: Option<dictionary::DictionaryAction>,
    },
    /// The replacements set in the project's dictionary; or one set, a document's
    /// pseudonymised copy shown or written, names in it left as written, the replacement table.
    Pseudonyms {
        project: String,
        #[command(subcommand)]
        action: Option<pseudonyms::PseudonymsAction>,
    },
    /// Which of the project's documents speak of your question: one analysis of their texts,
    /// each answered relevant, not relevant or unsure, with the passages that show it.
    Screen(Box<screen::ScreenArgs>),
}

#[derive(Subcommand)]
enum CollectionAction {
    /// Make a collection.
    New { name: String },
    /// Rename a collection.
    Rename { collection: String, name: String },
    /// Delete a collection; its documents stay in the project.
    Delete { collection: String },
    /// Put documents in a collection.
    Add {
        collection: String,
        #[arg(required = true)]
        documents: Vec<String>,
    },
    /// Take documents out of a collection; they stay in the project.
    Remove {
        collection: String,
        #[arg(required = true)]
        documents: Vec<String>,
    },
}

#[derive(Subcommand)]
enum MemoAction {
    /// Write a memo on a document or a theme, its text read from a file (- for the standard
    /// input); with --memo, replace that memo's title and text.
    New {
        #[arg(long, default_value = "")]
        title: String,
        #[arg(long, value_name = "FILE")]
        from: PathBuf,
        /// The document it is about.
        #[arg(long, conflicts_with = "theme", required_unless_present_any = ["theme", "memo"])]
        document: Option<String>,
        /// The theme it is about.
        #[arg(long)]
        theme: Option<String>,
        /// The memo to change, by the first characters of its id.
        #[arg(long)]
        memo: Option<String>,
    },
    /// Delete a memo.
    Delete { memo: String },
    /// Write every memo as Markdown.
    Export { file: PathBuf },
}

#[derive(Subcommand)]
enum ExportAction {
    /// The documents' descriptions, as JSON with a workbook and a CSV beside it.
    Descriptions {
        project: String,
        file: PathBuf,
        /// Only this collection's documents.
        #[arg(long)]
        collection: Option<String>,
        /// The columns of a saved export profile, by name or id.
        #[arg(long)]
        profile: Option<String>,
    },
    /// One analysis's answers, a row per document, as a workbook with a CSV beside it.
    Answers {
        project: String,
        /// The analysis job.
        job: String,
        file: PathBuf,
        /// The job's set-up, by label or id, when it ran several.
        #[arg(long)]
        setup: Option<String>,
    },
    /// The review list (what needs you, the sample, what was set aside), as JSON with a
    /// workbook and a CSV beside it.
    Review {
        project: String,
        file: PathBuf,
        /// Only this collection's documents.
        #[arg(long, conflicts_with = "documents")]
        collection: Option<String>,
        /// Only these documents.
        #[arg(long = "document", value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// The whole project for QDA software (NVivo, MAXQDA, ATLAS.ti), as a REFI-QDA .qdpx file.
    Qda { project: String, file: PathBuf },
}

/// What every action reaches: the shell, and the project calls the app's commands make.
pub(crate) struct Ctx<'a> {
    pub shell: &'a Shell,
    pub projects: Projects,
    pub archive: Arc<dyn ProjectArchive>,
}

impl<'a> Ctx<'a> {
    pub fn new(shell: &'a Shell) -> Self {
        Self {
            shell,
            projects: Projects::new(shell.store.clone(), shell.store.clone()),
            archive: shell.store.clone(),
        }
    }
}

/// Runs `kalamu-cli projects`.
pub fn dispatch(shell: &Shell, args: ProjectsArgs, out: Out) -> Result<Code, CliError> {
    let ctx = Ctx::new(shell);
    let c = &ctx;
    match args.action.unwrap_or(Action::List { archived: false }) {
        Action::List { archived } => organise::list(c, archived, out),
        Action::Show { project } => organise::show(c, &project, out),
        Action::New { name, description } => organise::new(c, &name, &description, out),
        Action::Update {
            project,
            name,
            description,
        } => organise::update(c, &project, name, description, out),
        Action::Archive { project } => organise::archive(c, &project, true, out),
        Action::Restore { project } => organise::archive(c, &project, false, out),
        Action::Keep { project } => organise::keep(c, &project, true, out),
        Action::LiftLock { project } => organise::keep(c, &project, false, out),
        Action::Delete { project } => organise::delete(c, &project, out),
        Action::Add {
            project,
            files,
            collection,
        } => organise::add(c, &project, &files, collection.as_deref(), out),
        Action::Document { project, document } => organise::document(c, &project, &document, out),
        Action::RenameDocument {
            project,
            document,
            title,
        } => organise::rename_document(c, &project, &document, &title, out),
        Action::DeleteDocuments { project, documents } => {
            organise::delete_documents(c, &project, &documents, out)
        }
        Action::MergeDocuments {
            project,
            from,
            into,
        } => organise::merge(c, &project, &from, &into, out),
        Action::Prefer {
            project,
            document,
            task,
            job,
            setup,
            none: _,
        } => ties::prefer(
            c,
            &project,
            &document,
            &task,
            job.as_deref(),
            setup.as_deref(),
            out,
        ),
        Action::Attach {
            project,
            job,
            plan,
            choices,
            collection,
        } => ties::attach(
            c,
            &project,
            &job,
            plan,
            &choices,
            collection.as_deref(),
            out,
        ),
        Action::Link {
            project,
            jobs,
            collection,
        } => ties::link(c, &project, &jobs, collection.as_deref(), out),
        Action::Detach {
            project,
            document,
            job,
            file,
        } => ties::detach(c, &project, &document, &job, file.as_deref(), out),
        Action::Collections { project, action } => organise::collections(c, &project, action, out),
        Action::Tag {
            project,
            tag,
            documents,
        } => organise::tag(c, &project, &tag, &documents, true, out),
        Action::Untag {
            project,
            tag,
            documents,
        } => organise::tag(c, &project, &tag, &documents, false, out),
        Action::RenameTag { project, from, to } => {
            organise::rename_tag(c, &project, &from, &to, out)
        }
        Action::Save {
            project,
            file,
            with_originals,
            plan,
        } => files::save(c, &project, &file, with_originals, plan, out),
        Action::Open { file, check } => files::open(c, &file, check, out),
        Action::FindOriginals {
            project,
            folder,
            relink,
        } => files::find_originals(c, &project, &folder, relink, out),
        Action::Memos { project, action } => files::memos(c, &project, action, out),
        Action::Export { what } => files::export(c, what, out),
        Action::Search(asked) => search::search(c, *asked, out),
        Action::PrepareSearch { project } => search::prepare(c, &project, out),
        Action::RebuildSearchIndex => search::rebuild(c, out),
        Action::Meaning { project, action } => meaning::dispatch(c, &project, action, out),
        Action::Themes { project, action } => themes::dispatch(c, &project, action, out),
        Action::Compare(asked) => selection::compare(c, *asked, out),
        Action::Describe(args) => descriptions::describe(c, *args, out),
        Action::References { project, action } => {
            descriptions::references(c, &project, action, out)
        }
        Action::Dictionary { project, action } => dictionary::dispatch(c, &project, action, out),
        Action::Pseudonyms { project, action } => pseudonyms::dispatch(c, &project, action, out),
        Action::Screen(asked) => screen::screen(c, *asked, out),
    }
}
