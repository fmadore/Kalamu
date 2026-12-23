//! One analysis's answers over a project's documents as a table for a spreadsheet, one row per
//! document, with the researcher's tags beside the model's answers (the screening table of
//! #51). An analysis whose question was asked again of documents added since is written with
//! the answers of every analysis that asked it alike, a document's newest answer counting, as
//! the table of documents shows them (`answered`); one asked under a prompt edited since is
//! never written with them (#241).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use kalamu_core::analysis::cited;
use kalamu_core::{
    CsvCells, Document, DocumentId, DocumentLink, Field, FieldAnswer, FieldValue, Job, JobId,
    JobReading, Project, ProjectError, ProjectId, Setup, SetupId, SourceId, StoreError, Table,
    Task,
};

use crate::answered::alike;
use crate::described::{CITATION_KEY, citation_key};
use crate::{Projects, missing};

impl Projects {
    /// One analysis's answers over the project's documents as a table for a spreadsheet: the
    /// document's title and file, each of its fields under the label the job froze (a choice's
    /// reason beside it when it asks for one, a field that cites the text as its quotations
    /// with where each stands), the analysis that gave the row's answer (`job_id`) and the
    /// prompt it froze (`prompt_fingerprint`), then the researcher's tags and, when a document has its reference, its
    /// citation key. One row per document
    /// it read, in title order, with the documents the same question was asked of again under
    /// the same prompt; a document none could read is left out. Guarded: the cells hold what a
    /// model wrote.
    pub fn answers_table(
        &self,
        project: ProjectId,
        job_id: JobId,
        setup_id: SetupId,
    ) -> Result<Table, ProjectError> {
        let Analysed {
            setup,
            documents: analysed,
            ..
        } = self.analysed_documents(project, job_id, setup_id)?;
        let fields: &[Field] = setup
            .prompt
            .schema
            .as_ref()
            .map_or(&[], |s| s.fields.as_slice());

        let mut headings = vec!["document".to_string(), "file".to_string()];
        for field in fields {
            headings.push(field.label.trim().to_string());
            if field.reason {
                headings.push(format!("{} (reason)", field.label.trim()));
            }
        }
        // What each row was read under: the analysis that gave its answer, and the prompt
        // that analysis froze (the same for every row, as runs under another are another table).
        headings.push("job_id".into());
        headings.push("prompt_fingerprint".into());
        headings.push("tags".into());
        let keyed = analysed.iter().any(|a| a.document.reference.is_some());
        if keyed {
            headings.push(CITATION_KEY.into());
        }

        let mut rows = Vec::new();
        for analysed in &analysed {
            let document = &analysed.document;
            let mut row = vec![document.title.clone(), document.source.file_name.clone()];
            for field in fields {
                let answer = analysed.answers.iter().find(|a| a.key == field.key);
                row.push(answer.map(cell).unwrap_or_default());
                if field.reason {
                    row.push(answer.and_then(|a| a.reason.clone()).unwrap_or_default());
                }
            }
            row.push(analysed.job.to_string());
            row.push(analysed.prompt.clone());
            row.push(document.tags.join("; "));
            if keyed {
                row.push(citation_key(document).unwrap_or_default().into());
            }
            rows.push(row);
        }
        Ok(Table {
            headings,
            rows,
            cells: CsvCells::Guarded,
        })
    }
}

/// One analysis over a project's documents: the project, the set-up asked, and each document
/// it read with its answers.
#[derive(Debug, Clone)]
pub struct Analysed {
    pub project: Project,
    pub setup: Setup,
    pub documents: Vec<AnalysedDocument>,
}

/// One document of a project with one analysis's corrected answers over it.
#[derive(Debug, Clone)]
pub struct AnalysedDocument {
    pub document: Document,
    /// The analysis whose answer stands for the document, its set-up and the prompt it froze.
    pub job: JobId,
    pub setup: SetupId,
    pub source: SourceId,
    pub prompt: String,
    pub answers: Vec<FieldAnswer>,
    /// The researcher marked the document's analysis as checked.
    pub checked: bool,
}

impl Projects {
    /// One analysis's corrected answers over a project's documents, in title order: for each
    /// document it read, the answer of this analysis or of the newest that asked its question
    /// alike, as [`Projects::answers_table`] writes them; with the set-up asked. A document none
    /// could read is left out.
    pub fn analysed_documents(
        &self,
        project: ProjectId,
        job_id: JobId,
        setup_id: SetupId,
    ) -> Result<Analysed, ProjectError> {
        let found = self.store.project(project).map_err(missing)?;
        let job = self.jobs.job(job_id).map_err(missing)?;
        let setup = job
            .setups
            .iter()
            .find(|s| s.id == setup_id)
            .ok_or(ProjectError::NotFound)?
            .clone();
        let links = self.store.links(project)?;
        let mut documents = self.store.documents(project)?;
        documents.sort_by_key(|d| (d.title.to_lowercase(), d.title.clone()));

        // The analyses read, newest first: this one, and those that asked its question alike.
        // Every job looked at is remembered, an analysis or not, so each is read once however
        // many documents link to it.
        let mut jobs: Vec<Job> = vec![job.clone()];
        let mut seen: HashSet<JobId> = HashSet::from([job.id]);
        for link in &links {
            if !seen.insert(link.job_id) {
                continue;
            }
            match self.jobs.job(link.job_id) {
                Ok(other) if other.task == Task::Analysis => jobs.push(other),
                Ok(_) | Err(StoreError::NotFound) => {}
                Err(e) => return Err(e.into()),
            }
        }
        jobs.sort_by_key(|j| std::cmp::Reverse(j.created_at));
        // Each job's links, and each job that asked alike read once: its pieces and
        // corrections, and the answers of every document tied to it, read together.
        let mut tied: HashMap<JobId, Vec<&DocumentLink>> = HashMap::new();
        for link in &links {
            tied.entry(link.job_id).or_default().push(link);
        }
        let mut readings: HashMap<JobId, JobReading> = HashMap::new();
        let mut read = Vec::new();
        for other in &jobs {
            for s in &other.setups {
                if s.id == setup_id || alike(s, &setup) {
                    let reading = match readings.entry(other.id) {
                        Entry::Occupied(known) => known.into_mut(),
                        Entry::Vacant(slot) => {
                            slot.insert(JobReading::read(self.jobs.as_ref(), other.id)?)
                        }
                    };
                    let sources = tied.get(&other.id).into_iter().flatten();
                    let answers = reading.first_answers_of(
                        self.jobs.as_ref(),
                        sources.map(|link| (s.id, link.source_id)),
                    )?;
                    read.push((other.id, s.id, s.prompt.short_fingerprint(), answers));
                }
            }
        }
        // A document's link to each job: the first, as the links are listed.
        let mut link_of: HashMap<(DocumentId, JobId), &DocumentLink> = HashMap::new();
        for link in &links {
            link_of
                .entry((link.document_id, link.job_id))
                .or_insert(link);
        }

        let mut out = Vec::new();
        for document in documents {
            for (job, setup, prompt, answers) in &read {
                let Some(link) = link_of.get(&(document.id, *job)) else {
                    continue;
                };
                if let Some(answers) = answers.get(&(*setup, link.source_id)).cloned() {
                    let checked = readings
                        .get(job)
                        .is_some_and(|r| r.any_reviewed(*setup, link.source_id));
                    out.push(AnalysedDocument {
                        job: *job,
                        setup: *setup,
                        source: link.source_id,
                        prompt: prompt.clone(),
                        answers,
                        checked,
                        document,
                    });
                    break;
                }
            }
        }
        Ok(Analysed {
            project: found,
            setup,
            documents: out,
        })
    }
}

/// An answer as one cell: a field that cites the text as its quotations, one per line, each
/// after its entry's first field when it has one and before where it stands (`page 2`, or a
/// speaker and a time); any other as on one line.
fn cell(answer: &FieldAnswer) -> String {
    let FieldValue::Cited(value) = &answer.value else {
        return answer.value.joined();
    };
    let mut lines = Vec::new();
    for entry in &value.entries {
        let name = entry.answers.first().map(|a| a.value.joined());
        for evidence in &entry.evidence {
            let mut line = match &name {
                Some(name) if !name.trim().is_empty() => format!("{name}: \"{}\"", evidence.quote),
                _ => format!("\"{}\"", evidence.quote),
            };
            let by = cited::said_by(evidence);
            if !by.is_empty() {
                line.push_str(&format!(" ({by})"));
            }
            lines.push(line);
        }
    }
    lines.join("\n")
}
