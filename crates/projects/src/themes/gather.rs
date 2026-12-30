//! The matrix gathered from what is stored: the analyses that asked for themes read once, the
//! one each document's themes are read in, then each theme's passages, document by document.

use std::collections::{BTreeMap, HashMap, HashSet};

use kalamu_core::analysis::CitedEntry;
use kalamu_core::{
    DescriptionField, Document, DocumentId, FieldAnswer, FieldKind, FieldValue, JobId, JobReading,
    ProjectError, ProjectId, Setup, SetupId, SourceId, Task, TiedResults,
};

use super::{
    ThemeCell, ThemeMatrix, ThemeMatrixDocument, ThemeQuotation, ThemeRow, answer_text, first_text,
    normalise_theme, resolve_entry_origin,
};
use crate::{Projects, missing};

/// The answers of each analysis that asked for themes, by set-up and source.
type Answered = HashMap<JobId, HashMap<(SetupId, SourceId), Vec<FieldAnswer>>>;

/// The analysis one document's themes are read in.
struct Reading<'a> {
    job_id: JobId,
    setup: &'a Setup,
    source_id: SourceId,
    answers: &'a [FieldAnswer],
}

impl Reading<'_> {
    fn value(&self, key: &str) -> Option<&FieldValue> {
        self.answers.iter().find(|a| a.key == key).map(|a| &a.value)
    }
}

impl Projects {
    /// Builds the Case × Theme matrix over all documents of `project`, mapping raw theme
    /// spellings through `theme_labels` (from the project's dictionary).
    pub fn theme_matrix(
        &self,
        project: ProjectId,
        theme_labels: &BTreeMap<String, String>,
    ) -> Result<ThemeMatrix, ProjectError> {
        self.store.project(project).map_err(missing)?;
        let mut documents = self.store.documents(project)?;
        let links = self.store.links(project)?;
        let preferred = self.store.preferred(project)?;
        let ids: HashSet<DocumentId> = documents.iter().map(|d| d.id).collect();
        let tied = TiedResults::read(
            &links,
            &preferred,
            |d| ids.contains(&d),
            |id| self.jobs.job(id),
        )?;
        let answered = self.answers_with_themes(&tied)?;
        documents.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.id.cmp(&b.id)));

        let mut gathered = Gathered {
            labels: theme_labels,
            by_theme: BTreeMap::new(),
            absent: BTreeMap::new(),
        };
        let mut rows = Vec::with_capacity(documents.len());
        for document in documents {
            let reading = reading_of(document.id, &tied, &answered);
            let absent = match &reading {
                Some(reading) => {
                    gathered.take_themes(&document, reading);
                    gathered.take_absent(document.id, reading)
                }
                None => Vec::new(),
            };
            rows.push(row(document, reading, absent));
        }
        Ok(ThemeMatrix {
            project_id: project,
            documents: rows,
            themes: in_order(gathered.by_theme),
            absent_guide_themes: gathered.absent,
        })
    }

    /// Each analysis that asked for themes, read once: its pieces and corrections, and the
    /// answers of every result tied to a document, read together.
    fn answers_with_themes(&self, tied: &TiedResults) -> Result<Answered, ProjectError> {
        let mut wanted: HashMap<JobId, Vec<(SetupId, SourceId)>> = HashMap::new();
        for result in tied.all().iter().filter(|r| r.task == Task::Analysis) {
            if asks_for_themes(tied, result.job_id, result.setup_id).is_some() {
                wanted
                    .entry(result.job_id)
                    .or_default()
                    .push((result.setup_id, result.source_id));
            }
        }
        let mut answered = Answered::with_capacity(wanted.len());
        for (job_id, results) in wanted {
            let reading = JobReading::read(self.jobs.as_ref(), job_id)?;
            answered.insert(
                job_id,
                reading.first_answers_of(self.jobs.as_ref(), results)?,
            );
        }
        Ok(answered)
    }
}

/// The set-up of a job, when it asks for themes cited from the text.
fn asks_for_themes(tied: &TiedResults, job: JobId, setup: SetupId) -> Option<&Setup> {
    let setup = tied.job(job)?.setups.iter().find(|s| s.id == setup)?;
    let schema = setup.prompt.schema.as_ref()?;
    schema
        .fields
        .iter()
        .any(|f| f.key == "themes" && matches!(f.kind, FieldKind::Cited { .. }))
        .then_some(setup)
}

/// The analysis a document's themes are read in: the researcher's preferred one if it asks for
/// themes and answered, otherwise the newest that does.
fn reading_of<'a>(
    document: DocumentId,
    tied: &'a TiedResults,
    answered: &'a Answered,
) -> Option<Reading<'a>> {
    let mut candidates: Vec<_> = tied.of(document, Task::Analysis).collect();
    candidates.sort_by_key(|r| {
        let created = tied.job(r.job_id).map(|j| j.created_at.0).unwrap_or(0);
        (std::cmp::Reverse(r.preferred), std::cmp::Reverse(created))
    });
    candidates.into_iter().find_map(|r| {
        let setup = asks_for_themes(tied, r.job_id, r.setup_id)?;
        let answers = answered.get(&r.job_id)?.get(&(r.setup_id, r.source_id))?;
        Some(Reading {
            job_id: r.job_id,
            setup,
            source_id: r.source_id,
            answers,
        })
    })
}

/// What the documents said, by theme.
struct Gathered<'a> {
    labels: &'a BTreeMap<String, String>,
    by_theme: BTreeMap<String, BTreeMap<DocumentId, ThemeCell>>,
    /// The guide's themes that some documents do not speak of, with those documents.
    absent: BTreeMap<String, Vec<DocumentId>>,
}

impl Gathered<'_> {
    /// The guide's themes `document` does not speak of, noted as such.
    fn take_absent(&mut self, document: DocumentId, reading: &Reading) -> Vec<String> {
        let Some(FieldValue::List(items)) = reading.value("guide_themes_not_found") else {
            return Vec::new();
        };
        let mut absent = Vec::new();
        for theme in items
            .iter()
            .filter_map(|item| normalise_theme(item, self.labels))
        {
            let documents = self.absent.entry(theme.clone()).or_default();
            if !documents.contains(&document) {
                documents.push(document);
            }
            absent.push(theme);
        }
        absent
    }

    /// The passages `document` gives each theme it speaks of.
    fn take_themes(&mut self, document: &Document, reading: &Reading) {
        let Some(FieldValue::Cited(cited)) = reading.value("themes") else {
            return;
        };
        for entry in &cited.entries {
            self.take_entry(document, reading, entry);
        }
    }

    fn take_entry(&mut self, document: &Document, reading: &Reading, entry: &CitedEntry) {
        let named = answer_text(&entry.answers, "name")
            .or_else(|| entry.answers.first().and_then(first_text));
        let Some(theme) = named.and_then(|name| normalise_theme(name, self.labels)) else {
            return;
        };
        let description = answer_text(&entry.answers, "description")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let origin = resolve_entry_origin(answer_text(&entry.answers, "origin"), entry.added);
        let cell = self
            .by_theme
            .entry(theme.clone())
            .or_default()
            .entry(document.id)
            .or_default();
        if !cell.origins.contains(&origin) {
            cell.origins.push(origin);
        }
        if let Some(description) = &description
            && !cell.descriptions.contains(description)
        {
            cell.descriptions.push(description.clone());
        }
        for passage in &entry.evidence {
            cell.count += 1;
            cell.quotations.push(ThemeQuotation {
                document_id: document.id,
                document_name: document.title.clone(),
                job_id: reading.job_id,
                setup_id: reading.setup.id,
                source_id: reading.source_id,
                field_key: "themes".into(),
                origin,
                theme: theme.clone(),
                description: description.clone(),
                words: passage.quote.clone(),
                speaker: passage.speaker.clone(),
                speakers: passage.speakers.clone(),
                turn: passage.turn,
                end_turn: passage.end_turn,
                start_ms: passage.start_ms,
                end_ms: passage.end_ms,
                anchor: passage.anchor.clone(),
            });
        }
    }
}

/// A document's row, with the analysis it was read in, if any.
fn row(
    document: Document,
    reading: Option<Reading>,
    absent_guide_themes: Vec<String>,
) -> ThemeMatrixDocument {
    let described = |f: DescriptionField| {
        document
            .source_description
            .get(&f)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    ThemeMatrixDocument {
        id: document.id,
        interlocutor: described(DescriptionField::Interlocutor),
        site: described(DescriptionField::Site),
        date: described(DescriptionField::Date),
        title: document.title,
        tags: document.tags,
        job_id: reading.as_ref().map(|r| r.job_id),
        setup_id: reading.as_ref().map(|r| r.setup.id),
        setup_label: reading.as_ref().map(|r| r.setup.label.clone()),
        source_id: reading.map(|r| r.source_id),
        absent_guide_themes,
    }
}

/// The themes that most documents speak of first, then those with the most passages.
fn in_order(by_theme: BTreeMap<String, BTreeMap<DocumentId, ThemeCell>>) -> Vec<ThemeRow> {
    let mut themes: Vec<ThemeRow> = by_theme
        .into_iter()
        .map(|(name, cells)| ThemeRow {
            name,
            document_count: cells.len() as u32,
            quotation_count: cells.values().map(|c| c.count).sum(),
            cells,
        })
        .collect();
    themes.sort_by(|a, b| {
        b.document_count
            .cmp(&a.document_count)
            .then_with(|| b.quotation_count.cmp(&a.quotation_count))
            .then_with(|| a.name.cmp(&b.name))
    });
    themes
}
