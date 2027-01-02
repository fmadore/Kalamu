//! The project new work is made for. Its documents may be what the work reads, chosen as the
//! *Projects* page chooses them for its *New job with these* and *Run a workflow*: by name, by
//! collection, by tag, or all of them, each document's original read where it was added
//! ([`kalamu_projects::DocumentRow::file_for_new_job`]), again as New job reads files. Or the
//! work reads files named, which become the project's documents ([`Goes`]). Either way it is made
//! for the project, so the engine refuses it when the project is kept on this computer; a job
//! made is then tied to the project, in the collection chosen, as the app ties it.

use std::collections::HashSet;
use std::path::PathBuf;

use clap::Args;
use kalamu_core::{
    CollectionId, DocumentId, InputKind, JobId, Project, ProjectError, ProjectId,
    SourceDescription, SourceFile,
};
use kalamu_projects::Fill;
use serde_json::json;

use super::find::{self, refused};
use super::{Ctx, organise};
use crate::exit::CliError;
use crate::listed::Titles;
use crate::output::{Out, short};
use crate::shell::Shell;

/// The project new work is made for, and which of its documents the work reads when no file is
/// named.
#[derive(Args, Default, Clone)]
pub struct FromProject {
    /// Tie the work to this project, by name (any case) or the first characters of its id. With
    /// files named, they become its documents; without, its documents are what is read: all of
    /// them, or those --document, --collection or --tag choose.
    #[arg(long, value_name = "PROJECT")]
    pub project: Option<String>,
    /// With --project and no file: this document, by title or file name (any case) or the first
    /// characters of its id; repeated for several.
    #[arg(
        long = "document",
        value_name = "DOCUMENT",
        requires = "project",
        conflicts_with_all = ["tag", "files", "files_from"]
    )]
    pub documents: Vec<String>,
    /// With --project: the work tied to the project in this collection, and with no file named
    /// the documents of it read, as from the collection's page.
    #[arg(long, value_name = "COLLECTION", requires = "project")]
    pub collection: Option<String>,
    /// With --project and no file: the documents with this tag (any case).
    #[arg(
        long,
        value_name = "TAG",
        requires = "project",
        conflicts_with_all = ["files", "files_from"]
    )]
    pub tag: Option<String>,
    /// With --project and files: make the project when there is none of that name, and the
    /// collection too.
    #[arg(long, requires = "project", conflicts_with_all = ["documents", "tag"])]
    pub make_project: bool,
}

/// The documents chosen: their files, and where the work they make is tied.
pub struct Chosen {
    pub place: Place,
    pub files: Vec<PathBuf>,
}

/// Where a job goes once it is made: a project, and a collection of it when one is named.
pub struct Place {
    pub project: ProjectId,
    pub name: String,
    pub collection: Option<CollectionId>,
    /// What this command made for this work.
    made: Made,
}

/// The project, or its collection, that was not there and was made for the work.
#[derive(Default)]
struct Made {
    project: bool,
    collection: Option<CollectionId>,
}

impl FromProject {
    /// No file is named, so the project's documents are what is read: refused when it was to be
    /// made.
    pub fn reads_documents(&self) -> Result<(), CliError> {
        if self.make_project {
            return Err(CliError::Usage(
                "--make-project makes the project of the files you name: name them".into(),
            ));
        }
        Ok(())
    }
}

impl Place {
    /// The project named, and the collection of it.
    pub fn named(shell: &Shell, project: &str, collection: Option<&str>) -> Result<Self, CliError> {
        let view = find::view(&Ctx::new(shell), project)?;
        let collection = collection.map(|c| find::collection(&view, c)).transpose()?;
        Ok(Self {
            project: view.project.id,
            name: view.project.name,
            collection,
            made: Made::default(),
        })
    }

    /// The work was refused after all: the project or the collection made for it goes, holding
    /// nothing, and that is said.
    pub fn take_back(&self, shell: &Shell, out: Out) {
        let projects = Ctx::new(shell).projects;
        let (gone, words, line) = if self.made.project {
            let id = self.project;
            (
                projects.delete(id),
                format!("project {} “{}”", short(id), self.name),
                json!({ "event": "deleted", "project": id, "originals_left": 0 }),
            )
        } else if let Some(id) = self.made.collection {
            (
                projects.delete_collection(self.project, id),
                format!("collection {} of “{}”", short(id), self.name),
                json!({ "event": "deleted", "collection": id }),
            )
        } else {
            return;
        };
        match gone {
            Ok(()) => out.say(format!("deleted {words}, made for this work"), line),
            Err(e) => tracing::warn!(error = %e, "what was made for work then refused stays"),
        }
        shell.projects_changed();
    }
}

/// The project that files named are read for: one there is, or one to make once nothing stands
/// in the way of the work.
pub struct Goes {
    name: String,
    project: Option<Project>,
    /// The collection named, with its id when there is one of that name.
    collection: Option<(String, Option<CollectionId>)>,
}

impl Goes {
    /// The project and the collection `from` names; one that is not there is refused, or with
    /// `--make-project` left for [`Goes::made`] to make.
    pub fn to(shell: &Shell, from: &FromProject) -> Result<Self, CliError> {
        let ctx = Ctx::new(shell);
        let name = from.project.as_deref().unwrap_or_default().trim();
        let project = if from.make_project {
            find::project_named(&ctx, name)?
        } else {
            Some(find::project(&ctx, name).map_err(|e| match e {
                CliError::NotFound(why) => {
                    CliError::NotFound(format!("{why}; --make-project makes it"))
                }
                e => e,
            })?)
        };
        let collection = match (from.collection.as_deref(), &project) {
            (None, _) => None,
            // Said before the project is made: a name left empty by a script.
            (Some(asked), None) if asked.trim().is_empty() => {
                return Err(CliError::Usage("--collection needs a name".into()));
            }
            (Some(asked), None) => Some((asked.to_string(), None)),
            (Some(asked), Some(project)) => {
                let view = ctx.projects.view(project.id).map_err(refused)?;
                match find::collection(&view, asked) {
                    Ok(id) => Some((asked.to_string(), Some(id))),
                    Err(CliError::NotFound(_)) if from.make_project => {
                        Some((asked.to_string(), None))
                    }
                    Err(e) => return Err(e),
                }
            }
        };
        Ok(Self {
            name: name.to_string(),
            project,
            collection,
        })
    }

    /// The project, when there is one already.
    pub fn project(&self) -> Option<ProjectId> {
        self.project.as_ref().map(|p| p.id)
    }

    /// Where the work goes, what was not there made and said.
    pub fn made(self, shell: &Shell, out: Out) -> Result<Place, CliError> {
        let ctx = Ctx::new(shell);
        let mut made = Made::default();
        let project = match self.project {
            Some(project) => project,
            None => {
                let project = ctx.projects.create(&self.name, "").map_err(refused)?;
                organise::said(out, "made", &project);
                shell.projects_changed();
                made.project = true;
                project
            }
        };
        let mut place = Place {
            project: project.id,
            name: project.name,
            collection: None,
            made,
        };
        match self.collection {
            None => {}
            Some((_, Some(id))) => place.collection = Some(id),
            Some((name, None)) => {
                let id = organise::new_collection(&ctx, place.project, &name, out)
                    .inspect_err(|_| place.take_back(shell, out))?;
                place.collection = Some(id);
                place.made.collection = Some(id);
            }
        }
        Ok(place)
    }
}

/// The files of the documents `from` chooses, each one New job cannot be handed said and left
/// out (a file no longer where it was added, a YouTube video, a subtitle file); refused when
/// none is left.
pub fn chosen(shell: &Shell, from: &FromProject, out: Out) -> Result<Chosen, CliError> {
    let asked = from.project.as_deref().unwrap_or_default();
    let ctx = Ctx::new(shell);
    let view = find::view(&ctx, asked)?;
    let collection = from
        .collection
        .as_deref()
        .map(|c| find::collection(&view, c))
        .transpose()?;
    let named = find::documents(&view, &from.documents)?;
    let rows: Vec<_> = if named.is_empty() {
        view.documents
            .iter()
            .filter(|r| collection.is_none_or(|c| r.collections.contains(&c)))
            .filter(|r| from.tag.as_deref().is_none_or(|t| r.document.has_tag(t)))
            .collect()
    } else {
        // In the order named.
        named
            .iter()
            .filter_map(|id| view.documents.iter().find(|r| r.document.id == *id))
            .collect()
    };
    if rows.is_empty() {
        return Err(CliError::Usage(format!(
            "no document of “{}” is chosen: `kalamu-cli projects show \"{}\"` lists them",
            view.project.name, view.project.name
        )));
    }
    let mut files = Vec::new();
    for row in rows {
        match row.file_for_new_job() {
            Some(path) => files.push(PathBuf::from(path)),
            None => {
                let (id, why) = match row.document.source.kind {
                    InputKind::YouTube => ("youtube", "a YouTube video: run it by its link"),
                    InputKind::Captions => (
                        "subtitles",
                        "a subtitle file: run its transcript, with --text-of and the job that \
                         imported it",
                    ),
                    InputKind::OcrXml => (
                        "ocr_xml",
                        "an imported PAGE/ALTO XML extraction: run its text, with --text-of and \
                         the job that imported it",
                    ),
                    _ => (
                        "missing",
                        "its file is no longer where it was added (`kalamu-cli projects \
                         find-originals` looks for it)",
                    ),
                };
                out.say(
                    format!("“{}”: left out, {why}", row.document.title),
                    json!({
                        "event": "left_out",
                        "document": row.document.title,
                        "why": id,
                    }),
                );
            }
        }
    }
    if files.is_empty() {
        return Err(CliError::Usage(format!(
            "none of the documents chosen in “{}” has a file to read",
            view.project.name
        )));
    }
    Ok(Chosen {
        place: Place {
            project: view.project.id,
            name: view.project.name,
            collection,
            made: Made::default(),
        },
        files,
    })
}

/// A job just made for a project tied to its documents, as the app's Start ties it: the
/// documents, one a source of the job. What is sending those files stops, if the project is kept
/// on this computer.
pub fn link(
    shell: &Shell,
    project: ProjectId,
    job: JobId,
    collection: Option<CollectionId>,
) -> Result<Vec<DocumentId>, ProjectError> {
    let linked = Ctx::new(shell).projects.link_job(project, job, collection);
    shell.engine.pause_kept_jobs();
    shell.projects_changed();
    linked
}

/// As [`link`]; a failure is said and the job stands all the same, as in the app, to be tied
/// later with `projects link`.
pub fn tie(shell: &Shell, place: &Place, job: JobId, out: Out) -> Vec<DocumentId> {
    match link(shell, place.project, job, place.collection) {
        Ok(documents) => {
            out.say(
                format!(
                    "Job {} tied to “{}”: {} document(s)",
                    short(job),
                    place.name,
                    documents.len()
                ),
                json!({
                    "event": "tied",
                    "job": job,
                    "project": place.project,
                    "collection": place.collection,
                    "documents": documents,
                }),
            );
            documents
        }
        Err(e) => {
            out.note(format!(
                "Job {} could not be tied to “{}” ({e}): `kalamu-cli projects link` ties it later",
                short(job),
                place.name
            ));
            Vec::new()
        }
    }
}

/// What a list's titles need, said when no project is named.
pub fn titles_need_a_project(titles: &Titles, out: Out) {
    if !titles.is_empty() {
        out.note("The list's titles are given to a project's documents: name one with --project.");
    }
}

/// The titles a list of files gives (`--files-from`) given to the project's `documents`, each
/// beside the file it is: one the researcher has named keeps its name. What was done is said,
/// and what went to none.
pub fn entitle<'a>(
    shell: &Shell,
    project: ProjectId,
    documents: impl IntoIterator<Item = (DocumentId, &'a SourceFile)>,
    titles: &Titles,
    out: Out,
) -> Result<(), CliError> {
    if titles.is_empty() {
        return Ok(());
    }
    let ctx = &Ctx::new(shell);
    let mut once = HashSet::new();
    let fills: Vec<Fill> = documents
        .into_iter()
        .filter(|(document, _)| once.insert(*document))
        .filter_map(|(document, source)| {
            Some(Fill {
                document,
                description: SourceDescription::new(),
                title: Some(titles.of(source)?.to_string()),
                reference: None,
            })
        })
        .collect();
    let filled = ctx
        .projects
        .fill_descriptions(project, &fills)
        .map_err(refused)?;
    let ids: Vec<DocumentId> = filled.iter().map(|f| f.document).collect();
    organise::rewrite(
        ctx,
        &ctx.projects
            .sources_of(project, Some(&ids))
            .map_err(refused)?,
    );
    let given: Vec<_> = filled
        .iter()
        .filter_map(|f| Some(json!({ "document": f.document, "title": f.title.as_ref()?.after })))
        .collect();
    out.say(
        format!("{} document(s) given the title the list has", given.len()),
        json!({ "event": "titled", "project": project, "documents": given }),
    );
    let nowhere = titles.len().saturating_sub(fills.len());
    if nowhere > 0 {
        out.note(format!(
            "{nowhere} title(s) of the list were given to nothing: their files were not read"
        ));
    }
    Ok(())
}

/// [`entitle`] for files a workflow's run reads: the documents its first steps' jobs made of
/// them, or made now for a run that starts none yet.
pub fn entitle_files(
    shell: &Shell,
    place: &Place,
    sources: &[SourceFile],
    titles: &Titles,
    out: Out,
) -> Result<(), CliError> {
    if titles.is_empty() {
        return Ok(());
    }
    let documents = Ctx::new(shell)
        .projects
        .add_documents(place.project, sources.to_vec(), place.collection)
        .map_err(refused)?;
    shell.engine.pause_kept_jobs();
    let documents = documents.into_iter().zip(sources);
    entitle(shell, place.project, documents, titles, out)
}
