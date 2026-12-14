//! REFI-QDA project exports (#285 + whole-project #ethno): per-job (`qda_project`) and
//! whole-project (`project_qda`) with variables, cases, notes, collection sets and reconciled
//! theme codes ([`kalamu_core::qda`]). From what is stored only: nothing is sent, nothing changes.

use std::collections::BTreeMap;

use kalamu_core::qda::{
    self, Proposed, QdaCase, QdaDocument, QdaNote, QdaPassage, QdaProject, QdaSet, QdaVariable,
};
use kalamu_core::{
    DescriptionField, Field, Job, JobId, Memo, MemoTarget, SetupId, SourceId, StoreError, Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::{Engine, EngineError};

/// One project document handed to [`Engine::project_qda`] (the shell reads its metadata,
/// collections, tags and chosen analysis result without coupling `engine` to `projects`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectQdaDoc {
    pub title: String,
    pub metadata: BTreeMap<DescriptionField, String>,
    pub collections: Vec<String>,
    pub tags: Vec<String>,
    /// The chosen cited analysis (`themes` / interview analysis) when one exists for this document.
    pub analysis: Option<(JobId, SetupId, SourceId)>,
    /// Fallback readable text source when the document has not yet been analysed.
    pub fallback_text_source: Option<(JobId, SetupId, SourceId)>,
}

/// Whole-project REFI-QDA input built by the shell using `Projects` + `Dictionary`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectQdaInput {
    pub name: String,
    pub documents: Vec<ProjectQdaDoc>,
    pub memos: Vec<Memo>,
    /// Dictionary canonical labels keyed by `(field_key, raw_spelling)` -> canonical label.
    pub labels: BTreeMap<(String, String), String>,
}

impl Engine {
    /// Reads one document's text, provenance description and coded passages from a finished set-up.
    fn job_qda_document(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
        doc_title: Option<&str>,
        labels: &BTreeMap<(String, String), String>,
    ) -> Result<Option<QdaDocument>, EngineError> {
        let Some(setup) = job.setups.iter().find(|s| s.id == setup_id) else {
            return Ok(None);
        };
        let Some(source) = job.sources.iter().find(|s| s.id == source_id) else {
            return Ok(None);
        };
        let fields: &[Field] = setup
            .prompt
            .schema
            .as_ref()
            .map_or(&[], |s| s.fields.as_slice());
        let model = self
            .current_catalog()
            .models
            .iter()
            .find(|m| m.provider == setup.provider && m.id == setup.model)
            .map_or_else(|| setup.model.clone(), |m| m.name.clone());
        let preset = setup.prompt.preset_name.trim();
        let analysis = format!("Kalamu: {preset}");
        let pieces = self.store.source_pieces(job.id, setup_id, source_id)?;
        let corrections = self.store.source_corrections(job.id, setup_id, source_id)?;
        let mut mine: Vec<_> = pieces
            .iter()
            .filter(|p| p.status.is_finished() && !p.piece.is_window())
            .collect();
        mine.sort_by_key(|p| p.index);

        let mut answers = None;
        for piece in mine {
            if let Some(found) = self.store.answers(piece, &corrections)? {
                answers = Some(found);
                break;
            }
        }
        let Some(answers) = answers else {
            return Ok(None);
        };
        let checked = corrections.iter().any(|c| c.reviewed);
        let text = match self.own_text(source) {
            Ok(text) => text,
            Err(e) => {
                tracing::warn!(source = %source.file_name, error = %e, "text missing for QDA export");
                return Ok(None);
            }
        };
        let name = doc_title
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .or_else(|| {
                source
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
            })
            .map_or_else(|| stem(&source.file_name), String::from);
        let passages: Vec<QdaPassage> = qda::passages_with_labels(
            fields,
            &answers,
            Proposed {
                analysis: &analysis,
                model: &model,
                checked,
            },
            labels,
        );
        Ok(Some(QdaDocument {
            name,
            about: format!(
                "{}. Analysed in Kalamu by {model} with “{preset}”, {}.",
                source.file_name,
                if checked {
                    "checked by the researcher"
                } else {
                    "not checked by the researcher"
                }
            ),
            passages,
            text,
        }))
    }

    /// The analysis `setup_id` of the job `job_id` as a REFI-QDA project made by `origin`
    /// (`Kalamu` and its version): its documents in the job's order, each with the answers of its first
    /// piece read, corrected, and whether the researcher marked it as checked. A source with no
    /// answer, or whose text can no longer be read, is left out; the latter is logged.
    pub fn qda_project(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        origin: &str,
    ) -> Result<QdaProject, EngineError> {
        let job = self.store.job(job_id)?;
        if !job.setups.iter().any(|s| s.id == setup_id) {
            return Err(EngineError::Store(StoreError::NotFound));
        }
        let empty = BTreeMap::new();
        let mut documents = Vec::new();
        for source in &job.sources {
            if let Some(doc) = self.job_qda_document(&job, setup_id, source.id, None, &empty)? {
                documents.push(doc);
            }
        }
        Ok(QdaProject {
            name: job.name.clone(),
            made_at: Timestamp::now(),
            origin: origin.to_string(),
            documents,
            variables: Vec::new(),
            cases: Vec::new(),
            notes: Vec::new(),
            sets: Vec::new(),
        })
    }

    /// Exports an entire project as REFI-QDA: coded interview documents with reconciled dictionary
    /// theme labels, archival and fieldwork variables, one case per document, researcher analytic
    /// memos as `<Notes>`, and collections/tags as `<Sets>`.
    pub fn project_qda(
        &self,
        input: ProjectQdaInput,
        origin: &str,
    ) -> Result<QdaProject, EngineError> {
        let mut job_cache: BTreeMap<JobId, Job> = BTreeMap::new();
        let mut documents = Vec::new();
        let mut cases = Vec::new();
        let mut set_members: BTreeMap<(String, String, String), Vec<usize>> = BTreeMap::new();
        let mut used_fields: BTreeMap<DescriptionField, ()> = BTreeMap::new();

        for doc in &input.documents {
            let mut qda_doc = None;
            if let Some((job_id, setup_id, source_id)) = doc.analysis {
                let job = match job_cache.entry(job_id) {
                    std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(self.store.job(job_id)?)
                    }
                };
                qda_doc = self.job_qda_document(
                    job,
                    setup_id,
                    source_id,
                    Some(&doc.title),
                    &input.labels,
                )?;
            } else if let Some((job_id, setup_id, source_id)) = doc.fallback_text_source {
                let job = match job_cache.entry(job_id) {
                    std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(self.store.job(job_id)?)
                    }
                };
                if let Some(source) = job.sources.iter().find(|s| s.id == source_id)
                    && let Ok(text) = self.corrected_text(job_id, setup_id, source_id)
                    && !text.trim().is_empty()
                {
                    qda_doc = Some(QdaDocument {
                        name: doc.title.clone(),
                        about: format!(
                            "{}. Transcript exported without analysis.",
                            source.file_name
                        ),
                        passages: Vec::new(),
                        text,
                    });
                }
            }
            let Some(qda_doc) = qda_doc else {
                continue;
            };
            let idx = documents.len();
            documents.push(qda_doc);

            let mut values = Vec::new();
            for field in DescriptionField::ALL {
                if let Some(val) = doc
                    .metadata
                    .get(&field)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                {
                    used_fields.insert(field, ());
                    values.push((field.as_str().to_string(), val.to_string()));
                }
            }
            let case_name = doc
                .metadata
                .get(&DescriptionField::Interlocutor)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map_or_else(|| doc.title.clone(), |who| format!("{who} — {}", doc.title));
            cases.push(QdaCase {
                name: case_name,
                about: doc
                    .metadata
                    .get(&DescriptionField::Setting)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                source_indices: vec![idx],
                values,
            });

            for col in &doc.collections {
                set_members
                    .entry((
                        format!("collection:{col}"),
                        col.clone(),
                        "Project collection".into(),
                    ))
                    .or_default()
                    .push(idx);
            }
            for tag in &doc.tags {
                set_members
                    .entry((
                        format!("tag:{tag}"),
                        format!("Tag: {tag}"),
                        "Document tag".into(),
                    ))
                    .or_default()
                    .push(idx);
            }
        }

        let variables = DescriptionField::ALL
            .into_iter()
            .filter(|f| used_fields.contains_key(f))
            .map(|f| QdaVariable {
                key: f.as_str().to_string(),
                name: variable_label(f).to_string(),
                about: None,
            })
            .collect();

        let notes = input
            .memos
            .iter()
            .map(|m| {
                let target_prefix = match &m.target {
                    MemoTarget::Document { .. } => "Document memo",
                    MemoTarget::Theme { theme } => {
                        return QdaNote {
                            key: m.id.to_string(),
                            name: if m.title.is_empty() {
                                format!("Theme: {theme}")
                            } else {
                                format!("{} (Theme: {theme})", m.title)
                            },
                            body: m.body.clone(),
                            created_at: m.created_at,
                        };
                    }
                    MemoTarget::Quotation { .. } => "Quotation memo",
                };
                QdaNote {
                    key: m.id.to_string(),
                    name: if m.title.is_empty() {
                        target_prefix.to_string()
                    } else {
                        m.title.clone()
                    },
                    body: m.body.clone(),
                    created_at: m.created_at,
                }
            })
            .collect();

        let sets = set_members
            .into_iter()
            .map(|((key, name, about), source_indices)| QdaSet {
                key,
                name,
                about: Some(about),
                source_indices,
            })
            .collect();

        Ok(QdaProject {
            name: input.name,
            made_at: Timestamp::now(),
            origin: origin.to_string(),
            documents,
            variables,
            cases,
            notes,
            sets,
        })
    }
}

fn variable_label(field: DescriptionField) -> &'static str {
    match field {
        DescriptionField::Repository => "Repository",
        DescriptionField::Fonds => "Fonds",
        DescriptionField::Series => "Series",
        DescriptionField::File => "File",
        DescriptionField::Shelfmark => "Shelfmark",
        DescriptionField::Creator => "Creator",
        DescriptionField::Date => "Date",
        DescriptionField::Url => "URL",
        DescriptionField::Citation => "Citation",
        DescriptionField::Rights => "Rights",
        DescriptionField::Interlocutor => "Interlocutor",
        DescriptionField::InterlocutorRole => "Interlocutor role",
        DescriptionField::Site => "Site",
        DescriptionField::Setting => "Setting",
        DescriptionField::InterviewLanguages => "Interview languages",
        DescriptionField::Interpreter => "Interpreter",
        DescriptionField::Consent => "Consent",
        DescriptionField::InterviewNumber => "Interview number",
    }
}

/// A file's name without its extension: a frozen text's `.txt`.
fn stem(file_name: &str) -> String {
    std::path::Path::new(file_name).file_stem().map_or_else(
        || file_name.to_string(),
        |s| s.to_string_lossy().into_owned(),
    )
}
