//! A project's documents chosen for new work, as the *Projects* page chooses them for its *New
//! job with these* and *Run a workflow*: by name, by collection, by tag, or all of
//! them. The work reads each document's original where it was added
//! ([`kalamu_projects::DocumentRow::file_for_new_job`]), read again as New job reads files, and
//! is made for the project, so the engine refuses it when the project is kept on this computer;
//! a job made is then tied to the project, in the collection chosen, as the app ties it.

use std::path::PathBuf;

use clap::Args;
use kalamu_core::{CollectionId, InputKind, JobId, ProjectId};
use serde_json::json;

use super::{Ctx, find};
use crate::exit::CliError;
use crate::output::{Out, short};
use crate::shell::Shell;

/// The project whose documents new work reads, and which of them.
#[derive(Args, Default, Clone)]
pub struct FromProject {
    /// Read a project's documents rather than files (all of them, or those --document,
    /// --collection or --tag choose), and tie the work to the project.
    #[arg(long, value_name = "PROJECT")]
    pub project: Option<String>,
    /// With --project: this document, by title or file name (any case) or the first characters
    /// of its id; repeated for several.
    #[arg(
        long = "document",
        value_name = "DOCUMENT",
        requires = "project",
        conflicts_with = "tag"
    )]
    pub documents: Vec<String>,
    /// With --project: the documents of this collection, and the work tied to the project in it,
    /// as from the collection's page.
    #[arg(long, value_name = "COLLECTION", requires = "project")]
    pub collection: Option<String>,
    /// With --project: the documents with this tag (any case).
    #[arg(long, value_name = "TAG", requires = "project")]
    pub tag: Option<String>,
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
        })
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
        },
        files,
    })
}

/// A job just made tied to the project's documents, as the app's Start ties it; a failure is
/// said and the job stands all the same, as in the app, to be tied later with `projects link`.
pub fn tie(shell: &Shell, place: &Place, job: JobId, out: Out) {
    let ctx = Ctx::new(shell);
    let tied = ctx.projects.link_job(place.project, job, place.collection);
    // What is sending those files stops, if the project is kept on this computer.
    shell.engine.pause_kept_jobs();
    match tied {
        Ok(documents) => out.say(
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
        ),
        Err(e) => out.note(format!(
            "Job {} could not be tied to “{}” ({e}): `kalamu-cli projects link` ties it later",
            short(job),
            place.name
        )),
    }
}
