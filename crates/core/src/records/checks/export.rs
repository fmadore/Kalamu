//! Pure table and JSON projection for [`RegisterCheckReport`], shared by the CSV/XLSX/JSON
//! exporters (`kalamu-export`), the desktop shell (`src-tauri`) and `kalamu-cli`.

use serde_json::{Value, json};

use crate::{
    CheckRowRef, CheckView, CsvCells, FindingCategory, FindingKind, FindingStatus,
    RegisterCheckReport, Table, each_once,
};

pub const EXCEPTIONS_SCHEMA: &str = "kalamu-register-checks";
pub const EXCEPTIONS_SCHEMA_VERSION: u32 = 1;

/// One row per register check finding, ready for CSV (guarded) or an Excel workbook.
pub fn exceptions_table(report: &RegisterCheckReport) -> Table {
    let headings: Vec<String> = [
        "key",
        "status",
        "category",
        "kind",
        "rule_id",
        "rule",
        "rule_version",
        "view",
        "group",
        "observed",
        "expected",
        "files",
        "pages",
        "page_labels",
        "rows",
        "related_pages",
        "related_rows",
        "reading_version",
        "decision_note",
        "decided_at",
    ]
    .map(String::from)
    .to_vec();

    let rows = report
        .findings
        .iter()
        .map(|f| {
            let status = match f.status {
                FindingStatus::Open => "open",
                FindingStatus::Acknowledged => "acknowledged",
                FindingStatus::Deferred => "deferred",
            };
            let category = match f.category {
                FindingCategory::RuleBroken => "rule_broken",
                FindingCategory::IncompleteInput => "incomplete_input",
            };
            let kind = kind_name(f.kind);
            let view = match f.source_view {
                CheckView::OriginalRows => "original_rows",
                CheckView::JoinedEntries => "joined_entries",
            };
            let files = each_once(f.primary_rows.iter().map(|r| r.file_name.clone())).join("; ");
            let pages = pages_text(&f.primary_rows);
            let page_labels =
                each_once(f.primary_rows.iter().filter_map(|r| r.page_label.clone())).join("; ");
            let row_nums = rows_text(&f.primary_rows);
            let related_pages = pages_text(&f.related_rows);
            let related_rows = rows_text(&f.related_rows);
            let note = f
                .decision
                .as_ref()
                .map(|d| d.note.clone())
                .unwrap_or_default();
            let decided_at = f
                .decision
                .as_ref()
                .map(|d| d.decided_at.0.to_string())
                .unwrap_or_default();
            vec![
                f.key.clone(),
                status.into(),
                category.into(),
                kind.into(),
                f.rule_id.clone(),
                f.rule_label.clone(),
                f.rule_version.to_string(),
                view.into(),
                f.group.clone().unwrap_or_default(),
                f.observed.clone(),
                f.expected.clone().unwrap_or_default(),
                files,
                pages,
                page_labels,
                row_nums,
                related_pages,
                related_rows,
                f.reading_version.clone(),
                note,
                decided_at,
            ]
        })
        .collect();

    Table {
        headings,
        rows,
        cells: CsvCells::Guarded,
    }
}

/// JSON value for the register check report embedded in a result JSON or written standalone.
pub fn exceptions_json_value(report: &RegisterCheckReport) -> Value {
    json!({
        "schema": EXCEPTIONS_SCHEMA,
        "schema_version": EXCEPTIONS_SCHEMA_VERSION,
        "job_id": report.job_id,
        "setup_id": report.setup_id,
        "setup_label": report.setup_label,
        "check_set": report.check_set,
        "preview": report.preview,
        "counts": report.counts,
        "findings": report.findings,
    })
}

/// Standalone pretty-printed JSON report string.
pub fn exceptions_json(report: &RegisterCheckReport) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&exceptions_json_value(report))
}

fn pages_text(refs: &[CheckRowRef]) -> String {
    each_once(refs.iter().map(|r| r.piece.label())).join("; ")
}

fn rows_text(refs: &[CheckRowRef]) -> String {
    refs.iter()
        .filter_map(|r| r.row_index.map(|i| (i + 1).to_string()))
        .collect::<Vec<_>>()
        .join("; ")
}

fn kind_name(kind: FindingKind) -> &'static str {
    match kind {
        FindingKind::MissingRequired => "missing_required",
        FindingKind::DisallowedValue => "disallowed_value",
        FindingKind::DuplicateKey => "duplicate_key",
        FindingKind::SequenceGap => "sequence_gap",
        FindingKind::SequenceRepeat => "sequence_repeat",
        FindingKind::SubtotalMismatch => "subtotal_mismatch",
        FindingKind::UnreadPage => "unread_page",
        FindingKind::MissingKeyCell => "missing_key_cell",
        FindingKind::UnparseableNumber => "unparseable_number",
        FindingKind::MissingSubtotalInput => "missing_subtotal_input",
        FindingKind::MissingColumn => "missing_column",
    }
}
