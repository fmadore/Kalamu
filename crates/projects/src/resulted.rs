//! A document's result for a task, as an export profile's columns read it (#55): the one the
//! researcher preferred or, where none is preferred, the only one there is. With several and
//! none preferred, none: the app never chooses between readings. Written from a comparison
//! table (#675), an analysis is the one the table shows. Read from the job store with
//! the researcher's corrections and speakers' names applied; nothing is read again.

use std::collections::{HashMap, HashSet};

use kalamu_core::analysis::latest_labels;
use kalamu_core::{
    DocumentId, FieldValue, Job, JobId, JobReading, Labels, Pick, PieceState, ProfileValue,
    ProjectError, ProjectId, SetupId, SourceId, SpeakerIndex, StoreError, Task, TiedResult,
    TiedResults,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::profiled::Cell;
use crate::{AnswerMatrix, MatrixState, Projects};

/// What a job holds that a profile's columns read, read once for every document of an export.
struct JobRead {
    reading: JobReading,
    speakers: SpeakerIndex,
}

/// What an export's documents were read into, gathered once.
pub(crate) struct Results {
    tied: TiedResults,
    jobs: HashMap<JobId, JobRead>,
    /// The analyses a comparison table shows of each document, in its order, when it is what is
    /// written: they stand whatever is preferred.
    shown: Option<HashMap<DocumentId, Vec<ResultKey>>>,
}

type ResultKey = (JobId, SetupId, SourceId);

/// One result: a set-up of a job over the document's source.
#[derive(Clone, Copy)]
struct Chosen<'a> {
    job: &'a Job,
    read: &'a JobRead,
    setup_id: SetupId,
    source_id: SourceId,
}

impl Chosen<'_> {
    /// Its pages or segments, in reading order: a long text's parts stand behind the whole
    /// that brought them together.
    fn pieces(&self) -> impl Iterator<Item = &PieceState> {
        self.read.reading.of(self.setup_id, self.source_id)
    }

    fn status(&self) -> &'static str {
        let pieces = self.pieces().count();
        let reviewed = self
            .pieces()
            .filter(|p| self.read.reading.correction(p).is_some_and(|c| c.reviewed))
            .count();
        if reviewed == 0 {
            "not_reviewed"
        } else if reviewed == pieces {
            "reviewed"
        } else {
            "partly_reviewed"
        }
    }

    fn model(&self) -> String {
        self.job
            .setup(self.setup_id)
            .map(|s| s.model.clone())
            .unwrap_or_default()
    }

    /// The text of the pieces read, corrected, apart by a blank line.
    fn text(&self, jobs: &dyn kalamu_core::JobStore) -> Result<String, StoreError> {
        let mut parts = Vec::new();
        for piece in self.pieces() {
            let Some(text) = self.read.reading.text(jobs, piece, &self.read.speakers)? else {
                continue;
            };
            if !text.trim().is_empty() {
                parts.push(text.trim().to_string());
            }
        }
        Ok(parts.join(
            "

",
        ))
    }

    /// The answers given to a field, corrected, from every piece read.
    fn answers(
        &self,
        jobs: &dyn kalamu_core::JobStore,
        key: &str,
    ) -> Result<Vec<FieldValue>, StoreError> {
        let mut out = Vec::new();
        for piece in self.pieces() {
            if let Some(answers) = self.read.reading.answers(jobs, piece)? {
                out.extend(
                    answers
                        .into_iter()
                        .filter(|a| a.key == key)
                        .map(|a| a.value),
                );
            }
        }
        Ok(out)
    }
}

/// An answer's values as one cell: a list when any is a list (entries by their first field),
/// else the texts apart by a blank line.
fn answer_cell(values: Vec<FieldValue>) -> Cell {
    let mut texts = Vec::new();
    let mut items = Vec::new();
    let mut listed = false;
    for value in values {
        match value {
            FieldValue::Text(t) => {
                if !t.trim().is_empty() {
                    texts.push(t.trim().to_string());
                }
            }
            FieldValue::List(list) => {
                listed = true;
                items.extend(list);
            }
            FieldValue::Entries(entries) => {
                listed = true;
                items.extend(
                    entries
                        .iter()
                        .filter_map(|e| e.first().map(|a| a.value.joined())),
                );
            }
            // Entries that cite the text by their first field (a theme's name), as a group's,
            // and passages alone by their quotations.
            FieldValue::Cited(cited) => {
                listed = true;
                items.extend(cited.entries.iter().filter_map(|e| e.name()));
            }
        }
    }
    if listed {
        items.extend(texts);
        Cell::list(items)
    } else {
        Cell::text(texts.join("\n\n"))
    }
}

impl Results {
    fn chosen_of(&self, result: &TiedResult) -> Option<Chosen<'_>> {
        Some(Chosen {
            job: self.tied.job(result.job_id)?,
            read: self.jobs.get(&result.job_id)?,
            setup_id: result.setup_id,
            source_id: result.source_id,
        })
    }

    /// The result read for a document and a task, among those with a piece read.
    fn pick(&self, document: DocumentId, task: Task) -> Pick<'_> {
        self.tied.pick(document, task, |r| {
            self.chosen_of(r)
                .is_some_and(|c| c.pieces().any(|p| p.status.is_finished()))
        })
    }

    /// The result a profile's columns read for a document and a task: one, or as many analyses
    /// as a comparison table shows.
    fn chosen(&self, document: DocumentId, task: Task) -> Vec<Chosen<'_>> {
        if let Some(shown) = self.shown.as_ref().filter(|_| task == Task::Analysis) {
            let of = shown.get(&document).into_iter().flatten();
            return of
                .filter_map(|key| {
                    let mut tied = self.tied.of(document, task);
                    tied.find(|r| (r.job_id, r.setup_id, r.source_id) == *key)
                        .and_then(|r| self.chosen_of(r))
                })
                .collect();
        }
        match self.pick(document, task) {
            Pick::One(r) => self.chosen_of(r).into_iter().collect(),
            Pick::Several | Pick::Nothing => Vec::new(),
        }
    }

    /// The same results, a document's analyses being those `matrix` shows.
    pub(crate) fn those_shown(mut self, matrix: &AnswerMatrix) -> Self {
        let rows = matrix.rows.iter().map(|row| {
            let read = row.readings.iter().filter(|r| r.is(MatrixState::Read));
            let of = read.filter_map(|r| r.of.as_ref());
            let keys = of.map(|of| (of.job_id, of.setup_id, of.source_id));
            (row.document_id, keys.collect())
        });
        self.shown = Some(rows.collect());
        self
    }

    /// The result whose text a document is read in for `task`: its job, set-up and source;
    /// `Err(true)` when there are several and none is preferred, `Err(false)` when there is none.
    pub(crate) fn text_result(
        &self,
        document: DocumentId,
        task: Task,
    ) -> Result<(JobId, SetupId, SourceId), bool> {
        match self.pick(document, task) {
            Pick::One(r) => Ok((r.job_id, r.setup_id, r.source_id)),
            Pick::Several => Err(true),
            Pick::Nothing => Err(false),
        }
    }
}

impl Projects {
    /// The results of these documents of a project, read once for an export.
    pub(crate) fn results_of(
        &self,
        project: ProjectId,
        documents: &[DocumentId],
    ) -> Result<Results, ProjectError> {
        let documents: HashSet<DocumentId> = documents.iter().copied().collect();
        let tied = TiedResults::read(
            &self.store.links(project)?,
            &self.store.preferred(project)?,
            |d| documents.contains(&d),
            |id| self.jobs.job(id),
        )?;
        let mut jobs = HashMap::new();
        for job in tied.jobs() {
            jobs.insert(
                job.id,
                JobRead {
                    reading: JobReading::read(self.jobs.as_ref(), job.id)?,
                    speakers: self.jobs.speakers(job.id)?,
                },
            );
        }
        Ok(Results {
            tied,
            jobs,
            shown: None,
        })
    }

    /// A result column's cell for a document; `None` for a column that reads no result.
    pub(crate) fn result_cell(
        &self,
        results: &Results,
        value: &ProfileValue,
        document: DocumentId,
        labels: &Labels,
    ) -> Result<Option<Cell>, ProjectError> {
        let task = match value {
            ProfileValue::Status { task }
            | ProfileValue::Model { task }
            | ProfileValue::Text { task } => *task,
            ProfileValue::Answer { .. } | ProfileValue::Labelled { .. } => Task::Analysis,
            _ => return Ok(None),
        };
        let jobs = self.jobs.as_ref();
        // Of several analyses shown side by side, the first that says something in the column.
        for chosen in results.chosen(document, task) {
            let cell = match value {
                ProfileValue::Status { .. } => Cell::text(chosen.status().to_string()),
                ProfileValue::Model { .. } => Cell::text(chosen.model()),
                ProfileValue::Text { .. } => Cell::text(chosen.text(jobs)?),
                ProfileValue::Answer { key } => answer_cell(chosen.answers(jobs, key)?),
                ProfileValue::Labelled { key } => match answer_cell(chosen.answers(jobs, key)?) {
                    Cell::List(items) => Cell::list(labels.applied(key, &items)),
                    other => other,
                },
                _ => Cell::Missing,
            };
            if !matches!(cell, Cell::Missing) {
                return Ok(Some(cell));
            }
        }
        Ok(Some(Cell::Missing))
    }
}

/// A field the project's analyses answered, for a profile's column to name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerField {
    pub key: String,
    /// What the most recent analysis asking it calls it.
    pub label: String,
}

impl Projects {
    /// The fields the analyses tied to a project's documents asked, by key, in the order of
    /// their labels.
    pub fn answer_fields(&self, project: ProjectId) -> Result<Vec<AnswerField>, ProjectError> {
        self.store.project(project).map_err(crate::missing)?;
        let tied = TiedResults::read(
            &self.store.links(project)?,
            &[],
            |_| true,
            |id| self.jobs.job(id),
        )?;
        let fields = latest_labels(tied.jobs(), |_| true);
        let mut out: Vec<AnswerField> = fields
            .into_iter()
            .map(|(key, (_, label))| AnswerField { key, label })
            .collect();
        out.sort_by_key(|f| (f.label.to_lowercase(), f.key.clone()));
        Ok(out)
    }
}
