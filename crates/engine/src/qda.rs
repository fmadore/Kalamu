//! One analysis that quotes the text, as a project for qualitative analysis software (#285):
//! each document the analysis read with the text it read, and each quotation of the
//! researcher's corrected answers as a passage coded under the analysis, the field and the
//! entry ([`kalamu_core::qda`]). From what is stored only: nothing is sent, nothing changes.

use kalamu_core::qda::{self, Proposed, QdaDocument, QdaProject};
use kalamu_core::{Field, JobId, SetupId, StoreError, Timestamp};

use crate::{Engine, EngineError};

impl Engine {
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
        let setup = job
            .setups
            .iter()
            .find(|s| s.id == setup_id)
            .ok_or(EngineError::Store(StoreError::NotFound))?;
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
        let pieces = self.store.pieces(job_id)?;
        let corrections = self.store.corrections(job_id)?;

        let mut documents = Vec::new();
        for source in &job.sources {
            let mut mine: Vec<_> = pieces
                .iter()
                .filter(|p| {
                    p.setup_id == setup_id
                        && p.source_id == source.id
                        && p.status.is_finished()
                        && !p.piece.is_window()
                })
                .collect();
            mine.sort_by_key(|p| p.index);
            let mut answers = None;
            for piece in mine {
                if let Some(found) = self.store.answers(piece, &corrections)? {
                    answers = Some(found);
                    break;
                }
            }
            let Some(answers) = answers else { continue };
            let text = match self.quotable_text(source) {
                Ok(quotable) => quotable.text,
                Err(reason) => {
                    tracing::warn!(job = %job_id, %reason, "a document's text could not be read for REFI-QDA");
                    continue;
                }
            };
            let checked = corrections
                .iter()
                .any(|c| c.setup_id == setup_id && c.source_id == source.id && c.reviewed);
            let name = source
                .title
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map_or_else(|| stem(&source.file_name), String::from);
            documents.push(QdaDocument {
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
                passages: qda::passages(
                    fields,
                    &answers,
                    Proposed {
                        analysis: &analysis,
                        model: &model,
                        checked,
                    },
                ),
                text,
            });
        }
        Ok(QdaProject {
            name: job.name.clone(),
            made_at: Timestamp::now(),
            origin: origin.to_string(),
            documents,
        })
    }
}

/// A file's name without its extension: a frozen text's `.txt`.
fn stem(file_name: &str) -> String {
    std::path::Path::new(file_name).file_stem().map_or_else(
        || file_name.to_string(),
        |s| s.to_string_lossy().into_owned(),
    )
}
