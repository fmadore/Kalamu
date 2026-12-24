//! A Word file's words as Kalamu read them until it kept how a text is read
//! ([`kalamu_core::SourceFile::read_as`]): without what `docx-rs` leaves out
//! ([`kalamu_core::TextReading::WordInFull`] says what). A job made then goes on reading its files
//! so, since its quotations are places in that text; no other does.

use docx_rs::{
    Document, DocumentChild, FromXML, InsertChild, Paragraph, ParagraphChild, RunChild,
    TableCellContent, TableChild, TableRowChild,
};
use quick_xml::events::Event;
use quick_xml::{Reader, Writer};

/// How deep a file's elements may stand in one another for `docx-rs`, which calls itself again
/// for a table in a cell or a box of text in a paragraph and runs out of stack past 100 (measured
/// in a debug build, on a thread of 2 MB): 20 tables in one another, past what Word writes.
const DEEPEST: usize = 64;

/// Paragraphs and table cells, one per line, in reading order. `body` is the file's main part,
/// the only one `docx-rs` is given: it reads no word in the others, and unpacks every picture.
pub(super) fn text(body: &[u8]) -> Result<String, String> {
    let body = bare(body)?;
    // Nothing left in the body is known to make it panic; were something to, the file would only
    // be read in full.
    let document = std::panic::catch_unwind(|| Document::from_xml(&body[..]))
        .map_err(|_| "docx-rs panicked".to_string())?
        .map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    for child in &document.children {
        match child {
            DocumentChild::Paragraph(p) => lines.push(paragraph_text(p)),
            DocumentChild::Table(table) => {
                for TableChild::TableRow(row) in &table.rows {
                    let cells: Vec<String> = row
                        .cells
                        .iter()
                        .map(|TableRowChild::TableCell(cell)| {
                            cell.children
                                .iter()
                                .filter_map(|c| match c {
                                    TableCellContent::Paragraph(p) => Some(paragraph_text(p)),
                                    _ => None,
                                })
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .collect();
                    lines.push(cells.join("\t"));
                }
            }
            _ => {}
        }
    }
    Ok(lines.join("\n").trim().to_string())
}

/// The body without what says how its words look. None is in there, and `docx-rs` panics at some
/// of it: a table's width in points, as a *Strict Open XML* file gives it. Refused when it ends
/// before its elements do, where `docx-rs` would wait for the rest for ever, or when they stand
/// deeper than [`DEEPEST`].
fn bare(body: &[u8]) -> Result<Vec<u8>, String> {
    const LOOKS: [&str; 7] = ["pPr", "rPr", "tblPr", "tblGrid", "trPr", "tcPr", "sectPr"];
    let mut reader = Reader::from_reader(body);
    let mut writer = Writer::new(Vec::with_capacity(body.len()));
    let mut depth: usize = 0;
    let mut out_of: Option<usize> = None;
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        let mut kept = out_of.is_none();
        match &event {
            Event::Start(e) => {
                depth += 1;
                if depth > DEEPEST {
                    return Err("its elements stand too deep in one another".to_string());
                }
                if kept && LOOKS.contains(&e.local_name().as_ref()) {
                    (kept, out_of) = (false, Some(depth));
                }
            }
            Event::Empty(e) => kept &= !LOOKS.contains(&e.local_name().as_ref()),
            Event::End(_) => {
                if out_of == Some(depth) {
                    out_of = None;
                }
                depth = depth.saturating_sub(1);
            }
            Event::Eof if depth > 0 => return Err("it is cut short".to_string()),
            Event::Eof => return Ok(writer.into_inner()),
            _ => {}
        }
        if kept {
            writer.write_event(event).map_err(|e| e.to_string())?;
        }
    }
}

fn paragraph_text(paragraph: &Paragraph) -> String {
    let mut out = String::new();
    for child in &paragraph.children {
        match child {
            ParagraphChild::Run(run) => run_text(&run.children, &mut out),
            ParagraphChild::Insert(insert) => {
                for c in &insert.children {
                    if let InsertChild::Run(run) = c {
                        run_text(&run.children, &mut out);
                    }
                }
            }
            ParagraphChild::Hyperlink(link) => {
                for c in &link.children {
                    if let ParagraphChild::Run(run) = c {
                        run_text(&run.children, &mut out);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn run_text(children: &[RunChild], out: &mut String) {
    for child in children {
        match child {
            RunChild::Text(t) => out.push_str(&t.text),
            RunChild::Tab(_) => out.push('\t'),
            RunChild::Break(_) => out.push('\n'),
            _ => {}
        }
    }
}
