//! References from a bibliography file (#217) as both shells read them: a file exported from
//! Zotero read on this computer, matched to a project's documents and shown before anything is
//! written; the descriptions then filled, and taken back if asked. Reading and matching are
//! `kalamu-references`', the rule for what a fill writes `kalamu-projects`'; this file puts them
//! together. Nothing is sent anywhere, and the file's paths are not kept.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use kalamu_core::{
    Document, DocumentId, DocumentReference, JobId, ProjectError, ProjectId, SourceId,
};
use kalamu_projects::{Fill, Filled, Planned, Projects};
use kalamu_references::{
    BibliographyFormat, MatchedBy, Reference, ReferenceBrief, ReferenceError, SetAside,
};
use serde::Serialize;
use ts_rs::TS;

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

impl ReferenceMatch {
    /// Whether filling it would change anything: one that would not is never filled, and the
    /// preview does not offer it.
    pub fn fillable(&self) -> bool {
        self.plan.changes > 0
    }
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

/// A bibliography file not read, or descriptions not filled.
#[derive(Debug)]
pub enum NotFilled {
    /// The file could not be opened or read.
    File(std::io::Error),
    Reference(ReferenceError),
    Project(ProjectError),
}

impl From<ReferenceError> for NotFilled {
    fn from(e: ReferenceError) -> Self {
        Self::Reference(e)
    }
}

impl From<ProjectError> for NotFilled {
    fn from(e: ProjectError) -> Self {
        Self::Project(e)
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
fn read_file(path: &Path) -> Result<Vec<u8>, NotFilled> {
    let file = std::fs::File::open(path).map_err(NotFilled::File)?;
    let mut bytes = Vec::new();
    file.take(kalamu_references::MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(NotFilled::File)?;
    if bytes.len() as u64 > kalamu_references::MAX_BYTES {
        return Err(ReferenceError::TooLarge.into());
    }
    Ok(bytes)
}

/// The preview: the references matched to the documents, each with what it would fill.
fn preview(
    projects: &Projects,
    project: ProjectId,
    references: &[Reference],
    documents: &[Document],
    matching: &kalamu_references::Matching,
) -> Result<Vec<ReferenceMatch>, ProjectError> {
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
            reference: Some(DocumentReference {
                key: reference.key.clone(),
                csl: reference.csl_item(),
            }),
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

/// Reads the bibliography file at `path` (CSL JSON, BibTeX or RIS, told from its bytes) and
/// matches it to the project's documents. Nothing is written.
pub fn read(
    projects: &Projects,
    project: ProjectId,
    path: &Path,
) -> Result<ReferencesRead, NotFilled> {
    let bibliography = kalamu_references::read(&read_file(path)?)?;
    let documents = projects.project_documents(project)?;
    let references = &bibliography.references;
    let matching = kalamu_references::matched(references, &documents);
    let matches = preview(projects, project, references, &documents, &matching)?;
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
}

/// What to fill from a preview: the matches that change something, in the preview's order,
/// those of the documents in `only` when it is given (the app's ticks; every one the preview
/// starts with ticked when not).
pub fn fills(matches: &[ReferenceMatch], only: Option<&[DocumentId]>) -> Vec<Fill> {
    let only: Option<HashSet<&DocumentId>> = only.map(|ids| ids.iter().collect());
    let chosen = |id: &DocumentId| only.as_ref().is_none_or(|ids| ids.contains(id));
    matches
        .iter()
        .filter(|m| m.fillable() && chosen(&m.document.id))
        .map(|m| m.fill.clone())
        .collect()
}

/// The job sources whose provenance names documents a fill or its undoing changed, for the
/// shell to write again.
pub type Touched = Vec<(JobId, SourceId)>;

/// Fills the descriptions of `fills`, keeping every part a document already has; returns what
/// was written, to take back, and the job sources whose provenance names those documents, for
/// the shell to write again.
pub fn fill(
    projects: &Projects,
    project: ProjectId,
    fills: &[Fill],
) -> Result<(Vec<Filled>, Touched), ProjectError> {
    let filled = projects.fill_descriptions(project, fills)?;
    let changed: Vec<DocumentId> = filled.iter().map(|f| f.document).collect();
    let sources = projects.sources_of(project, Some(&changed))?;
    Ok((filled, sources))
}

/// Takes back what [`fill`] wrote, where it is still as written; returns how many documents
/// changed, and the job sources whose provenance names them.
pub fn unfill(
    projects: &Projects,
    project: ProjectId,
    filled: &[Filled],
) -> Result<(u32, Touched), ProjectError> {
    let changed = projects.unfill_descriptions(project, filled)?;
    let documents: Vec<DocumentId> = filled.iter().map(|f| f.document).collect();
    let sources = projects.sources_of(project, Some(&documents))?;
    Ok((changed, sources))
}

/// Forgets a document's reference, its description left as it is; whether it had one, and the
/// job sources whose provenance names it.
pub fn forget(
    projects: &Projects,
    project: ProjectId,
    document: DocumentId,
) -> Result<(bool, Touched), ProjectError> {
    let had = projects.forget_reference(project, document)?;
    let sources = projects.sources_of(project, Some(&[document]))?;
    Ok((had, sources))
}
