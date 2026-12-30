//! `kalamu-cli projects`: the app's projects, organised from the command line by the same code
//! as the *Projects* page (`kalamu_projects`, and `crates/shell/src/projects.rs` for what the app's
//! commands do around each call): listed, made, renamed, archived, kept on this computer and
//! deleted; their documents added, renamed, merged and deleted; what is new in their folders;
//! jobs tied to them; collections,
//! tags, memos; a project saved as one file and opened; its descriptions, answers and review
//! list exported; its documents compared by what its analyses answered of them; the passages they
//! share; the models that read them compared by their errors; a saved pipeline run on the
//! documents kept. Organising never calls a model; the search, the search by meaning and the
//! themes (`search`, `meaning`, `themes`) send only what the researcher agreed to send.

pub(crate) mod answered;
mod args;
pub(crate) mod chosen;
mod continued;
mod descriptions;
mod dictionary;
mod files;
mod find;
mod matrix;
mod meaning;
mod models;
mod new_files;
mod organise;
pub(crate) mod profiles;
mod pseudonyms;
pub(crate) mod qda;
mod reading;
mod reuse;
mod screen;
mod search;
pub(crate) mod selection;
pub(crate) mod themes;
mod ties;

use std::sync::Arc;

use kalamu_core::{JobId, ProjectArchive, SetupId, SourceId};
use kalamu_projects::Projects;
use kalamu_shell::new_files::Looker;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

pub use args::ProjectsArgs;
use args::{Action, CollectionAction, ExportAction, MemoAction, NewFilesAction};
pub(crate) use files::say_written;
pub(crate) use find::{project as find_project, refused};
pub(crate) use search::open_search;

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

    /// What looks in the projects' folders for what is new, as the app's page does.
    pub fn looker(&self) -> Looker {
        Looker {
            projects: self.projects.clone(),
            exports: self.shell.exports.clone(),
            data: self.shell.data.clone(),
        }
    }
}

/// A result of a document: the set-up of a job that read one of its files.
type ReadFile = (JobId, SetupId, SourceId);

/// ` › verso.jpg` after a result's name, when `all` its document's results hold another of the
/// same set-up over another file of the same job (their two documents merged): the file alone
/// tells them apart. Empty otherwise.
fn file_told_apart(
    file_name: &str,
    of: ReadFile,
    all: impl IntoIterator<Item = ReadFile>,
) -> String {
    let twin = all
        .into_iter()
        .any(|other| (other.0, other.1) == (of.0, of.1) && other.2 != of.2);
    if twin {
        format!(" › {file_name}")
    } else {
        String::new()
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
            listed,
            collection,
        } => {
            let files = listed.with(files)?;
            organise::add(c, &project, &files, collection.as_deref(), out)
        }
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
        Action::Decide {
            project,
            decision,
            documents,
        } => organise::decide(c, &project, decision.into(), &documents, out),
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
        Action::NewFiles {
            project,
            left_out,
            action,
        } => new_files::dispatch(c, &project, left_out, action, out),
        Action::Memos { project, action } => files::memos(c, &project, action, out),
        Action::Export { what } => files::export(c, what, out),
        Action::Search(asked) => search::search(c, *asked, out),
        Action::Concordance(asked) => reading::concordance(c, *asked, out),
        Action::Quotation(asked) => reading::quotation(c, asked, out),
        Action::CheckDraft(asked) => reading::check_draft(c, asked, out),
        Action::Reuse { project, action } => reuse::dispatch(c, &project, action, out),
        Action::Timeline(asked) => reading::timeline(c, asked, out),
        Action::Models(asked) => models::models(c, asked, out),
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
        Action::Matrix {
            project,
            with_answers,
            asked,
        } => matrix::show(c, &project, *asked, with_answers, out),
        Action::Continue(asked) => continued::go_on(c, *asked, out),
        Action::Continued { project, selection } => {
            continued::went_on(c, &project, selection.as_deref(), out)
        }
    }
}
