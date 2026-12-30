//! Case × Theme matrix and cross-interview quotation inspection (#ethno): reads each
//! document's preferred (or newest) cited analysis with a `themes` field, maps theme names
//! through the project dictionary's canonical labels, and builds spreadsheets and evidence
//! lists without touching any result or calling a model.

use std::collections::{BTreeMap, HashMap};

use kalamu_core::analysis::{THEME_FROM_GUIDE, THEME_FROM_INTERVIEW};
use kalamu_core::{
    Anchor, CsvCells, DocumentId, FieldAnswer, FieldValue, JobId, ProjectId, SetupId, SourceId,
    Table,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod gather;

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

fn normalise_theme(raw: &str, labels: &BTreeMap<String, String>) -> Option<String> {
    let trimmed = kalamu_core::one_line(raw);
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
