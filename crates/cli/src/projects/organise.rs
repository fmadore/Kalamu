//! A project and its documents organised: each action the call the app's command makes
//! (`src-tauri/src/commands/projects.rs`), then what it does around it, from
//! `crates/shell/src/projects.rs`: the provenance of results already written made to name their
//! documents as they now stand, and a deleted project's copied-in originals removed.

use kalamu_core::{CollectionId, JobId, Project, ProjectId, SourceId};
use serde_json::json;

use super::find::{self, refused};
use super::{CollectionAction, Ctx};
use crate::exit::{CliError, Code};
use crate::listed::{Given, Titles};
use crate::output::{Out, short};
use kalamu_shell::projects as shared;

/// The provenance of these results written again, as the app writes it after the same change.
pub(super) fn rewrite(ctx: &Ctx, sources: &[(JobId, SourceId)]) {
    shared::rewrite_provenance(&ctx.shell.engine, sources);
}

/// The vectors of documents that are gone removed, as the app removes them.
fn forget_vectors(ctx: &Ctx) {
    match super::search::open_search(ctx.shell) {
        Ok(search) => kalamu_shell::search::forget_deleted_documents(&search),
        Err(e) => tracing::warn!(error = %e, "deleted documents' vectors not removed"),
    }
}

/// A project in a line: what it holds, and whether it is kept here or archived.
fn project_line(p: &Project, documents: u32, jobs: u32) -> String {
    let mut marks = String::new();
    if p.kept_here.is_some() {
        marks.push_str("  [kept on this computer]");
    }
    if p.archived {
        marks.push_str("  [archived]");
    }
    format!(
        "{}  {:<28}  {:>4} documents  {:>3} jobs{marks}",
        short(p.id),
        p.name,
        documents,
        jobs
    )
}

/// The projects, newest changed first, as the *Projects* page lists them.
pub fn list(ctx: &Ctx, archived: bool, out: Out) -> Result<Code, CliError> {
    let mut all = ctx.projects.list().map_err(refused)?;
    all.retain(|s| archived || !s.project.archived);
    all.sort_by_key(|s| std::cmp::Reverse(s.project.updated_at));
    if all.is_empty() {
        out.note("No projects yet: `kalamu-cli projects new <NAME>` makes one.");
    }
    for s in all {
        out.say(
            project_line(&s.project, s.documents, s.jobs),
            json!({ "event": "project", "project": s.project, "documents": s.documents,
                    "collections": s.collections, "jobs": s.jobs }),
        );
    }
    Ok(Code::Done)
}

/// A project as its page shows it, with how many originals deleting it would remove.
pub fn show(ctx: &Ctx, asked: &str, out: Out) -> Result<Code, CliError> {
    let mut view = find::view(ctx, asked)?;
    let places = shared::places(&ctx.shell.data);
    view.copied_originals =
        shared::copied_originals(ctx.archive.as_ref(), view.project.id, &places);
    if out.json {
        out.say("", json!({ "event": "project_view", "view": view }));
        return Ok(Code::Done);
    }
    let p = &view.project;
    out.note(format!("Project {} “{}”", p.id, p.name));
    if !p.description.is_empty() {
        out.note(format!("  {}", p.description));
    }
    if let Some(since) = &p.kept_here {
        out.note(format!(
            "  kept on this computer since {}",
            since.utc_date()
        ));
    }
    if p.archived {
        out.note("  archived");
    }
    for c in &view.collections {
        out.note(format!(
            "  collection {}  {} ({} documents)",
            short(c.collection.id),
            c.collection.name,
            c.documents
        ));
    }
    if !view.tags.is_empty() {
        let tags: Vec<String> = view
            .tags
            .iter()
            .map(|t| format!("{} ({})", t.name, t.documents))
            .collect();
        out.note(format!("  tags       {}", tags.join(", ")));
    }
    for d in &view.documents {
        let tasks: Vec<String> = d
            .tasks
            .iter()
            .map(|t| format!("{} {}/{}", t.task.as_str(), t.finished, t.results))
            .collect();
        let missing = if d.missing { "  [file missing]" } else { "" };
        out.note(format!(
            "  document   {}  {}  {}{missing}",
            short(d.document.id),
            d.document.title,
            tasks.join(", ")
        ));
    }
    out.note(format!("  jobs       {}", view.jobs.len()));
    if view.copied_originals > 0 {
        out.note(format!(
            "  {} files in its own folder (originals copied in when it was opened, results written \
             there), removed if it is deleted",
            view.copied_originals
        ));
    }
    Ok(Code::Done)
}

pub(super) fn said(out: Out, verb: &str, p: &Project) {
    out.say(
        format!("{verb} project {} “{}”", short(p.id), p.name),
        json!({ "event": "project", "project": p }),
    );
}

pub fn new(ctx: &Ctx, name: &str, description: &str, out: Out) -> Result<Code, CliError> {
    let project = ctx.projects.create(name, description).map_err(refused)?;
    said(out, "made", &project);
    Ok(Code::Done)
}

/// Renames or describes a project; what is not given stays.
pub fn update(
    ctx: &Ctx,
    asked: &str,
    name: Option<String>,
    description: Option<String>,
    out: Out,
) -> Result<Code, CliError> {
    if name.is_none() && description.is_none() {
        return Err(CliError::Usage(
            "give a new --name, a new --description, or both".into(),
        ));
    }
    let p = find::project(ctx, asked)?;
    let project = ctx
        .projects
        .update(
            p.id,
            name.as_deref().unwrap_or(&p.name),
            description.as_deref().unwrap_or(&p.description),
        )
        .map_err(refused)?;
    rewrite(ctx, &ctx.projects.sources_of(p.id, None).map_err(refused)?);
    said(out, "updated", &project);
    Ok(Code::Done)
}

pub fn archive(ctx: &Ctx, asked: &str, archived: bool, out: Out) -> Result<Code, CliError> {
    let p = find::project(ctx, asked)?;
    let project = ctx.projects.set_archived(p.id, archived).map_err(refused)?;
    said(
        out,
        if archived { "archived" } else { "brought back" },
        &project,
    );
    Ok(Code::Done)
}

/// Keeps a project on this computer, or lifts that, as its page's switch does (#282): nothing
/// is sent or read again, and the provenance of its results already written says it. The
/// engine then refuses work on its documents that would leave the computer, for jobs already
/// tied to it too (`run`, `resume`: exit 5), and a job the open app is running on them is paused.
pub fn keep(ctx: &Ctx, asked: &str, kept: bool, out: Out) -> Result<Code, CliError> {
    let p = find::project(ctx, asked)?;
    let project = ctx.projects.set_kept_here(p.id, kept).map_err(refused)?;
    ctx.shell.engine.pause_kept_jobs();
    rewrite(ctx, &ctx.projects.sources_of(p.id, None).map_err(refused)?);
    said(
        out,
        if kept {
            "keeping on this computer"
        } else {
            "no longer keeping on this computer"
        },
        &project,
    );
    Ok(Code::Done)
}

/// Deletes a project's rows, then the folder of its own in Kalamu's data folder: the originals
/// copied there when it was opened from a file, and the results written there.
pub fn delete(ctx: &Ctx, asked: &str, out: Out) -> Result<Code, CliError> {
    let p = find::project(ctx, asked)?;
    let sources = ctx.projects.sources_of(p.id, None).map_err(refused)?;
    ctx.projects.delete(p.id).map_err(refused)?;
    forget_vectors(ctx);
    let places = shared::places(&ctx.shell.data);
    let left = shared::remove_copied_originals(ctx.archive.as_ref(), p.id, &places);
    rewrite(ctx, &sources);
    out.say(
        format!("deleted project {} “{}”", short(p.id), p.name),
        json!({ "event": "deleted", "project": p.id, "originals_left": left }),
    );
    if left > 0 {
        out.note(
            "Some files of its own folder could not be removed: Kalamu tries again at its next launch.",
        );
    }
    Ok(Code::Done)
}

/// Files read as New job reads them, and added as documents, with the titles a list gives them;
/// one that cannot be read stops the command before any is added. Each file's warnings are said.
pub fn add(
    ctx: &Ctx,
    asked: &str,
    named: &Given,
    collection: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let collection = collection.map(|c| find::collection(&view, c)).transpose()?;
    // Absolute, as `run` stores them, so that the app and a later command find them.
    let given = named.files.iter().map(|p| crate::kept_path(p));
    let given: Vec<String> = given.collect::<Result<_, _>>()?;
    crate::commands::all_there(&given)?;
    let found = kalamu_media::expand(given.clone(), None);
    if let Some(folder) = found.refused.iter().find(|r| r.folder) {
        return Err(CliError::NotFound(format!(
            "{} holds no file Kalamu reads",
            folder.path
        )));
    }
    for path in found.captions.iter().filter(|p| given.contains(*p)) {
        crate::commands::say_subtitles(path, out);
    }
    for path in found.ocr_xml.iter().filter(|p| given.contains(*p)) {
        crate::commands::say_ocr_xml(path, out);
    }
    // One of no kind it reads is asked for too: the answer says why it cannot be.
    let refused_files = found.refused.into_iter().map(|r| r.path);
    let paths: Vec<String> = found.paths.into_iter().chain(refused_files).collect();
    if paths.is_empty() {
        return Err(CliError::NotFound(
            "nothing named is a file Kalamu reads".into(),
        ));
    }
    let asked = ToAdd {
        paths: &paths,
        named: &given,
        titles: &named.titles,
    };
    let code = add_files(ctx, view.project.id, asked, collection, out)?;
    let looker = ctx.looker();
    looker
        .added_from(view.project.id, &given)
        .map_err(refused)?;
    Ok(code)
}

/// Files to add to a project.
pub(super) struct ToAdd<'a> {
    pub paths: &'a [String],
    /// Those of them named by the researcher, not met in a folder.
    pub named: &'a [String],
    /// The titles a list gives them.
    pub titles: &'a Titles,
}

/// Adds files to a project as documents. One of those named that cannot be read stops the command
/// before any is added; another, met in a folder, is said and left where it is.
pub(super) fn add_files(
    ctx: &Ctx,
    project: ProjectId,
    asked: ToAdd<'_>,
    collection: Option<CollectionId>,
    out: Out,
) -> Result<Code, CliError> {
    let ToAdd {
        paths,
        named,
        titles,
    } = asked;
    let mut code = Code::Done;
    let mut sources = Vec::new();
    for (path, inspected) in paths.iter().zip(ctx.shell.engine.inspect(paths)) {
        match inspected {
            Ok((source, warnings)) => {
                for warning in &warnings {
                    crate::commands::say_warning(&source.file_name, warning, out);
                }
                sources.push(source);
            }
            Err(e) if named.contains(path) => {
                return Err(CliError::Other(format!("{path} cannot be read: {e}")));
            }
            Err(e) => {
                let why = if crate::commands::lost_its_name(path) {
                    crate::name_not_utf8(path)
                } else {
                    e.to_string()
                };
                crate::commands::say_not_read(path, &why, out);
                code = Code::Unfinished;
            }
        }
    }
    let ids = ctx
        .projects
        .add_documents(project, sources.clone(), collection)
        .map_err(refused)?;
    ctx.shell.engine.pause_kept_jobs();
    for (id, source) in ids.iter().zip(&sources) {
        let name = &source.file_name;
        out.say(
            format!("added {}  {name}", short(id)),
            json!({ "event": "document", "document": id, "file": name }),
        );
    }
    let documents = ids.iter().copied().zip(&sources);
    super::chosen::entitle(ctx.shell, project, documents, titles, out)?;
    Ok(code)
}

/// One document: its description, collections and every result read from it.
pub fn document(ctx: &Ctx, asked: &str, doc: &str, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let id = find::document(&view, doc)?;
    let detail = ctx
        .projects
        .document(view.project.id, id)
        .map_err(refused)?;
    if out.json {
        out.say("", json!({ "event": "document", "detail": detail }));
        return Ok(Code::Done);
    }
    let d = &detail.document;
    out.note(format!("Document {} “{}”", d.id, d.title));
    out.note(format!("  file       {}", d.source.path));
    if detail.missing {
        out.note("  the file is no longer where it was added");
    }
    if !d.tags.is_empty() {
        out.note(format!("  tags       {}", d.tags.join(", ")));
    }
    for part in &detail.described {
        let field = serde_json::to_value(part.field).unwrap_or_default();
        out.note(format!(
            "  {:<10} {}",
            field.as_str().unwrap_or("described"),
            part.value
        ));
    }
    for r in &detail.results {
        let preferred = if r.preferred { "  [preferred]" } else { "" };
        let file = super::file_told_apart(
            &r.file_name,
            (r.job_id, r.setup_id, r.source_id),
            detail
                .results
                .iter()
                .map(|r| (r.job_id, r.setup_id, r.source_id)),
        );
        out.note(format!(
            "  result     job {} “{}”, {} ({}){file}, {}/{} pieces{preferred}",
            short(r.job_id),
            r.job_name,
            r.task.as_str(),
            r.setup_label,
            r.finished,
            r.pieces
        ));
    }
    Ok(Code::Done)
}

pub fn rename_document(
    ctx: &Ctx,
    asked: &str,
    doc: &str,
    title: &str,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let id = find::document(&view, doc)?;
    let project = view.project.id;
    ctx.projects
        .rename_document(project, id, title)
        .map_err(refused)?;
    rewrite(
        ctx,
        &ctx.projects
            .sources_of(project, Some(&[id]))
            .map_err(refused)?,
    );
    out.say(
        format!("renamed {} “{}”", short(id), title.trim()),
        json!({ "event": "renamed", "document": id, "title": title.trim() }),
    );
    Ok(Code::Done)
}

pub fn delete_documents(
    ctx: &Ctx,
    asked: &str,
    docs: &[String],
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let ids = find::documents(&view, docs)?;
    let project = view.project.id;
    let sources = ctx
        .projects
        .sources_of(project, Some(&ids))
        .map_err(refused)?;
    ctx.projects
        .delete_documents(project, &ids)
        .map_err(refused)?;
    forget_vectors(ctx);
    rewrite(ctx, &sources);
    for id in ids {
        out.say(
            format!("deleted document {}", short(id)),
            json!({ "event": "deleted", "document": id }),
        );
    }
    Ok(Code::Done)
}

pub fn merge(ctx: &Ctx, asked: &str, from: &str, into: &str, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let (from, into) = (find::document(&view, from)?, find::document(&view, into)?);
    let project = view.project.id;
    ctx.projects
        .merge_documents(project, from, into)
        .map_err(refused)?;
    forget_vectors(ctx);
    rewrite(
        ctx,
        &ctx.projects
            .sources_of(project, Some(&[into]))
            .map_err(refused)?,
    );
    out.say(
        format!("merged {} into {}", short(from), short(into)),
        json!({ "event": "merged", "from": from, "into": into }),
    );
    Ok(Code::Done)
}

/// A collection made in a project, and said.
pub(super) fn new_collection(
    ctx: &Ctx,
    project: ProjectId,
    name: &str,
    out: Out,
) -> Result<CollectionId, CliError> {
    let c = ctx
        .projects
        .create_collection(project, name)
        .map_err(refused)?;
    out.say(
        format!("made collection {} “{}”", short(c.id), c.name),
        json!({ "event": "collection", "collection": c }),
    );
    Ok(c.id)
}

/// A project's collections listed, or one made, renamed, deleted, filled or emptied.
pub fn collections(
    ctx: &Ctx,
    asked: &str,
    action: Option<CollectionAction>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let project = view.project.id;
    let p = &ctx.projects;
    match action {
        None => {
            if view.collections.is_empty() {
                out.note("No collections.");
            }
            for c in &view.collections {
                out.say(
                    format!(
                        "{}  {}  ({} documents)",
                        short(c.collection.id),
                        c.collection.name,
                        c.documents
                    ),
                    json!({ "event": "collection", "collection": c.collection,
                            "documents": c.documents }),
                );
            }
        }
        Some(CollectionAction::New { name }) => {
            new_collection(ctx, project, &name, out)?;
        }
        Some(CollectionAction::Rename { collection, name }) => {
            let id = find::collection(&view, &collection)?;
            p.rename_collection(project, id, &name).map_err(refused)?;
            out.say(
                format!("renamed collection {} “{}”", short(id), name.trim()),
                json!({ "event": "renamed", "collection": id, "name": name.trim() }),
            );
        }
        Some(CollectionAction::Delete { collection }) => {
            let id = find::collection(&view, &collection)?;
            p.delete_collection(project, id).map_err(refused)?;
            out.say(
                format!("deleted collection {}", short(id)),
                json!({ "event": "deleted", "collection": id }),
            );
        }
        Some(CollectionAction::Add {
            collection,
            documents,
        }) => {
            let id = find::collection(&view, &collection)?;
            let docs = find::documents(&view, &documents)?;
            p.add_to_collection(project, id, &docs).map_err(refused)?;
            out.say(
                format!("put {} documents in {}", docs.len(), short(id)),
                json!({ "event": "collected", "collection": id, "documents": docs }),
            );
        }
        Some(CollectionAction::Remove {
            collection,
            documents,
        }) => {
            let id = find::collection(&view, &collection)?;
            let docs = find::documents(&view, &documents)?;
            p.remove_from_collection(project, id, &docs)
                .map_err(refused)?;
            out.say(
                format!("took {} documents out of {}", docs.len(), short(id)),
                json!({ "event": "uncollected", "collection": id, "documents": docs }),
            );
        }
    }
    Ok(Code::Done)
}

pub fn tag(
    ctx: &Ctx,
    asked: &str,
    tag: &str,
    docs: &[String],
    on: bool,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let ids = find::documents(&view, docs)?;
    let project = view.project.id;
    if on {
        ctx.projects.tag_documents(project, &ids, tag)
    } else {
        ctx.projects.untag_documents(project, &ids, tag)
    }
    .map_err(refused)?;
    let (verb, event) = if on {
        ("tagged", "tagged")
    } else {
        ("untagged", "untagged")
    };
    out.say(
        format!("{verb} {} documents “{}”", ids.len(), tag.trim()),
        json!({ "event": event, "tag": tag.trim(), "documents": ids }),
    );
    Ok(Code::Done)
}

/// Keep, Set aside or neither given by hand to documents, as the app's buttons give them.
pub fn decide(
    ctx: &Ctx,
    asked: &str,
    decision: kalamu_projects::Decide,
    docs: &[String],
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let ids = find::documents(&view, docs)?;
    let words = kalamu_shell::decided::words_for_setting(&ctx.shell.settings.language);
    let decided = ctx
        .projects
        .decide(view.project.id, &ids, decision, &words)
        .map_err(refused)?;
    let human = match &decided.given {
        Some(tag) => format!("{} documents tagged “{tag}”", ids.len()),
        None => format!("decision taken off {} documents", decided.changed),
    };
    out.say(
        human,
        json!({
            "event": "decided",
            "decision": decision,
            "given": decided.given,
            "taken_off": decided.taken_off,
            "documents": ids,
            "changed": decided.changed,
        }),
    );
    Ok(Code::Done)
}

pub fn rename_tag(
    ctx: &Ctx,
    asked: &str,
    from: &str,
    to: &str,
    out: Out,
) -> Result<Code, CliError> {
    let p = find::project(ctx, asked)?;
    let renamed = ctx.projects.rename_tag(p.id, from, to).map_err(refused)?;
    out.say(
        format!(
            "renamed the tag on {} documents: “{}”",
            renamed.changed, renamed.name
        ),
        json!({ "event": "tag_renamed", "from": from, "to": renamed.name,
                "documents": renamed.changed }),
    );
    Ok(Code::Done)
}
