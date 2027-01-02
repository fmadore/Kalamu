//! Human-readable and `--json` output for `kalamu-cli ocr`.

use kalamu_core::{Job, OcrXmlMatter, OcrXmlNote, ScanDoubt};
use kalamu_engine::{OcrXmlFound, OcrXmlLook, ScanLook};
use serde_json::json;

use crate::output::{Out, short};

/// Prints one file checked by `kalamu-cli ocr check`. Returns `true` when valid.
pub(super) fn look(look: &OcrXmlLook, out: Out) -> bool {
    match &look.found {
        OcrXmlFound::Parsed { preview } => {
            let mut summary = format!(
                "{}: {} ({} page(s), {} region(s), {} line(s))",
                look.file_name,
                preview.format.name(),
                preview.pages,
                preview.regions,
                preview.lines
            );
            if let Some(creator) = &preview.creator {
                summary.push_str(&format!(" · {creator}"));
            }
            if preview.right_to_left {
                summary.push_str(" · right-to-left");
            }
            out.say(
                summary,
                json!({
                    "event": "ocr_xml",
                    "path": look.path,
                    "file": look.file_name,
                    "ok": true,
                    "preview": preview,
                    "scan": look.scan,
                }),
            );
            if let Some(first) = &preview.first_line {
                out.note(format!("  first    {first}"));
            }
            if let Some(last) = &preview.last_line
                && preview.last_line != preview.first_line
            {
                out.note(format!("  last     {last}"));
            }
            for note in &preview.notes {
                out.note(format!("  note     {}", note_words(note)));
            }
            if let Some(s) = &look.scan {
                out.note(format!("  scan     {}", scan(s)));
            }
            true
        }
        OcrXmlFound::Refused(refused) => {
            out.say(
                format!("{}: refused ({refused})", look.file_name),
                json!({
                    "event": "ocr_xml",
                    "path": look.path,
                    "file": look.file_name,
                    "ok": false,
                    "refused": refused,
                }),
            );
            false
        }
        OcrXmlFound::Unreadable { reason } => {
            out.say(
                format!(
                    "{}: unreadable ({})",
                    look.file_name,
                    reason.detail.as_deref().unwrap_or(&reason.id)
                ),
                json!({
                    "event": "ocr_xml",
                    "path": look.path,
                    "file": look.file_name,
                    "ok": false,
                    "reason": reason,
                }),
            );
            false
        }
    }
}

/// Prints a newly imported job and its placed OCR XML sources.
pub(super) fn imported(job: &Job, out: Out) {
    out.say(
        format!(
            "imported {} “{}” ({} document(s))",
            short(job.id),
            job.name,
            job.sources.len()
        ),
        json!({
            "event": "imported",
            "job": job.id,
            "name": job.name,
            "documents": job.sources.len(),
        }),
    );
    for source in &job.sources {
        let Some(ocr) = source.imported_ocr.as_deref() else {
            continue;
        };
        let paired = ScanLook::paired_with(source);
        let mut line = format!(
            "  {} · {} ({} page(s), {} region(s), {} line(s))",
            source.file_name,
            ocr.format.name(),
            ocr.pages.len(),
            ocr.total_regions(),
            ocr.total_lines()
        );
        if let Some(s) = &paired {
            line.push_str(&format!(" · scan: {}", scan(s)));
        }
        out.say(
            line,
            json!({
                "event": "ocr_xml",
                "job": job.id,
                "source": source.id,
                "file": source.file_name,
                "format": ocr.format,
                "pages": ocr.pages.len(),
                "regions": ocr.total_regions(),
                "lines": ocr.total_lines(),
                "creator": ocr.creator,
                "scan": paired,
            }),
        );
    }
}

pub(crate) fn scan(scan: &ScanLook) -> String {
    let mut out = scan.file_name.clone();
    if let Some(n) = scan.page_count {
        out.push_str(&format!(" ({n} page(s))"));
    }
    if !scan.doubts.is_empty() {
        let parts: Vec<String> = scan.doubts.iter().map(doubt_words).collect();
        out.push_str(&format!(" [warning: {}]", parts.join("; ")));
    }
    out
}

fn doubt_words(doubt: &ScanDoubt) -> String {
    match doubt {
        ScanDoubt::PageCount {
            xml_pages,
            scan_pages,
        } => format!("XML has {xml_pages} page(s), scan has {scan_pages}"),
        ScanDoubt::Dimensions {
            page,
            xml_width,
            xml_height,
            scan_width,
            scan_height,
        } => format!(
            "page {page} proportions differ (XML {xml_width}x{xml_height}, scan {scan_width}x{scan_height})"
        ),
        ScanDoubt::Unmeasured => "scan dimensions could not be measured".into(),
    }
}

fn note_words(note: &OcrXmlNote) -> String {
    let desc = match note.about {
        OcrXmlMatter::PolygonsSimplified => "polygon(s) simplified to bounding boxes",
        OcrXmlMatter::BaselinesOmitted => "baseline(s) omitted (boxes kept)",
        OcrXmlMatter::WordsEstimated => "line(s) without word boxes (words spaced along lines)",
        OcrXmlMatter::RegionOnlyText => "region(s) with block-level text only",
        OcrXmlMatter::NonPixelUnits => "page(s) in non-pixel units (normalised to fractions)",
        OcrXmlMatter::EmptyPages => "empty page(s)",
    };
    format!("{} {desc}", note.count)
}
