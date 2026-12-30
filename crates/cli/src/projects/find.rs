//! What a researcher names on the command line read as a project's parts: a project, a
//! document, a collection, a job's set-up or file, a memo, each by its name (any case) or the
//! first characters of its id as `projects show` lists them. Several that answer are refused
//! with what would tell them apart, never one chosen for the researcher.

use kalamu_core::{
    CollectionId, DocumentId, Job, Memo, Project, ProjectError, SetupId, SourceId, StoreError,
};
use kalamu_projects::{DocumentRow, ProjectView};

use crate::exit::CliError;
use crate::projects::Ctx;

/// A project's refusal as the command line says it: not found, a name or part refused, or the
/// database's own failure.
pub fn refused(e: ProjectError) -> CliError {
    match e {
        ProjectError::NotFound | ProjectError::Store(StoreError::NotFound) => {
            CliError::NotFound(e.to_string())
        }
        ProjectError::Elsewhere(_)
        | ProjectError::NoName
        | ProjectError::NoTag
        | ProjectError::Seed => CliError::Usage(e.to_string()),
        ProjectError::Export(_) | ProjectError::Store(_) => CliError::Other(e.to_string()),
    }
}

/// The one of `all` that `asked` names: a name (any case) first, then the start of an id.
pub(super) fn one<'a, T>(
    all: &'a [T],
    asked: &str,
    what: &str,
    listed_by: &str,
    name: impl Fn(&T) -> Vec<String>,
    id: impl Fn(&T) -> String,
) -> Result<&'a T, CliError> {
    let wanted = asked.trim().to_lowercase();
    if wanted.is_empty() {
        return Err(CliError::Usage(format!(
            "name a {what}: `{listed_by}` lists them"
        )));
    }
    let by_name: Vec<&T> = all
        .iter()
        .filter(|t| name(t).iter().any(|n| n.to_lowercase() == wanted))
        .collect();
    let found = if by_name.is_empty() {
        all.iter().filter(|t| id(t).starts_with(&wanted)).collect()
    } else {
        by_name
    };
    match found.as_slice() {
        [one] => Ok(one),
        [] => Err(CliError::NotFound(format!(
            "no {what} “{asked}”: `{listed_by}` lists them"
        ))),
        several => {
            let ids: Vec<String> = several
                .iter()
                .map(|t| id(t).chars().take(8).collect())
                .collect();
            Err(CliError::Usage(format!(
                "several {what}s answer to “{asked}” ({}): give more of the id",
                ids.join(", ")
            )))
        }
    }
}

/// Every project, archived ones included.
fn projects(ctx: &Ctx) -> Result<Vec<Project>, CliError> {
    let all = ctx.projects.list().map_err(refused)?;
    Ok(all.into_iter().map(|s| s.project).collect())
}

/// The project `asked` names, archived ones included.
pub fn project(ctx: &Ctx, asked: &str) -> Result<Project, CliError> {
    one(
        &projects(ctx)?,
        asked,
        "project",
        "kalamu-cli projects list --archived",
        |p| vec![p.name.clone()],
        |p| p.id.to_string(),
    )
    .cloned()
}

/// The project of that name (any case), if there is one: a name to make a project of is never
/// taken for the start of another's id.
pub fn project_named(ctx: &Ctx, name: &str) -> Result<Option<Project>, CliError> {
    let wanted = name.trim().to_lowercase();
    let all = projects(ctx)?;
    if !wanted.is_empty() && !all.iter().any(|p| p.name.to_lowercase() == wanted) {
        return Ok(None);
    }
    project(ctx, name).map(Some)
}

/// The project `asked` names, as its page shows it.
pub fn view(ctx: &Ctx, asked: &str) -> Result<ProjectView, CliError> {
    let project = project(ctx, asked)?;
    ctx.projects.view(project.id).map_err(refused)
}

/// The document of `view` that `asked` names: its title or its file's name, that name without
/// its extension when none has it, or its id.
pub fn document(view: &ProjectView, asked: &str) -> Result<DocumentId, CliError> {
    let listed = format!("kalamu-cli projects show \"{}\"", view.project.name);
    let called = |d: &DocumentRow| {
        let document = &d.document;
        vec![document.title.clone(), document.source.file_name.clone()]
    };
    let wanted = asked.trim().to_lowercase();
    let in_full = view
        .documents
        .iter()
        .any(|d| called(d).iter().any(|name| name.to_lowercase() == wanted));
    one(
        &view.documents,
        asked,
        "document",
        &listed,
        |d| match in_full {
            true => called(d),
            false => vec![kalamu_projects::file_title(&d.document.source)],
        },
        |d| d.document.id.to_string(),
    )
    .map(|d| d.document.id)
}

/// The documents of `view` that `asked` name, each once, in the order named.
pub fn documents(view: &ProjectView, asked: &[String]) -> Result<Vec<DocumentId>, CliError> {
    let mut ids = Vec::new();
    for name in asked {
        let id = document(view, name)?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// The collection of `view` that `asked` names.
pub fn collection(view: &ProjectView, asked: &str) -> Result<CollectionId, CliError> {
    let listed = format!("kalamu-cli projects collections \"{}\"", view.project.name);
    one(
        &view.collections,
        asked,
        "collection",
        &listed,
        |c| vec![c.collection.name.clone()],
        |c| c.collection.id.to_string(),
    )
    .map(|c| c.collection.id)
}

/// The set-up of `job` that `asked` names, or its only one.
pub fn setup(job: &Job, asked: Option<&str>) -> Result<SetupId, CliError> {
    match (asked, job.setups.as_slice()) {
        (None, [only]) => Ok(only.id),
        (None, _) => Err(CliError::Usage(format!(
            "“{}” ran several set-ups ({}): name one with --setup",
            job.name,
            job.setups
                .iter()
                .map(|s| s.label.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))),
        (Some(asked), setups) => one(
            setups,
            asked,
            "set-up",
            "kalamu-cli status <job>",
            |s| vec![s.label.clone()],
            |s| s.id.to_string(),
        )
        .map(|s| s.id),
    }
}

/// The file of `job` that `asked` names: its file name, or its source id.
pub fn source(job: &Job, asked: &str) -> Result<SourceId, CliError> {
    one(
        &job.sources,
        asked,
        "file of the job",
        "kalamu-cli status <job>",
        |s| vec![s.file_name.clone()],
        |s| s.id.to_string(),
    )
    .map(|s| s.id)
}

/// The memo of `memos` that `asked` names, by its title or its id.
pub fn memo<'a>(memos: &'a [Memo], asked: &str, project: &str) -> Result<&'a Memo, CliError> {
    let listed = format!("kalamu-cli projects memos \"{project}\"");
    one(
        memos,
        asked,
        "memo",
        &listed,
        |m| vec![m.title.clone()],
        |m| m.id.to_string(),
    )
}
