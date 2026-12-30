//! The text each document of a project is read in, one reading per document: what a concordance
//! counts and a draft's quotations are looked for in. Unlike a search, which may list a passage
//! once per reading, nothing here is counted twice: the reading is the one the researcher
//! prefers, or the only one, by the rule analyses follow ([`TiedResults::text_of`]).

use std::collections::{HashMap, HashSet};

use kalamu_core::dated::{Day, ReadDate, read_date};
use kalamu_core::{
    CollectionId, DescriptionField, Document, DocumentId, Job, JobId, Passage, Pick, ProjectId,
    SetupId, SourceDescription, SourceId, TEXT_TASKS, Task, TiedResults,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::passages::searched;
use crate::query::title_key;
use crate::{ReviewFilter, Search, SearchError};

/// Which of a project's documents are read, and in which text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TextScope {
    pub collection: Option<CollectionId>,
    pub tag: Option<String>,
    /// Only the documents dated from this date and to this one, each as a researcher writes it
    /// (`1985`, `mars 1985`). A document dated less closely is read when it may be of those days.
    pub from: Option<String>,
    pub to: Option<String>,
    /// The text of this task (a translation, say) rather than the document's own words.
    pub task: Option<Task>,
    pub review: ReviewFilter,
}

impl TextScope {
    /// The days chosen, from the first of `from` to the last of `to`.
    fn days(&self) -> Result<(Option<Day>, Option<Day>), SearchError> {
        let read = |written: &Option<String>| match written.as_deref().map(str::trim) {
            None | Some("") => Ok(None),
            Some(text) => match read_date(text) {
                ReadDate::Read(date) => Ok(Some(date)),
                _ => Err(SearchError::Date(text.to_string())),
            },
        };
        let (from, to) = (read(&self.from)?, read(&self.to)?);
        Ok((from.map(|d| d.from), to.map(|d| d.to)))
    }
}

/// A document named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NamedDocument {
    pub document_id: DocumentId,
    pub title: String,
}

/// What was read, so that a count is not taken for the whole project's.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TextCoverage {
    /// Documents in the collection, the tag and the dates chosen, or the whole project.
    pub documents: u32,
    /// Documents left out because no date can be read for them, where dates were chosen.
    pub undated: u32,
    /// Documents whose text was read.
    pub read: u32,
    /// Documents with no text yet.
    pub without_text: u32,
    /// Documents read more than once, no reading preferred: left out until one is.
    pub undecided: Vec<NamedDocument>,
    /// Pages or parts of the texts read that are missing: still to do, or failed.
    pub pieces_unread: u32,
}

pub(crate) type ResultKey = (JobId, SetupId, SourceId);

/// The documents read, in title order, and the result each is read in.
pub(crate) struct Texts {
    pub documents: Vec<Document>,
    defaults: SourceDescription,
    of: HashMap<ResultKey, Vec<usize>>,
    pub jobs: Vec<JobId>,
    pub coverage: TextCoverage,
    review: ReviewFilter,
}

impl Texts {
    /// The documents a passage is the text of, by their place in `documents`.
    pub fn documents_of(&self, key: ResultKey, reviewed: bool) -> &[usize] {
        let wanted = match self.review {
            ReviewFilter::Any => true,
            ReviewFilter::Reviewed => reviewed,
            ReviewFilter::NotReviewed => !reviewed,
        };
        match self.of.get(&key) {
            Some(documents) if wanted => documents,
            _ => &[],
        }
    }

    pub fn documents_of_passage(&self, passage: &Passage) -> &[usize] {
        let k = &passage.key;
        self.documents_of((k.job_id, k.setup_id, k.source_id), passage.reviewed)
    }

    /// A document's date as its description gives it, or its project's.
    pub fn date_text(&self, document: usize) -> Option<&str> {
        written_date(&self.documents[document], &self.defaults)
    }

    pub fn date(&self, document: usize) -> ReadDate {
        self.date_text(document)
            .map_or(ReadDate::Undated, read_date)
    }
}

pub(crate) fn written_date<'a>(
    document: &'a Document,
    defaults: &'a SourceDescription,
) -> Option<&'a str> {
    let own = document.source_description.get(&DescriptionField::Date);
    own.or_else(|| defaults.get(&DescriptionField::Date))
        .map(String::as_str)
}

impl Search {
    /// The texts of `scope`'s documents, the index brought up to date with them. `stop` and
    /// `progress` as for [`Search::search`].
    pub(crate) fn texts(
        &self,
        project: ProjectId,
        scope: &TextScope,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<Texts, SearchError> {
        self.check_project(project)?;
        let (from, to) = scope.days()?;
        let mut documents = self.documents_in(project, scope.collection, scope.tag.as_deref())?;
        let mut undated = 0;
        if from.is_some() || to.is_some() {
            let defaults = self.projects.project(project)?.source_defaults;
            documents.retain(|d| match written_date(d, &defaults).map(read_date) {
                Some(ReadDate::Read(date)) => {
                    from.is_none_or(|from| date.to >= from) && to.is_none_or(|to| date.from <= to)
                }
                _ => {
                    undated += 1;
                    false
                }
            });
        }
        let mut texts = self.texts_of(project, documents, scope.task, stop, progress)?;
        texts.review = scope.review;
        texts.coverage.undated = undated;
        Ok(texts)
    }

    /// The texts of these documents, whatever the review says of them.
    pub(crate) fn texts_of(
        &self,
        project: ProjectId,
        mut documents: Vec<Document>,
        task: Option<Task>,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<Texts, SearchError> {
        documents.sort_by_cached_key(|d| (title_key(&d.title), d.id));
        let ids: HashSet<DocumentId> = documents.iter().map(|d| d.id).collect();
        let tied = TiedResults::read(
            &self.projects.links(project)?,
            &self.projects.preferred(project)?,
            |d| ids.contains(&d),
            |id| self.jobs.job(id),
        )
        .map_err(SearchError::Jobs)?;
        let asked = task.map(|t| [t]);
        let tasks: &[Task] = asked.as_ref().map_or(&TEXT_TASKS[..], |t| &t[..]);

        // Every reading a document could be read in is brought up to date, since which one it
        // is depends on what each holds.
        let mut wanted: HashMap<JobId, HashSet<(SetupId, SourceId)>> = HashMap::new();
        for r in tied
            .all()
            .iter()
            .filter(|r| r.task.yields_text() && tasks.contains(&r.task))
        {
            wanted
                .entry(r.job_id)
                .or_default()
                .insert((r.setup_id, r.source_id));
        }
        let to_refresh: Vec<(&Job, &HashSet<(SetupId, SourceId)>)> = wanted
            .iter()
            .filter_map(|(id, results)| Some((tied.job(*id)?, results)))
            .collect();
        let refreshed = self.refresh(&to_refresh, stop, progress)?;
        let mut pieces: HashMap<ResultKey, (u32, u32)> = HashMap::new();
        for ((job, _), states) in to_refresh.iter().zip(refreshed) {
            for piece in states.iter().filter(|p| searched(job.task, &p.piece)) {
                let (read, unread) = pieces
                    .entry((piece.job_id, piece.setup_id, piece.source_id))
                    .or_default();
                if piece.status.is_finished() {
                    *read += 1;
                } else {
                    *unread += 1;
                }
            }
        }

        let mut coverage = TextCoverage {
            documents: documents.len() as u32,
            ..TextCoverage::default()
        };
        let mut of: HashMap<ResultKey, Vec<usize>> = HashMap::new();
        for (at, document) in documents.iter().enumerate() {
            let text = tied.text_of(document.id, tasks, |r| {
                pieces
                    .get(&(r.job_id, r.setup_id, r.source_id))
                    .is_some_and(|(read, _)| *read > 0)
            });
            match text {
                Pick::One(r) => {
                    let key = (r.job_id, r.setup_id, r.source_id);
                    of.entry(key).or_default().push(at);
                    coverage.read += 1;
                    coverage.pieces_unread += pieces.get(&key).map_or(0, |(_, unread)| *unread);
                }
                Pick::Several => coverage.undecided.push(NamedDocument {
                    document_id: document.id,
                    title: document.title.clone(),
                }),
                Pick::Nothing => coverage.without_text += 1,
            }
        }
        let mut jobs: Vec<JobId> = of.keys().map(|(job, _, _)| *job).collect();
        jobs.sort();
        jobs.dedup();
        Ok(Texts {
            defaults: self.projects.project(project)?.source_defaults,
            documents,
            of,
            jobs,
            coverage,
            review: ReviewFilter::Any,
        })
    }
}
