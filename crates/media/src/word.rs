//! A Word file read, as a draft whose quotations are checked and as the text a model reads. Its
//! XML is read directly ([`story`]), since `docx-rs` leaves out the notes, text boxes, content
//! controls and no-break hyphens. The file is only ever read, in memory.

mod earlier;
mod story;

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::Path;

use kalamu_core::TextReading;
use kalamu_core::draft::{Draft, DraftNote, DraftParagraph};
use zip::ZipArchive;

pub(crate) use earlier::text as earlier_text;
use story::{Cell, story, styles};

use crate::MediaError;

/// The most one part of the file may unpack to: a long book's text is a few megabytes.
const MOST: u64 = 256 * 1024 * 1024;

/// Reads the Word file at `path` as a draft.
pub fn read_draft(path: &Path) -> Result<Draft, MediaError> {
    let failed = |message: String| MediaError::Read {
        path: path.display().to_string(),
        message,
    };
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("docx"))
    {
        return Err(MediaError::UnsupportedKind);
    }
    let bytes = std::fs::read(path).map_err(|e| failed(e.to_string()))?;
    draft(&bytes).map_err(failed)
}

fn draft(bytes: &[u8]) -> Result<Draft, String> {
    let Word { paragraphs, notes } = word(bytes)?;
    Ok(Draft {
        paragraphs: paragraphs.into_iter().map(|(p, _)| p).collect(),
        notes,
    })
}

/// The words of a Word file for a model: a line for each paragraph and for each row of a table,
/// its cells apart by tabs. Where a note is called stands `[^1]`, and the notes follow the text,
/// one after the other, the endnotes numbered on from the footnotes.
pub(crate) fn text(bytes: &[u8]) -> Result<String, String> {
    let Word { paragraphs, notes } = word(bytes)?;
    let mut out = String::new();
    let mut before: Option<Cell> = None;
    for (n, (paragraph, cell)) in paragraphs.iter().enumerate() {
        match (before, cell) {
            _ if n == 0 => {}
            (Some(before), Some(cell)) if before == *cell => out.push(' '),
            (Some(before), Some(cell)) if before.row == cell.row => out.push('\t'),
            _ => out.push('\n'),
        }
        push_with_calls(paragraph, &mut out);
        before = *cell;
    }
    let mut out = out.trim().to_string();
    for (n, note) in notes.iter().enumerate() {
        let words: Vec<&str> = note.paragraphs.iter().map(|p| p.text.trim()).collect();
        out.push_str(if n == 0 { "\n\n" } else { "\n" });
        out.push_str(&format!("[^{}]: {}", n + 1, words.join("\n")));
    }
    Ok(out.trim().to_string())
}

/// A paragraph's words, with each note called where the text calls it.
fn push_with_calls(paragraph: &DraftParagraph, out: &mut String) {
    let mut calls = paragraph.calls.iter().peekable();
    for (at, c) in paragraph.text.chars().enumerate() {
        while let Some((_, note)) = calls.next_if(|(place, _)| *place <= at) {
            out.push_str(&format!("[^{}]", note + 1));
        }
        out.push(c);
    }
    for (_, note) in calls {
        out.push_str(&format!("[^{}]", note + 1));
    }
}

/// How a Word file is read now: in full when it holds anything [`earlier_text`] leaves out.
pub(crate) fn reading(bytes: &[u8]) -> Result<TextReading, String> {
    let text = text(bytes)?;
    Ok(match earlier_text(bytes) {
        Ok(earlier) if earlier == text => TextReading::Word,
        _ => TextReading::WordInFull,
    })
}

struct Word {
    /// In reading order, each with its place in a table.
    paragraphs: Vec<(DraftParagraph, Option<Cell>)>,
    /// As [`Draft::notes`].
    notes: Vec<DraftNote>,
}

fn word(bytes: &[u8]) -> Result<Word, String> {
    let mut file = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let styles = match part(&mut file, "word/styles.xml")? {
        Some(xml) => styles(&xml)?,
        None => HashMap::new(),
    };
    let body = part(&mut file, "word/document.xml")?.ok_or("it holds no document")?;
    let body = story(&body, &styles)?;
    let mut notes_called = Vec::new();
    // Each note is numbered by where the text calls it, whatever its id.
    let mut at: HashMap<(bool, String), usize> = HashMap::new();
    for (endnote, name) in [(false, "word/footnotes.xml"), (true, "word/endnotes.xml")] {
        let mut notes: HashMap<String, Vec<DraftParagraph>> = match part(&mut file, name)? {
            Some(xml) => story(&xml, &styles)?.notes.into_iter().collect(),
            None => continue,
        };
        let called = body
            .paragraphs
            .iter()
            .flat_map(|p| p.calls.iter())
            .filter(|c| c.endnote == endnote);
        let mut number = 0;
        for call in called {
            let Some(paragraphs) = notes.remove(&call.id) else {
                continue;
            };
            number += 1;
            at.insert((endnote, call.id.clone()), notes_called.len());
            notes_called.push(DraftNote {
                number,
                endnote,
                paragraphs,
            });
        }
    }
    let paragraphs = body
        .paragraphs
        .into_iter()
        .map(|p| {
            let calls = p
                .calls
                .into_iter()
                .filter_map(|c| Some((c.at, *at.get(&(c.endnote, c.id))?)))
                .collect();
            let paragraph = DraftParagraph {
                calls,
                ..p.paragraph
            };
            (paragraph, p.cell)
        })
        .collect();
    Ok(Word {
        paragraphs,
        notes: notes_called,
    })
}

fn part(file: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<Vec<u8>>, String> {
    let entry = match file.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut out = Vec::new();
    entry
        .take(MOST + 1)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    if out.len() as u64 > MOST {
        return Err(format!("{name} is too large"));
    }
    Ok(Some(out))
}

/// A Word file of one paragraph that ends calling a footnote, for tests here and in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_docx(text: &str, note: &str) -> Vec<u8> {
    use docx_rs::{Docx, Footnote, Paragraph, Run};
    let said = |text: &str| Paragraph::new().add_run(Run::new().add_text(text));
    let note = Footnote::new().add_content(said(note));
    let paragraph = said(text).add_run(Run::new().add_footnote_reference(note));
    let mut out = Cursor::new(Vec::new());
    Docx::new()
        .add_paragraph(paragraph)
        .build()
        .pack(&mut out)
        .unwrap_or_default();
    out.into_inner()
}

#[cfg(test)]
mod tests;
