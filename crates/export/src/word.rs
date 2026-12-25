//! What Kalamu's Word files share: text without the characters XML forbids, and the marks a text
//! written right to left needs, on its paragraph, on each run and on its tables. Without them
//! Word starts an Arabic line on the left, puts its punctuation at the wrong end and a table's
//! first column on the wrong side.

use std::io::Cursor;

use docx_rs::{Docx, Paragraph, Run, Table};
use kalamu_core::ExportError;
use kalamu_core::direction::stretches;

/// `docx-rs` cannot say that a run or a table goes right to left. One that does is given this
/// style, which Kalamu gives to nothing else, and [`pack`] writes Word's own mark in its place.
const RIGHT_TO_LEFT: &str = "KalamuRightToLeft";

/// `text` without the characters XML forbids, which docx-rs writes as they are: Word refuses the
/// whole file for one of them.
pub(crate) fn allowed(text: &str) -> String {
    text.chars()
        .filter(|c| crate::layout::xml_allows(*c))
        .collect()
}

/// An empty paragraph that reads right to left when `right_to_left`.
pub(crate) fn paragraph(right_to_left: bool) -> Paragraph {
    let mut paragraph = Paragraph::new();
    if right_to_left {
        paragraph.property = paragraph.property.bidi(true);
    }
    paragraph
}

/// The runs of `pieces`, texts that follow one another on a line, each set by `set` as it asks:
/// a piece is cut where the direction changes, so that Word is told which runs go right to left.
pub(crate) fn runs<T: Copy>(
    pieces: &[(&str, T)],
    right_to_left: bool,
    set: impl Fn(Run, T) -> Run,
) -> Vec<Run> {
    let pieces: Vec<(String, T)> = pieces
        .iter()
        .map(|(text, how)| (allowed(text), *how))
        .collect();
    let line: String = pieces.iter().map(|(text, _)| text.as_str()).collect();
    let turned = stretches(&line, right_to_left);
    let mut out = Vec::new();
    let mut start = 0;
    for (text, how) in pieces {
        let end = start + text.len();
        for (range, goes) in &turned {
            let (from, to) = (range.start.max(start), range.end.min(end));
            if from < to {
                let run = set(Run::new().add_text(&line[from..to]), how);
                out.push(if *goes { run.style(RIGHT_TO_LEFT) } else { run });
            }
        }
        start = end;
    }
    out
}

/// `text` alone on its paragraph, set by `set`, which reads as most of its letters do.
pub(crate) fn said(text: &str, set: impl Fn(Run) -> Run) -> Paragraph {
    let right_to_left = kalamu_core::direction::right_to_left(text);
    add(
        paragraph(right_to_left),
        runs(&[(text, ())], right_to_left, |run, ()| set(run)),
    )
}

/// `paragraph` with `runs` after what it holds.
pub(crate) fn add(paragraph: Paragraph, runs: Vec<Run>) -> Paragraph {
    runs.into_iter().fold(paragraph, Paragraph::add_run)
}

/// `table` with its first column on the right.
pub(crate) fn turned(table: Table) -> Table {
    table.style(RIGHT_TO_LEFT)
}

/// Word's own mark for each table given [`RIGHT_TO_LEFT`], which opens the table's properties.
fn turned_tables(xml: &str) -> String {
    const OPENED: &str = "<w:tblPr>";
    let style = format!("<w:tblStyle w:val=\"{RIGHT_TO_LEFT}\" />");
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some((before, after)) = rest.split_once(&style) {
        let open = before.rfind(OPENED).map_or(0, |at| at + OPENED.len());
        out.push_str(&before[..open]);
        out.push_str("<w:bidiVisual />");
        out.push_str(&before[open..]);
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The document as the bytes of a Word file.
pub(crate) fn pack(docx: Docx) -> Result<Vec<u8>, ExportError> {
    let mut file = docx.build();
    if let Ok(xml) = std::str::from_utf8(&file.document) {
        let style = format!("<w:rStyle w:val=\"{RIGHT_TO_LEFT}\" />");
        file.document = turned_tables(&xml.replace(&style, "<w:rtl />")).into_bytes();
    }
    let mut out = Cursor::new(Vec::new());
    file.pack(&mut out).map_err(|e| ExportError::Write {
        format: "Word",
        message: e.to_string(),
    })?;
    Ok(out.into_inner())
}
