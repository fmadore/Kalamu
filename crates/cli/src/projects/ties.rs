//! Jobs tied to a project's documents, as *Add to project* and a document's page tie them: an
//! existing job attached as proposed or as chosen, jobs linked all or none, a tie undone, and
//! the result a document is read through chosen. Nothing is read again or sent: the jobs'
//! results become the documents' as they stand, and their provenance says so.

use kalamu_core::{DocumentId, JobId, SourceId};
use kalamu_projects::AttachChoice;
use serde_json::json;

use super::Ctx;
use super::find::{self, refused};
use crate::exit::{CliError, Code};
use crate::jobs::find_job;
use crate::output::{Out, short};
use kalamu_shell::projects as shared;

/// The result `document` is read through for `task`: a job's set-up, or none.
pub fn prefer(
    ctx: &Ctx,
    asked: &str,
    document: &str,
    task: &str,
    job: Option<&str>,
    setup: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let document = find::document(&view, document)?;
    let task = crate::choose::task(task)?;
    let choice = match job {
        Some(job) => {
            let id = find_job(&ctx.shell.engine, job)?;
            let job = ctx.shell.engine.job(id)?;
            Some((id, find::setup(&job, setup)?))
        }
        None => None,
    };
    ctx.projects
        .set_preferred(view.project.id, document, task, choice)
        .map_err(refused)?;
    let human = match choice {
        Some((job, _)) => format!(
            "{} is read through job {} for {}",
            short(document),
            short(job),
            task.as_str()
        ),
        None => format!(
            "{} has no preferred result for {}",
            short(document),
            task.as_str()
        ),
    };
    out.say(
        human,
        json!({ "event": "preferred", "document": document, "task": task,
                "job": choice.map(|c| c.0), "setup": choice.map(|c| c.1) }),
    );
    Ok(Code::Done)
}

/// What `--choose FILE=…` asks for one of the job's files.
enum Chosen {
    Document(DocumentId),
    New,
    Skip,
}

/// An existing job's files tied to the project's documents: the proposal shown (`plan`), or
/// tied as proposed, each `--choose` changing one file's document.
pub fn attach(
    ctx: &Ctx,
    asked: &str,
    job: &str,
    plan: bool,
    choices: &[String],
    collection: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let project = view.project.id;
    let id = find_job(&ctx.shell.engine, job)?;
    let job = ctx.shell.engine.job(id)?;
    let collection = collection.map(|c| find::collection(&view, c)).transpose()?;
    let mut chosen: Vec<(SourceId, Chosen)> = Vec::new();
    for choice in choices {
        let Some((file, what)) = choice.rsplit_once('=') else {
            return Err(CliError::Usage(format!(
                "--choose takes FILE=DOCUMENT, FILE=new or FILE=skip, not “{choice}”"
            )));
        };
        let source = find::source(&job, file)?;
        let what = match what.trim().to_lowercase().as_str() {
            "new" => Chosen::New,
            "skip" => Chosen::Skip,
            _ => Chosen::Document(find::document(&view, what)?),
        };
        chosen.push((source, what));
    }
    let matches = ctx.projects.attach_plan(project, id).map_err(refused)?;
    let title = |d: DocumentId| {
        view.documents
            .iter()
            .find(|r| r.document.id == d)
            .map_or_else(String::new, |r| r.document.title.clone())
    };
    let mut ties = Vec::new();
    for m in &matches {
        let document = match chosen.iter().find(|(s, _)| *s == m.source_id) {
            Some((_, Chosen::Document(d))) => Some(Some(*d)),
            Some((_, Chosen::New)) => Some(None),
            Some((_, Chosen::Skip)) => None,
            None => Some(m.linked.or(m.proposed)),
        };
        if plan {
            let to = match (m.linked, m.proposed) {
                (Some(d), _) => format!("already tied to {} “{}”", short(d), title(d)),
                (None, Some(d)) => format!("{} “{}”", short(d), title(d)),
                (None, None) => "a new document".into(),
            };
            let same: Vec<String> = m.same_content.iter().map(|b| b.title.clone()).collect();
            let same = if same.is_empty() {
                String::new()
            } else {
                format!(" (same content as {})", same.join(", "))
            };
            out.say(
                format!("{}  {} → {to}{same}", short(m.source_id), m.file_name),
                json!({ "event": "match", "match": m }),
            );
        } else if let Some(document) = document {
            ties.push(AttachChoice {
                source_id: m.source_id,
                document,
            });
        }
    }
    if plan {
        return Ok(Code::Done);
    }
    let documents = ctx
        .projects
        .attach(project, id, &ties, collection)
        .map_err(refused)?;
    ctx.shell.engine.pause_kept_jobs();
    shared::rewrite_provenance(
        &ctx.shell.engine,
        &shared::sources_of_job(&ctx.shell.engine, id),
    );
    said_tied(out, id, &documents);
    Ok(Code::Done)
}

fn said_tied(out: Out, job: JobId, documents: &[DocumentId]) {
    for document in documents {
        out.say(
            format!("tied job {} to document {}", short(job), short(document)),
            json!({ "event": "tied", "job": job, "document": document }),
        );
    }
}

/// Jobs tied to the project as the Jobs page's *Add to project* ties them, all or none: each
/// file to the document it already is, or a new one.
pub fn link(
    ctx: &Ctx,
    asked: &str,
    jobs: &[String],
    collection: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let collection = collection.map(|c| find::collection(&view, c)).transpose()?;
    let mut ids = Vec::new();
    for job in jobs {
        let id = find_job(&ctx.shell.engine, job)?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let documents = ctx
        .projects
        .link_jobs(view.project.id, &ids, collection)
        .map_err(refused)?;
    ctx.shell.engine.pause_kept_jobs();
    let sources: Vec<(JobId, SourceId)> = ids
        .iter()
        .flat_map(|job| shared::sources_of_job(&ctx.shell.engine, *job))
        .collect();
    shared::rewrite_provenance(&ctx.shell.engine, &sources);
    // The documents come job after job and file after file.
    let mut documents = documents.into_iter();
    for id in &ids {
        let job = ctx.shell.engine.job(*id)?;
        let tied: Vec<DocumentId> = documents.by_ref().take(job.sources.len()).collect();
        said_tied(out, *id, &tied);
    }
    Ok(Code::Done)
}

/// A job untied from a document: the file of the job given, or the only one tied to it.
pub fn detach(
    ctx: &Ctx,
    asked: &str,
    document: &str,
    job: &str,
    file: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let project = view.project.id;
    let document = find::document(&view, document)?;
    let id = find_job(&ctx.shell.engine, job)?;
    let source = match file {
        Some(file) => find::source(&ctx.shell.engine.job(id)?, file)?,
        None => {
            let detail = ctx.projects.document(project, document).map_err(refused)?;
            let mut tied: Vec<SourceId> = detail
                .results
                .iter()
                .filter(|r| r.job_id == id)
                .map(|r| r.source_id)
                .collect();
            tied.dedup();
            match tied.as_slice() {
                [only] => *only,
                [] => {
                    return Err(CliError::NotFound(format!(
                        "job {} is not tied to this document",
                        short(id)
                    )));
                }
                _ => {
                    return Err(CliError::Usage(
                        "several files of this job are tied to the document: name one with --file"
                            .into(),
                    ));
                }
            }
        }
    };
    ctx.projects
        .detach(project, document, id, source)
        .map_err(refused)?;
    shared::rewrite_provenance(&ctx.shell.engine, &[(id, source)]);
    out.say(
        format!("untied job {} from document {}", short(id), short(document)),
        json!({ "event": "untied", "job": id, "document": document, "source": source }),
    );
    Ok(Code::Done)
}
