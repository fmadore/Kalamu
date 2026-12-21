//! Case × Theme matrix and cross-interview quotation inspection (#ethno): reads each
//! document's preferred (or newest) cited analysis with a `themes` field, maps theme names
//! through the project dictionary's canonical labels, and builds spreadsheets and evidence
//! lists without touching any result or calling a model.

use std::collections::{BTreeMap, HashMap};

use kalamu_core::analysis::{THEME_FROM_GUIDE, THEME_FROM_INTERVIEW};
use kalamu_core::{
    Anchor, CsvCells, DescriptionField, DocumentId, FieldAnswer, FieldKind, FieldValue, JobId,
    JobReading, ProjectError, ProjectId, Setup, SetupId, SourceId, Table, Task, TiedResults,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Projects, missing};

/// Where a coded theme came from in an interview analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ThemeOrigin {
    Guide,
    Interview,
    Added,
    Unknown,
}

impl ThemeOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Guide => "guide",
            Self::Interview => "interview",
            Self::Added => "added",
            Self::Unknown => "unknown",
        }
    }
}

/// One verbatim quotation backing a theme in one interview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeQuotation {
    pub document_id: DocumentId,
    pub document_name: String,
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub field_key: String,
    pub origin: ThemeOrigin,
    pub theme: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub description: Option<String>,
    pub words: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub speaker: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub speakers: Vec<String>,
    pub turn: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub end_turn: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub start_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub end_ms: Option<u64>,
    pub anchor: Anchor,
}

/// Evidence for one theme in one document (one cell of the Case × Theme matrix).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeCell {
    pub count: u32,
    pub origins: Vec<ThemeOrigin>,
    pub descriptions: Vec<String>,
    pub quotations: Vec<ThemeQuotation>,
}

/// One interview / case column in the matrix, with its fieldwork context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeMatrixDocument {
    pub id: DocumentId,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub interlocutor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub site: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub date: Option<String>,
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub job_id: Option<JobId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub setup_id: Option<SetupId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub setup_label: Option<String>,
    /// The source of the chosen analysis that is this document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source_id: Option<SourceId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub absent_guide_themes: Vec<String>,
}

/// One reconciled theme row across the project's documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeRow {
    pub name: String,
    pub document_count: u32,
    pub quotation_count: u32,
    pub cells: BTreeMap<DocumentId, ThemeCell>,
}

/// Whole-project Case × Theme comparison built from stored analyses and dictionary labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeMatrix {
    pub project_id: ProjectId,
    pub documents: Vec<ThemeMatrixDocument>,
    pub themes: Vec<ThemeRow>,
    pub absent_guide_themes: BTreeMap<String, Vec<DocumentId>>,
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
        let documents = self.store.documents(project)?;
        let links = self.store.links(project)?;
        let preferred = self.store.preferred(project)?;
        let doc_ids: HashMap<DocumentId, usize> = documents
            .iter()
            .enumerate()
            .map(|(i, d)| (d.id, i))
            .collect();
        let tied = TiedResults::read(
            &links,
            &preferred,
            |d| doc_ids.contains_key(&d),
            |id| self.jobs.job(id),
        )?;

        // Each analysis that asked for themes, read once: its pieces and corrections, and the
        // answers of every result tied to a document, read together.
        let mut wanted: HashMap<JobId, Vec<(SetupId, SourceId)>> = HashMap::new();
        for result in tied.all().iter().filter(|r| r.task == Task::Analysis) {
            let asks = tied
                .job(result.job_id)
                .and_then(|job| job.setups.iter().find(|s| s.id == result.setup_id))
                .is_some_and(has_themes);
            if asks {
                wanted
                    .entry(result.job_id)
                    .or_default()
                    .push((result.setup_id, result.source_id));
            }
        }
        let mut answered = HashMap::with_capacity(wanted.len());
        for (job_id, results) in wanted {
            let reading = JobReading::read(self.jobs.as_ref(), job_id)?;
            answered.insert(
                job_id,
                reading.first_answers_of(self.jobs.as_ref(), results)?,
            );
        }

        let mut doc_rows = Vec::with_capacity(documents.len());
        let mut by_theme: BTreeMap<String, BTreeMap<DocumentId, ThemeCell>> = BTreeMap::new();
        let mut absent_guide_themes: BTreeMap<String, Vec<DocumentId>> = BTreeMap::new();

        let mut docs_sorted = documents;
        docs_sorted.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.id.cmp(&b.id)));

        for doc in docs_sorted {
            let field_val = |f: DescriptionField| {
                doc.source_description
                    .get(&f)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(String::from)
            };
            let mut candidates: Vec<_> = tied.of(doc.id, Task::Analysis).collect();
            // Prefer the researcher's preferred result if it carries a `themes` field;
            // otherwise take the newest finished analysis that carries a `themes` field.
            candidates.sort_by_key(|r| {
                let created = tied.job(r.job_id).map(|j| j.created_at.0).unwrap_or(0);
                (std::cmp::Reverse(r.preferred), std::cmp::Reverse(created))
            });

            let mut chosen: Option<(JobId, SetupId, String, SourceId, Vec<FieldAnswer>)> = None;
            for cand in candidates {
                let Some(job) = tied.job(cand.job_id) else {
                    continue;
                };
                let Some(setup) = job.setups.iter().find(|s| s.id == cand.setup_id) else {
                    continue;
                };
                if !has_themes(setup) {
                    continue;
                }
                let answers = answered
                    .get(&job.id)
                    .and_then(|of| of.get(&(setup.id, cand.source_id)));
                if let Some(answers) = answers {
                    chosen = Some((
                        job.id,
                        setup.id,
                        setup.label.clone(),
                        cand.source_id,
                        answers.clone(),
                    ));
                    break;
                }
            }

            let mut absent = Vec::new();
            let mut meta = (None, None, None, None);
            if let Some((job_id, setup_id, setup_label, source_id, answers)) = chosen {
                meta = (
                    Some(job_id),
                    Some(setup_id),
                    Some(setup_label),
                    Some(source_id),
                );
                if let Some(FieldValue::List(items)) = answers
                    .iter()
                    .find(|a| a.key == "guide_themes_not_found")
                    .map(|a| &a.value)
                {
                    for item in items {
                        if let Some(theme) = normalise_theme(item, theme_labels) {
                            absent.push(theme.clone());
                            let docs = absent_guide_themes.entry(theme).or_default();
                            if !docs.contains(&doc.id) {
                                docs.push(doc.id);
                            }
                        }
                    }
                }
                if let Some(FieldValue::Cited(cited)) =
                    answers.iter().find(|a| a.key == "themes").map(|a| &a.value)
                {
                    for entry in &cited.entries {
                        let Some(raw_name) = answer_text(&entry.answers, "name")
                            .or_else(|| entry.answers.first().and_then(first_text))
                        else {
                            continue;
                        };
                        let Some(theme) = normalise_theme(raw_name, theme_labels) else {
                            continue;
                        };
                        let description = answer_text(&entry.answers, "description")
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        let origin = resolve_entry_origin(
                            answer_text(&entry.answers, "origin"),
                            entry.added,
                        );
                        let cell = by_theme
                            .entry(theme.clone())
                            .or_default()
                            .entry(doc.id)
                            .or_default();
                        if !cell.origins.contains(&origin) {
                            cell.origins.push(origin);
                        }
                        if let Some(desc) = &description
                            && !cell.descriptions.contains(desc)
                        {
                            cell.descriptions.push(desc.clone());
                        }
                        for ev in &entry.evidence {
                            cell.count += 1;
                            cell.quotations.push(ThemeQuotation {
                                document_id: doc.id,
                                document_name: doc.title.clone(),
                                job_id,
                                setup_id,
                                source_id,
                                field_key: "themes".into(),
                                origin,
                                theme: theme.clone(),
                                description: description.clone(),
                                words: ev.quote.clone(),
                                speaker: ev.speaker.clone(),
                                speakers: ev.speakers.clone(),
                                turn: ev.turn,
                                end_turn: ev.end_turn,
                                start_ms: ev.start_ms,
                                end_ms: ev.end_ms,
                                anchor: ev.anchor.clone(),
                            });
                        }
                    }
                }
            }

            doc_rows.push(ThemeMatrixDocument {
                id: doc.id,
                title: doc.title,
                interlocutor: field_val(DescriptionField::Interlocutor),
                site: field_val(DescriptionField::Site),
                date: field_val(DescriptionField::Date),
                tags: doc.tags,
                job_id: meta.0,
                setup_id: meta.1,
                setup_label: meta.2,
                source_id: meta.3,
                absent_guide_themes: absent,
            });
        }

        let mut themes: Vec<ThemeRow> = by_theme
            .into_iter()
            .map(|(name, cells)| {
                let document_count = cells.len() as u32;
                let quotation_count = cells.values().map(|c| c.count).sum();
                ThemeRow {
                    name,
                    document_count,
                    quotation_count,
                    cells,
                }
            })
            .collect();
        themes.sort_by(|a, b| {
            b.document_count
                .cmp(&a.document_count)
                .then_with(|| b.quotation_count.cmp(&a.quotation_count))
                .then_with(|| a.name.cmp(&b.name))
        });

        Ok(ThemeMatrix {
            project_id: project,
            documents: doc_rows,
            themes,
            absent_guide_themes,
        })
    }
}

/// The Case × Theme matrix as a spreadsheet table: one row per document with fieldwork columns
/// followed by quotation counts per reconciled theme.
pub fn theme_matrix_table(matrix: &ThemeMatrix) -> Table {
    let mut headings = vec![
        "document".to_string(),
        "interlocutor".to_string(),
        "site".to_string(),
        "date".to_string(),
        "tags".to_string(),
    ];
    for theme in &matrix.themes {
        headings.push(theme.name.clone());
    }
    let rows = matrix
        .documents
        .iter()
        .map(|doc| {
            let mut row = vec![
                doc.title.clone(),
                doc.interlocutor.clone().unwrap_or_default(),
                doc.site.clone().unwrap_or_default(),
                doc.date.clone().unwrap_or_default(),
                doc.tags.join("; "),
            ];
            for theme in &matrix.themes {
                let val = theme
                    .cells
                    .get(&doc.id)
                    .map(|c| {
                        if c.count == 0 {
                            "1".to_string()
                        } else {
                            c.count.to_string()
                        }
                    })
                    .unwrap_or_default();
                row.push(val);
            }
            row
        })
        .collect();
    Table {
        headings,
        rows,
        cells: CsvCells::Guarded,
    }
}

/// Every quotation across the project's Case × Theme matrix (optionally filtered to one theme)
/// as a flat spreadsheet table for qualitative coding and appendix export.
pub fn theme_quotations_table(matrix: &ThemeMatrix, theme_filter: Option<&str>) -> Table {
    let docs_by_id: HashMap<DocumentId, &ThemeMatrixDocument> =
        matrix.documents.iter().map(|d| (d.id, d)).collect();
    let headings = [
        "theme",
        "origin",
        "document",
        "interlocutor",
        "site",
        "speaker",
        "turn",
        "timecode",
        "quotation",
        "description",
    ]
    .map(String::from)
    .to_vec();
    let mut rows = Vec::new();
    for theme in &matrix.themes {
        if let Some(filter) = theme_filter
            && !theme.name.eq_ignore_ascii_case(filter.trim())
        {
            continue;
        }
        for cell in theme.cells.values() {
            for q in &cell.quotations {
                let doc = docs_by_id.get(&q.document_id);
                rows.push(vec![
                    theme.name.clone(),
                    q.origin.as_str().to_string(),
                    q.document_name.clone(),
                    doc.and_then(|d| d.interlocutor.clone()).unwrap_or_default(),
                    doc.and_then(|d| d.site.clone()).unwrap_or_default(),
                    format_speakers(&q.speakers, q.speaker.as_deref()),
                    format_turn(q.turn, q.end_turn),
                    q.start_ms.map(format_timecode).unwrap_or_default(),
                    q.words.clone(),
                    q.description.clone().unwrap_or_default(),
                ]);
            }
        }
    }
    Table {
        headings,
        rows,
        cells: CsvCells::Guarded,
    }
}

/// Whether a set-up asks for themes cited from the text.
fn has_themes(setup: &Setup) -> bool {
    setup.prompt.schema.as_ref().is_some_and(|s| {
        s.fields
            .iter()
            .any(|f| f.key == "themes" && matches!(f.kind, FieldKind::Cited { .. }))
    })
}

fn normalise_theme(raw: &str, labels: &BTreeMap<String, String>) -> Option<String> {
    let trimmed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if trimmed.is_empty() {
        return None;
    }
    Some(labels.get(&trimmed).cloned().unwrap_or(trimmed))
}

fn answer_text<'a>(answers: &'a [FieldAnswer], key: &str) -> Option<&'a str> {
    answers.iter().find(|a| a.key == key).and_then(first_text)
}

fn first_text(answer: &FieldAnswer) -> Option<&str> {
    match &answer.value {
        FieldValue::Text(s) => Some(s.as_str()),
        _ => None,
    }
}

fn resolve_entry_origin(raw: Option<&str>, added: bool) -> ThemeOrigin {
    if let Some(origin) = raw.map(str::trim).filter(|s| !s.is_empty()) {
        if origin.eq_ignore_ascii_case(THEME_FROM_GUIDE) || origin.eq_ignore_ascii_case("guide") {
            return ThemeOrigin::Guide;
        }
        if origin.eq_ignore_ascii_case(THEME_FROM_INTERVIEW)
            || origin.eq_ignore_ascii_case("interview")
        {
            return ThemeOrigin::Interview;
        }
        if origin.eq_ignore_ascii_case("added") {
            return ThemeOrigin::Added;
        }
    }
    if added {
        ThemeOrigin::Added
    } else {
        ThemeOrigin::Unknown
    }
}

fn format_speakers(speakers: &[String], single: Option<&str>) -> String {
    if !speakers.is_empty() {
        speakers.join(", ")
    } else {
        single.unwrap_or_default().to_string()
    }
}

fn format_turn(start: u32, end: Option<u32>) -> String {
    match end {
        Some(end) if end > start => format!("{start}-{end}"),
        _ => start.to_string(),
    }
}

fn format_timecode(ms: u64) -> String {
    let total_secs = ms / 1000;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours:02}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}
