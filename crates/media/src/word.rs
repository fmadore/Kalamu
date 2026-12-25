//! A Word file read, as a draft whose quotations are checked and as the text a model reads. Its
//! XML is read directly ([`story`]), since `docx-rs` leaves out the notes, the text boxes and
//! more ([`TextReading::WordInFull`]). The file is only ever read, in memory.

mod earlier;
mod parts;
mod story;

use std::collections::HashMap;
use std::path::Path;

use kalamu_core::TextReading;
use kalamu_core::draft::{Draft, DraftNote, DraftParagraph};

use parts::Parts;
use story::{Cell, story, styles};

use crate::MediaError;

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
    let Word { paragraphs, notes } = Word::of(&Parts::of(bytes)?)?;
    Ok(Draft {
        paragraphs: paragraphs.into_iter().map(|(p, _)| p).collect(),
        notes,
    })
}

/// The words of a Word file for a model: a line for each paragraph and for each row of a table,
/// its cells apart by tabs. Where a note is called stands `[^1]`, and the notes follow the text,
/// one after the other, the endnotes numbered on from the footnotes.
pub(crate) fn text(bytes: &[u8]) -> Result<String, String> {
    Ok(Word::of(&Parts::of(bytes)?)?.text())
}

/// At most how many characters the Word file at `path` holds, told without reading them.
pub(crate) fn most_chars(path: &Path) -> Option<u64> {
    let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    parts::unpacked(file).ok()
}

/// The words of a Word file as Kalamu read them before it kept how a text is read ([`earlier`]).
pub(crate) fn earlier_text(bytes: &[u8]) -> Result<String, String> {
    earlier::text(&Parts::of(bytes)?.body)
}

/// How a Word file is read now: in full, unless it holds nothing [`earlier_text`] leaves out.
pub(crate) fn reading(bytes: &[u8]) -> Result<TextReading, String> {
    let parts = Parts::of(bytes)?;
    let text = Word::of(&parts)?.text();
    let same = earlier::text(&parts.body).is_ok_and(|earlier| earlier == text);
    Ok(if same {
        TextReading::Word
    } else {
        TextReading::WordInFull
    })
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

struct Word {
    /// In reading order, each with its place in a table.
    paragraphs: Vec<(DraftParagraph, Option<Cell>)>,
    /// As [`Draft::notes`].
    notes: Vec<DraftNote>,
}

impl Word {
    fn of(parts: &Parts) -> Result<Self, String> {
        let styles = match &parts.styles {
            Some(xml) => styles(xml)?,
            None => HashMap::new(),
        };
        let body = story(&parts.body, &styles)?;
        let mut notes_called = Vec::new();
        // Each note is numbered by where the text calls it, whatever its id.
        let mut at: HashMap<(bool, String), usize> = HashMap::new();
        for (endnote, xml) in [(false, &parts.footnotes), (true, &parts.endnotes)] {
            let Some(xml) = xml else { continue };
            let mut notes: HashMap<String, Vec<DraftParagraph>> =
                story(xml, &styles)?.notes.into_iter().collect();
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
        Ok(Self {
            paragraphs,
            notes: notes_called,
        })
    }

    fn text(&self) -> String {
        let mut out = String::new();
        let mut before: Option<Cell> = None;
        for (n, (paragraph, cell)) in self.paragraphs.iter().enumerate() {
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
        for (n, note) in self.notes.iter().enumerate() {
            let words: Vec<&str> = note.paragraphs.iter().map(|p| p.text.trim()).collect();
            out.push_str(if n == 0 { "\n\n" } else { "\n" });
            out.push_str(&format!("[^{}]: {}", n + 1, words.join("\n")));
        }
        out.trim().to_string()
    }
}

/// A Word file with a paragraph for each line of `text`, the last one calling a footnote, and
/// compressed as Word compresses its own, for tests here and in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_docx(text: &str, note: &str) -> Vec<u8> {
    use docx_rs::{Docx, Footnote, Paragraph, Run};
    let said = |text: &str| Paragraph::new().add_run(Run::new().add_text(text));
    let note = Footnote::new().add_content(said(note));
    let (first, last) = text.rsplit_once('\n').unwrap_or(("", text));
    let paragraph = said(last).add_run(Run::new().add_footnote_reference(note));
    let mut out = std::io::Cursor::new(Vec::new());
    first
        .lines()
        .fold(Docx::new(), |docx, line| docx.add_paragraph(said(line)))
        .add_paragraph(paragraph)
        .build()
        .pack(&mut out)
        .unwrap_or_default();
    compressed(out).unwrap_or_default()
}

/// The Word file `docx` with a picture of so many `bytes` in it, for tests here and in other
/// crates.
#[cfg(any(test, feature = "test-support"))]
pub fn with_picture(docx: Vec<u8>, bytes: usize) -> Vec<u8> {
    illustrated(docx, bytes).unwrap_or_default()
}

#[cfg(any(test, feature = "test-support"))]
fn illustrated(docx: Vec<u8>, bytes: usize) -> std::io::Result<Vec<u8>> {
    let mut to = zip::ZipWriter::new_append(std::io::Cursor::new(docx))?;
    // A picture is compressed already: stored as it is.
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    to.start_file("word/media/image1.jpeg", stored)?;
    std::io::Write::write_all(&mut to, &vec![0xaa; bytes])?;
    Ok(to.finish()?.into_inner())
}

/// The zip file `stored` with its parts compressed, which `docx-rs` does not do.
#[cfg(any(test, feature = "test-support"))]
fn compressed(stored: std::io::Cursor<Vec<u8>>) -> std::io::Result<Vec<u8>> {
    let mut from = zip::ZipArchive::new(stored)?;
    let mut to = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for n in 0..from.len() {
        let mut part = from.by_index(n)?;
        let deflated = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        to.start_file(part.name()?.into_owned(), deflated)?;
        std::io::copy(&mut part, &mut to)?;
    }
    Ok(to.finish()?.into_inner())
}

#[cfg(test)]
mod tests;
