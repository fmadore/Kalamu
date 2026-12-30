//! What `kalamu-cli projects` is asked: its actions and their arguments, as `--help` words them.
//! `super::dispatch` runs each.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::*;

/// What `kalamu-cli projects` takes: an action, or none to list the projects.
#[derive(Args)]
pub struct ProjectsArgs {
    #[command(subcommand)]
    pub(super) action: Option<Action>,
}

impl ProjectsArgs {
    /// Whether the command may change which projects are kept on this computer, or their names.
    pub fn changes_kept(&self) -> bool {
        matches!(
            self.action,
            Some(
                Action::Update { .. }
                    | Action::Keep { .. }
                    | Action::LiftLock { .. }
                    | Action::Delete { .. }
                    | Action::Open { check: false, .. }
            )
        )
    }

    /// Whether the command may change the list of projects: which there are, their names, and
    /// which are archived or kept on this computer.
    pub fn changes_list(&self) -> bool {
        matches!(self.action, Some(Action::New { .. })) || self.changes_kept()
    }
}

#[derive(Subcommand)]
pub(super) enum Action {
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
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// Its new name.
        #[arg(long)]
        name: Option<String>,
        /// A new line saying what it holds; "" for none.
        #[arg(long)]
        description: Option<String>,
    },
    /// Put a project away, out of the list; nothing in it changes.
    Archive {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Bring an archived project back to the list.
    Restore {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Keep a project on this computer: its documents are then read only by engines on this
    /// computer, and work that would send them elsewhere is refused.
    Keep {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Lift the lock that keeps a project on this computer.
    LiftLock {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Delete a project and how it organised its documents; the jobs, their results and your
    /// files stay. Its own folder in Kalamu's data folder is removed: originals copied in when it
    /// was opened from a file, results written there.
    Delete {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Add files to a project as documents.
    Add {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The files to add, each a document of its own, or folders of them, looked in from then
        /// on for what is new (`projects new-files`).
        #[arg(required_unless_present = "files_from", value_name = "FILE")]
        files: Vec<PathBuf>,
        #[command(flatten)]
        listed: crate::listed::FilesFrom,
        /// Put them in this collection too.
        #[arg(long)]
        collection: Option<String>,
    },
    /// Show one document: its description, collections and every result read from it.
    Document {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
    },
    /// Give a document another title.
    RenameDocument {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// Its new title.
        title: String,
    },
    /// Take documents out of a project; their jobs, results and files stay.
    DeleteDocuments {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The documents, by title or file name (any case) or the first characters of their ids.
        #[arg(required = true, value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// Merge a document into another, its results and ties with it.
    MergeDocuments {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The document merged into the other, which then goes: by title or file name (any
        /// case) or the first characters of its id.
        from: String,
        /// The document that stays, by title or file name (any case) or the first characters of
        /// its id.
        into: String,
    },
    /// Choose the result a document is read through for a task, or none.
    Prefer {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// The task (text_extraction, analysis…).
        #[arg(long)]
        task: String,
        /// The job whose result is preferred, by its id or its first characters as `jobs` lists
        /// them.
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
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The job, by its id or its first characters as `jobs` lists them.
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
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The jobs, each by its id or its first characters as `jobs` lists them.
        #[arg(required = true, value_name = "JOB")]
        jobs: Vec<String>,
        /// Put the jobs' documents in this collection, those the project had already too.
        #[arg(long)]
        collection: Option<String>,
    },
    /// Untie a job from a document; the job and its results stay.
    Detach {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The job's file, by its name as `status` lists it, when several of its files are tied
        /// to the document.
        #[arg(long)]
        file: Option<String>,
    },
    /// List a project's collections, or make, rename or delete one, or put documents in it.
    Collections {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: Option<CollectionAction>,
    },
    /// Tag documents.
    Tag {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The tag to put on them.
        tag: String,
        /// The documents, by title or file name (any case) or the first characters of their ids.
        #[arg(required = true, value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// Take a tag off documents.
    Untag {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The tag to take off.
        tag: String,
        /// The documents, by title or file name (any case) or the first characters of their ids.
        #[arg(required = true, value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// Keep or Set aside documents by hand, as the app's Keep and Set aside buttons do: one
    /// decision tag left on each, in the interface's language; or clear takes it off.
    Decide {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// keep, set-aside or clear.
        decision: Decision,
        /// The documents, by title or file name (any case) or the first characters of their ids.
        #[arg(required = true, value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// Rename a tag on every document of a project.
    RenameTag {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The tag's current name.
        from: String,
        /// Its new name.
        to: String,
    },
    /// Save a project as one file, to open on another computer; with --plan, only say what it
    /// would hold.
    Save {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The file to write (.kalamu).
        file: PathBuf,
        /// Put the original files in it too.
        #[arg(long)]
        with_originals: bool,
        /// Only say what the file would hold and how large it would be; nothing is written.
        #[arg(long)]
        plan: bool,
    },
    /// Open a project file as a new project; with --check, only check it.
    Open {
        /// The project file (.kalamu).
        file: PathBuf,
        /// Only check the file and say what it holds; no project is made.
        #[arg(long)]
        check: bool,
    },
    /// Look in a folder for a project's original files that are not where they were; with
    /// --relink, point its documents and jobs at the files found.
    FindOriginals {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The folder to look in, its subfolders included.
        folder: PathBuf,
        /// Point the project's documents and jobs at the files found; without it, nothing
        /// changes.
        #[arg(long)]
        relink: bool,
    },
    /// List what is new in the folders a project's documents came from: the files Kalamu reads
    /// and the project does not hold, known by their content. Or add them, leave them out, or say
    /// which folders are looked in.
    NewFiles {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// List the files left out too.
        #[arg(long)]
        left_out: bool,
        #[command(subcommand)]
        action: Option<NewFilesAction>,
    },
    /// List a project's memos, or write, delete or export them.
    Memos {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: Option<MemoAction>,
    },
    /// Write a project's descriptions, an analysis's answers, its documents compared and the
    /// evidence for it, its review list or the whole project for QDA software to files.
    Export {
        #[command(subcommand)]
        what: ExportAction,
    },
    /// Search a project's text, as the review shows it corrected; nothing is sent.
    Search(Box<search::SearchArgs>),
    /// List every place a word stands in a project's documents, with the words around it, and
    /// how often by document and by year.
    Concordance(Box<reading::ConcordanceArgs>),
    /// Look for a quotation in a project's documents, and say which words differ.
    Quotation(reading::QuotationArgs),
    /// Check every quotation of a draft (Word, LibreOffice) against a project's documents.
    CheckDraft(reading::DraftArgs),
    /// The passages a document shares with the project's others: an article reprinted or
    /// shortened, a communiqué, a formula; what you said of each, and the list written. Nothing
    /// is sent.
    Reuse {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: reuse::ReuseAction,
    },
    /// Count a project's documents by year or decade, from the dates of their descriptions.
    Timeline(reading::TimelineArgs),
    /// Say which model, prompt and options read a project's documents with the fewest errors,
    /// from the pages reviewed; nothing is sent.
    Models(models::ModelsArgs),
    /// Prepare a project's text for searching ahead of its first search.
    PrepareSearch {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
    },
    /// Empty the search index; the next search makes again what it needs.
    RebuildSearchIndex,
    /// The project's search by meaning: its model and what preparing would cost; or a model
    /// chosen, the text prepared, a question asked, a document's neighbours, vectors removed.
    Meaning {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: Option<meaning::MeaningAction>,
    },
    /// The project's themes across its interviews; or the matrix or its quotations written, a
    /// theme synthesised, the next interview's brief.
    Themes {
        /// The project, by name (any case) or the first characters of its id.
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
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: descriptions::ReferencesAction,
    },
    /// The project's dictionary: the names its analyses listed, field by field; or rows
    /// merged, split, renamed, reviewed, kept apart; a model's proposals; the dictionary
    /// written as files.
    Dictionary {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: Option<dictionary::DictionaryAction>,
    },
    /// The replacements set in the project's dictionary; or one set, a document's
    /// pseudonymised copy shown or written, names in it left as written, the replacement table.
    Pseudonyms {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        #[command(subcommand)]
        action: Option<pseudonyms::PseudonymsAction>,
    },
    /// Which of the project's documents speak of your question: one analysis of their texts,
    /// each answered relevant, not relevant or unsure, with the passages that show it.
    Screen(Box<screen::ScreenArgs>),
    /// The project's documents side by side, one line each, by what its analyses answered of
    /// them: which each one read, which it lacks and which has to be chosen, then its columns.
    /// From what is stored: no model is called.
    Matrix {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// Show each document's answers too, with the passages that show them.
        #[arg(long)]
        with_answers: bool,
        #[command(flatten)]
        asked: Box<matrix::MatrixArgs>,
    },
    /// Run a saved pipeline on the documents you kept: shown first, with the code that approves
    /// exactly what is shown; then, with --approve, made into a job, recorded and run.
    Continue(Box<continued::ContinueArgs>),
    /// List the reviewed selections that went on to a job, the last one first; with one named,
    /// each of its documents and what became of it.
    Continued {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The selection, by the first characters of its id or of its job's, or by its job's
        /// name.
        selection: Option<String>,
    },
}

/// A decision `projects decide` gives.
#[derive(Clone, Copy, clap::ValueEnum)]
pub(super) enum Decision {
    Keep,
    SetAside,
    Clear,
}

impl From<Decision> for kalamu_projects::Decide {
    fn from(d: Decision) -> Self {
        match d {
            Decision::Keep => Self::Keep,
            Decision::SetAside => Self::SetAside,
            Decision::Clear => Self::Clear,
        }
    }
}

#[derive(Subcommand)]
pub(super) enum CollectionAction {
    /// Make a collection.
    New {
        /// Its name.
        name: String,
    },
    /// Rename a collection.
    Rename {
        /// The collection, by name (any case) or the first characters of its id.
        collection: String,
        /// Its new name.
        name: String,
    },
    /// Delete a collection; its documents stay in the project.
    Delete {
        /// The collection, by name (any case) or the first characters of its id.
        collection: String,
    },
    /// Put documents in a collection.
    Add {
        /// The collection, by name (any case) or the first characters of its id.
        collection: String,
        /// The documents, by title or file name (any case) or the first characters of their ids.
        #[arg(required = true, value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// Take documents out of a collection; they stay in the project.
    Remove {
        /// The collection, by name (any case) or the first characters of its id.
        collection: String,
        /// The documents, by title or file name (any case) or the first characters of their ids.
        #[arg(required = true, value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
}

#[derive(Subcommand)]
pub(super) enum NewFilesAction {
    /// Add what is new to the project as documents, or only the files named.
    Add {
        /// Only these files, new or left out before, or what is new in these folders; everything
        /// new otherwise.
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
        /// Put them in this collection too.
        #[arg(long)]
        collection: Option<String>,
    },
    /// Leave out what is new, or only the files named: it stays where it is and is not listed as
    /// new again.
    LeaveOut {
        /// Only these files, or what is new in these folders; everything new otherwise.
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
    },
    /// Look in a folder from now on, as the app's *Look in another folder…*: in its sub-folders
    /// too, and what it holds already is new.
    Look {
        /// The folder to look in.
        folder: PathBuf,
        /// As the app's *Look here*, for a folder listed as not looked in: only what came into it
        /// since the project's documents did is new.
        #[arg(long)]
        as_before: bool,
    },
    /// Look in a folder no more, nor in the folders inside it.
    Stop {
        /// The folder to look in no more.
        folder: PathBuf,
    },
}

#[derive(Subcommand)]
pub(super) enum MemoAction {
    /// Write a memo on a document or a theme, its text read from a file (- for the standard
    /// input); with --memo, replace that memo's title and text.
    New {
        /// Its title; none by default.
        #[arg(long, default_value = "")]
        title: String,
        /// The file holding its text; - for the standard input.
        #[arg(long, value_name = "FILE")]
        from: PathBuf,
        /// The document it is about, by title or file name (any case) or the first characters of
        /// its id.
        #[arg(long, conflicts_with = "theme", required_unless_present_any = ["theme", "memo"])]
        document: Option<String>,
        /// The theme it is about.
        #[arg(long)]
        theme: Option<String>,
        /// The memo to change, by its title (any case) or the first characters of its id.
        #[arg(long)]
        memo: Option<String>,
    },
    /// Delete a memo.
    Delete {
        /// The memo, by its title (any case) or the first characters of its id.
        memo: String,
    },
    /// Write every memo as Markdown.
    Export {
        /// The Markdown file to write.
        file: PathBuf,
    },
}

#[derive(Subcommand)]
pub(super) enum ExportAction {
    /// The documents' descriptions, as JSON with a workbook and a CSV beside it.
    Descriptions {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The JSON file to write (.json is added); the workbook and the CSV go beside it.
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
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The analysis job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The workbook to write (.xlsx is added); the CSV goes beside it.
        file: PathBuf,
        /// The job's set-up, by label or id, when it ran several.
        #[arg(long)]
        setup: Option<String>,
    },
    /// The comparison table (`projects matrix`), a row per document shown, as a workbook with a
    /// CSV beside it.
    Matrix {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The workbook to write (.xlsx is added); the CSV goes beside it. With --profile, the
        /// JSON file, the workbook and the CSV beside it.
        file: PathBuf,
        /// The same documents, in the readings the table shows, through the columns of a saved
        /// export profile, by name or id.
        #[arg(long)]
        profile: Option<String>,
        #[command(flatten)]
        asked: Box<matrix::MatrixArgs>,
    },
    /// The evidence of the comparison table, a row per answer and passage of the columns that
    /// quote their text, as a workbook with a CSV beside it. Joined to the table by document_id.
    Evidence {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The workbook to write (.xlsx is added); the CSV goes beside it.
        file: PathBuf,
        #[command(flatten)]
        asked: Box<matrix::MatrixArgs>,
    },
    /// The review list (what needs you, the sample, what was set aside), as JSON with a
    /// workbook and a CSV beside it.
    Review {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The JSON file to write (.json is added); the workbook and the CSV go beside it.
        file: PathBuf,
        /// Only this collection's documents.
        #[arg(long, conflicts_with = "documents")]
        collection: Option<String>,
        /// Only this document, by title or file name (any case) or the first characters of its
        /// id; repeated for several.
        #[arg(long = "document", value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// A reviewed selection that went on to a job (`projects continued` lists them), for a
    /// colleague to set beside that job: every document with what was decided, what was read of
    /// it and by which job, as JSON with a workbook and a CSV beside it.
    Selection {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The selection, by the first characters of its id or of its job's, or by its job's
        /// name.
        selection: String,
        /// The JSON file to write (.json is added); the workbook and the CSV go beside it.
        file: PathBuf,
    },
    /// The whole project for QDA software (NVivo, MAXQDA, ATLAS.ti), as a REFI-QDA .qdpx file.
    Qda {
        /// The project, by name (any case) or the first characters of its id.
        project: String,
        /// The file to write (.qdpx is added when it has another extension).
        file: PathBuf,
    },
}
