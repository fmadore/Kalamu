//! The selection manifest (#671): a selection handed on, as its record keeps it, written for a
//! colleague to set beside the job made of it. The JSON is the whole record; the table has one
//! row per document of the selection, those left out included, with what was decided and by
//! whom, what it was read from, and the job and source that read it, as `provenance.json` names
//! them. No path of this computer is in either.

use kalamu_core::decision::Said;
use kalamu_core::{
    AskedOf, DecidedBy, Handoff, HandoffCounts, HandoffDocument, HandoffInput, InputFrom, JobId,
    Outcome, ProjectError, SourceId, Table, TagDecision, Timestamp,
};
use serde::Serialize;

use crate::{Projects, missing};

impl Projects {
    /// The manifest of a selection handed on.
    pub fn selection_manifest(&self, handoff: Handoff) -> Result<SelectionManifest, ProjectError> {
        let project = self.store.project(handoff.project_id).map_err(missing)?;
        Ok(SelectionManifest::new(
            handoff,
            project.name,
            Timestamp::now(),
        ))
    }
}

/// A selection handed on, as its manifest writes it.
#[derive(Debug, Clone, Serialize)]
pub struct SelectionManifest {
    pub format: &'static str,
    pub version: u32,
    pub project_name: String,
    pub exported_at: Timestamp,
    /// How the documents of the selection divide.
    pub counts: HandoffCounts,
    pub selection: Handoff,
}

/// The CSV's columns, in order.
const COLUMNS: [&str; 28] = [
    "document_id",
    "document",
    "file",
    "file_sha256",
    "outcome",
    "why",
    "decision",
    "decided_by",
    "decision_record",
    "answer",
    "answer_probability",
    "answered_by_job",
    "changed_since_answer",
    "read_from",
    "reading_job_id",
    "reading_job_name",
    "reading_task",
    "reading_model",
    "reading_setup_id",
    "reading_source_id",
    "input_file",
    "input_sha256",
    "pages_missing",
    "pages_prepared",
    "job_id",
    "source_id",
    "readings_to_choose_from",
    "approved_at",
];

impl SelectionManifest {
    pub fn new(selection: Handoff, project_name: String, exported_at: Timestamp) -> Self {
        Self {
            format: "kalamu-selection-manifest",
            version: 1,
            project_name,
            exported_at,
            counts: HandoffCounts::of(&selection.documents),
            selection,
        }
    }

    pub fn json(&self) -> Result<String, ProjectError> {
        serde_json::to_string_pretty(self).map_err(|e| ProjectError::Export(e.to_string()))
    }

    /// One row per document, for a spreadsheet.
    pub fn table(&self) -> Table {
        let approved = self.selection.approved_at.utc_date_time();
        let rows = self
            .selection
            .documents
            .iter()
            .map(|d| self.row(d, &approved))
            .collect();
        Table {
            headings: COLUMNS.iter().map(|c| (*c).to_string()).collect(),
            rows,
            cells: Default::default(),
        }
    }

    fn row(&self, d: &HandoffDocument, approved: &str) -> Vec<String> {
        let (answer, probability) = said(d.asked.as_ref());
        let (job, source) = read_by(self.selection.job_id, &d.outcome).unzip();
        let input = d.outcome.input();
        let mut row = vec![
            d.document_id.to_string(),
            d.title.clone(),
            d.file_name.clone(),
            d.sha256.clone(),
            d.outcome.as_str().to_string(),
            match &d.outcome {
                Outcome::CannotRead { why } => why.as_str().to_string(),
                _ => String::new(),
            },
            match d.decision {
                Some(TagDecision::Keep) => "keep",
                Some(TagDecision::SetAside) => "set_aside",
                Some(TagDecision::Both) => "both",
                None => "",
            }
            .to_string(),
            match d.decided_by {
                Some(DecidedBy::Hand) => "hand",
                Some(DecidedBy::Sort { .. }) => "thresholds",
                Some(DecidedBy::Named) => "named",
                None => "",
            }
            .to_string(),
            match d.decided_by {
                Some(DecidedBy::Sort { memo_id }) => memo_id.to_string(),
                _ => String::new(),
            },
            answer,
            probability,
            d.asked
                .as_ref()
                .map(|a| a.job_id().to_string())
                .unwrap_or_default(),
            match &d.asked {
                Some(asked) if asked.answered() => if d.changed { "yes" } else { "no" }.to_string(),
                _ => String::new(),
            },
        ];
        row.extend(read_from(input));
        row.extend([
            job.map(|j| j.to_string()).unwrap_or_default(),
            source.map(|s| s.to_string()).unwrap_or_default(),
            match &d.outcome {
                Outcome::NoReadingChosen { readings } => readings
                    .iter()
                    .filter_map(|r| match r {
                        InputFrom::Reading { job_id, .. } => Some(job_id.to_string()),
                        InputFrom::File => None,
                    })
                    .collect::<Vec<_>>()
                    .join("; "),
                _ => String::new(),
            },
            approved.to_string(),
        ]);
        row
    }
}

/// The job and source that read a document that went forward: this selection's job, or an
/// earlier one's for a document it had already given.
fn read_by(job: JobId, outcome: &Outcome) -> Option<(JobId, SourceId)> {
    match outcome {
        Outcome::Reads { source_id, .. } => Some((job, *source_id)),
        Outcome::ReadBefore {
            job_id, source_id, ..
        } => Some((*job_id, *source_id)),
        _ => None,
    }
}

/// A model's answer in a word, and its probability where it gave one.
fn said(asked: Option<&AskedOf>) -> (String, String) {
    let number = |p: f64| format!("{p:.4}");
    match asked {
        Some(AskedOf::Answer { value, .. }) => (value.clone(), String::new()),
        Some(AskedOf::Decision { said, .. }) => match said {
            Said::YesNo { answer, yes, .. } => {
                (if *answer { "yes" } else { "no" }.into(), number(*yes))
            }
            Said::Choice {
                option,
                probability,
                ..
            } => (option.clone(), number(*probability)),
            Said::Scale {
                level, probability, ..
            } => (level.to_string(), number(*probability)),
        },
        Some(AskedOf::Failed { .. }) => ("(not answered)".into(), String::new()),
        Some(AskedOf::Waiting { .. }) => ("(not read yet)".into(), String::new()),
        None => Default::default(),
    }
}

/// The columns that say what the job was given: from `read_from` to `pages_prepared`.
fn read_from(input: Option<&HandoffInput>) -> Vec<String> {
    let Some(input) = input else {
        return vec![String::new(); 11];
    };
    let mut row = match &input.from {
        InputFrom::File => {
            let mut row = vec![String::new(); 7];
            row[0] = "file".into();
            row
        }
        InputFrom::Reading {
            job_id,
            setup_id,
            source_id,
            job_name,
            task,
            model,
        } => vec![
            "reading".into(),
            job_id.to_string(),
            job_name.clone(),
            task.as_str().to_string(),
            model.clone(),
            setup_id.to_string(),
            source_id.to_string(),
        ],
    };
    row.extend([
        input.file_name.clone(),
        input.sha256.clone(),
        input
            .missing
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("; "),
        input.prepared.clone().unwrap_or_default(),
    ]);
    row
}
