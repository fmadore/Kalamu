//! References from a bibliography file (#217): a file exported from Zotero read on this
//! computer, matched to a project's documents and shown before anything is written; the
//! descriptions then filled, and taken back if asked. Reading and matching are
//! `kalamu-references`', the rule for what a fill writes `kalamu-projects`'. Nothing is sent
//! anywhere, and the file's paths are not kept.

use std::io::Read;

use kalamu_core::{Document, DocumentId, ProjectId};
use kalamu_projects::{Fill, Filled, Planned};
use kalamu_references::{
    BibliographyFormat, MatchedBy, Reference, ReferenceBrief, ReferenceError, SetAside,
};
use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

/// A document as the preview names it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ReferencedDocument {
    pub id: DocumentId,
    pub title: String,
    pub file_name: String,
}

/// A document and the reference it fits, with what filling it would change.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ReferenceMatch {
    pub document: ReferencedDocument,
    pub reference: ReferenceBrief,
    pub by: MatchedBy,
    pub plan: Planned,
    /// What `fill_references` is given when this match is ticked.
    pub fill: Fill,
}

/// A document that fits several references found the same way.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct SeveralReferences {
    pub document: ReferencedDocument,
    pub references: Vec<ReferenceBrief>,
    pub by: MatchedBy,
}

/// A bibliography file read against a project: its matches, and all that was left.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ReferencesRead {
    pub format: BibliographyFormat,
    /// How many references the file holds, read.
    pub references: u32,
    pub matches: Vec<ReferenceMatch>,
    pub several: Vec<SeveralReferences>,
    pub documents_alone: Vec<ReferencedDocument>,
    pub references_alone: Vec<ReferenceBrief>,
    pub set_aside: Vec<SetAside>,
}

/// A file that could not be read as a bibliography: the sentence says why, the detail only
/// where the JSON broke.
impl From<ReferenceError> for AppError {
    fn from(e: ReferenceError) -> Self {
        Self {
            id: e.code().to_string(),
            detail: e.detail(),
            step: None,
            params: None,
        }
    }
}

fn brief(document: &Document) -> ReferencedDocument {
    ReferencedDocument {
        id: document.id,
        title: document.title.clone(),
        file_name: document.source.file_name.clone(),
    }
}

/// The file's bytes, up to the bound and no further.
fn read_file(path: &str) -> Result<Vec<u8>, AppError> {
    let file = std::fs::File::open(path).map_err(|e| AppError::new(id::FILE, e))?;
    let mut bytes = Vec::new();
    file.take(kalamu_references::MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| AppError::new(id::FILE, e))?;
    if bytes.len() as u64 > kalamu_references::MAX_BYTES {
        return Err(ReferenceError::TooLarge.into());
    }
    Ok(bytes)
}

/// The preview: the references matched to the documents, each with what it would fill.
fn preview(
    projects: &kalamu_projects::Projects,
    project: ProjectId,
    references: &[Reference],
    documents: &[Document],
    matching: &kalamu_references::Matching,
) -> CmdResult<Vec<ReferenceMatch>> {
    let found = |id: DocumentId| documents.iter().find(|d| d.id == id);
    let mut pairs = Vec::new();
    for fit in &matching.fits {
        let (Some(document), Some(reference)) =
            (found(fit.document), references.get(fit.reference))
        else {
            continue;
        };
        let fill = Fill {
            document: document.id,
            description: kalamu_references::description(reference),
            title: reference.title.clone(),
        };
        pairs.push((document, reference, fit.by, fill));
    }
    let fills: Vec<Fill> = pairs.iter().map(|(_, _, _, fill)| fill.clone()).collect();
    let plans = projects.fill_plan(project, &fills)?;
    Ok(pairs
        .into_iter()
        .zip(plans)
        .map(|((document, reference, by, fill), plan)| ReferenceMatch {
            document: brief(document),
            reference: reference.brief(),
            by,
            plan,
            fill,
        })
        .collect())
}

/// Reads the bibliography file at `path` (CSL JSON, BibTeX or RIS, told from its bytes) and matches
/// it to the project's documents. Nothing is written.
#[tauri::command]
pub async fn read_references(
    state: State<'_, AppState>,
    project: ProjectId,
    path: String,
) -> CmdResult<ReferencesRead> {
    let projects = state.projects.clone();
    super::off_thread(move || {
        let bibliography = kalamu_references::read(&read_file(&path)?)?;
        let documents = projects.project_documents(project)?;
        let references = &bibliography.references;
        let matching = kalamu_references::matched(references, &documents);
        let matches = preview(&projects, project, references, &documents, &matching)?;
        let document = |id: DocumentId| documents.iter().find(|d| d.id == id).map(brief);
        let reference = |i: usize| references.get(i).map(Reference::brief);
        Ok(ReferencesRead {
            format: bibliography.format,
            references: u32::try_from(references.len()).unwrap_or(u32::MAX),
            matches,
            several: matching
                .several
                .iter()
                .filter_map(|s| {
                    Some(SeveralReferences {
                        document: document(s.document)?,
                        references: s.references.iter().filter_map(|i| reference(*i)).collect(),
                        by: s.by,
                    })
                })
                .collect(),
            documents_alone: matching
                .documents_alone
                .iter()
                .filter_map(|id| document(*id))
                .collect(),
            references_alone: matching
                .references_alone
                .iter()
                .filter_map(|i| reference(*i))
                .collect(),
            set_aside: bibliography.set_aside,
        })
    })
    .await
}

/// Fills the descriptions of the matches the researcher ticked, keeping every part a document
/// already has; returns what was written, for `unfill_references`.
#[tauri::command]
pub fn fill_references(
    state: State<'_, AppState>,
    project: ProjectId,
    fills: Vec<Fill>,
) -> CmdResult<Vec<Filled>> {
    let filled = state.projects.fill_descriptions(project, &fills)?;
    let changed: Vec<DocumentId> = filled.iter().map(|f| f.document).collect();
    super::projects::refresh_provenance(
        &state,
        state.projects.sources_of(project, Some(&changed))?,
    );
    Ok(filled)
}

/// Takes back what `fill_references` wrote, where it is still as written; returns how many
/// documents changed.
#[tauri::command]
pub fn unfill_references(
    state: State<'_, AppState>,
    project: ProjectId,
    filled: Vec<Filled>,
) -> CmdResult<u32> {
    let changed = state.projects.unfill_descriptions(project, &filled)?;
    let documents: Vec<DocumentId> = filled.iter().map(|f| f.document).collect();
    super::projects::refresh_provenance(
        &state,
        state.projects.sources_of(project, Some(&documents))?,
    );
    Ok(changed)
}
