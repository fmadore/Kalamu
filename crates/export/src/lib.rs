//! Output formats. Each format is one [`Exporter`]; adding a format means adding a module and a
//! line in [`all`], nothing else.
//!
//! Exporters read stored results with the user's corrections applied, so changing format later
//! never calls a provider again.

mod alto;
mod breaks;
mod cited;
mod contents;
mod csv_export;
mod decisions;
mod docx;
mod emphasis;
mod geometry;
mod html_table;
mod json;
mod layout;
mod markdown;
mod page_xml;
mod qdpx;
mod records;
pub mod references;
mod report;
mod searchable_pdf;
mod subtitles;
mod table;
mod tei;
mod text;
mod timeline;
pub mod units;
mod word;

use kalamu_core::provenance::{ProvenanceImported, ProvenanceImportedOcr};
use kalamu_core::{ExportDocument, ExportFormat, Exporter};

pub use qdpx::qdpx;
pub use records::exceptions::{
    json_string as register_exceptions_json, table as register_exceptions_table,
};
pub use report::report_docx;
pub use table::{table_csv, table_xlsx};
pub use timeline::{Cue, cues, timeline};

/// Every exporter, in the order formats are offered.
pub fn all() -> Vec<Box<dyn Exporter>> {
    vec![
        Box::new(text::TextExporter),
        Box::new(markdown::MarkdownExporter),
        Box::new(docx::DocxExporter),
        Box::new(json::JsonExporter),
        Box::new(subtitles::SrtExporter),
        Box::new(subtitles::VttExporter),
        Box::new(csv_export::XlsxExporter),
        Box::new(csv_export::CsvExporter),
        Box::new(searchable_pdf::SearchablePdfExporter),
        Box::new(alto::AltoExporter),
        Box::new(page_xml::PageXmlExporter),
        Box::new(tei::TeiExporter),
        Box::new(references::BibtexExporter),
        Box::new(references::RisExporter),
        Box::new(references::CslJsonExporter),
    ]
}

pub fn exporter(format: ExportFormat) -> Option<Box<dyn Exporter>> {
    all().into_iter().find(|e| e.format() == format)
}

/// The label printed before each page or segment, or `None` when markers are off or there is
/// only one part. A page is named by the researcher's label when it has one (`f. 12v`), by its
/// number in the document otherwise (`Page 3`): the marker is for a person to read.
pub(crate) fn marker(doc: &ExportDocument, index: usize) -> Option<String> {
    if !doc.options.piece_markers || doc.parts.len() < 2 {
        return None;
    }
    let part = &doc.parts[index];
    match part.piece {
        kalamu_core::PieceRef::Page { .. } => Some(
            doc.source
                .page_label(&part.piece)
                .unwrap_or_else(|| format!("Page {}", part.piece.label())),
        ),
        kalamu_core::PieceRef::Chapter { .. } => Some(part.piece.label()),
        // Recordings and long texts are cut only to fit provider limits; the cuts mean nothing
        // to a reader.
        kalamu_core::PieceRef::Segment { .. }
        | kalamu_core::PieceRef::Whole
        | kalamu_core::PieceRef::Passage { .. }
        | kalamu_core::PieceRef::Turns { .. } => None,
    }
}

/// The text of one part as it should appear in a plain-text format: built from timed segments
/// when there are any (from the model, or read from `[hh:mm:ss]` markers in a transcript, so
/// times run from the start of the recording), otherwise the model's text as is.
///
/// `ExportPart::segments` are already relative to the start of the recording.
///
/// An analysis's text is its answers already set out as text, with the researcher's
/// corrections.
pub(crate) fn part_text(doc: &ExportDocument, index: usize) -> String {
    body_text(doc, index)
}

/// How the text came to be, as a file written for a person says it under its title: what read
/// it, with which model and prompt, or the file it was imported from.
pub(crate) fn made(doc: &ExportDocument) -> String {
    if let Some(imported) = &doc.provenance.imported {
        return imported_from(imported);
    }
    if let Some(imported) = &doc.provenance.imported_ocr {
        return imported_ocr_from(imported);
    }
    format!(
        "{} · {} · prompt: {}",
        doc.provenance.read_by(),
        doc.setup.model,
        doc.setup.prompt.preset_name
    )
}

fn imported_from(imported: &ProvenanceImported) -> String {
    let mut out = format!(
        "imported from {} subtitles",
        imported.captions.format.name()
    );
    if let Some(recording) = &imported.recording {
        out.push_str(&format!(" · recording: {}", recording.file_name));
    }
    out
}

pub(crate) fn imported_ocr_from(imported: &ProvenanceImportedOcr) -> String {
    let mut out = format!("imported from {}", imported.format.name());
    if let Some(creator) = &imported.creator {
        out.push_str(&format!(" ({creator})"));
    }
    if let Some(scan) = &imported.scan {
        out.push_str(&format!(" · scan: {}", scan.file_name));
    }
    out
}

/// What stands in a document's files for a piece that could not be read.
pub(crate) fn not_read(reason: &str) -> String {
    if reason.is_empty() {
        "[Not read]".into()
    } else {
        format!("[Not read: {reason}]")
    }
}

fn body_text(doc: &ExportDocument, index: usize) -> String {
    let part = &doc.parts[index];
    if let Some(reason) = &part.failed {
        return not_read(reason);
    }
    let parsed;
    let segments = if part.segments.is_empty() {
        let offset = match part.piece {
            kalamu_core::PieceRef::Segment { start_ms, .. } => start_ms,
            kalamu_core::PieceRef::Page { .. }
            | kalamu_core::PieceRef::Whole
            | kalamu_core::PieceRef::Passage { .. }
            | kalamu_core::PieceRef::Chapter { .. }
            | kalamu_core::PieceRef::Turns { .. } => {
                return part.text.trim().to_string();
            }
        };
        parsed = kalamu_core::timed::segments_from_text(&part.text, offset);
        if parsed.is_empty() {
            return part.text.trim().to_string();
        }
        &parsed
    } else {
        &part.segments
    };
    segments
        .iter()
        .map(|s| {
            let mut line = String::new();
            if doc.options.timestamps {
                line.push_str(&format!("[{}] ", kalamu_core::result::clock(s.start_ms)));
            }
            if doc.options.speaker_labels
                && let Some(speaker) = &s.speaker
            {
                line.push_str(&format!("{speaker}: "));
            }
            line.push_str(s.text.trim());
            line
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests;
