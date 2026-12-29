//! A Word file read, as a draft whose quotations are checked and as the text a model reads. Its
//! XML is read directly ([`story`]), since `docx-rs` leaves out the notes, the text boxes and
//! more ([`TextReading::WordInFull`]).

mod earlier;
mod parts;
mod story;

use std::path::Path;

use kalamu_core::TextReading;

use crate::written::{Written, zipped};
use parts::Parts;
use story::{story, styles};

/// What a Word file says.
pub(crate) fn read(bytes: &[u8]) -> Result<Written, String> {
    written(&Parts::of(bytes)?)
}

fn written(parts: &Parts) -> Result<Written, String> {
    let styles = match &parts.styles {
        Some(xml) => styles(xml)?,
        None => Default::default(),
    };
    let mut read = story(&parts.body, &styles)?;
    for xml in [&parts.footnotes, &parts.endnotes].into_iter().flatten() {
        let theirs = story(xml, &styles)?;
        read.notes.extend(theirs.notes);
        read.unread += theirs.unread;
    }
    Ok(Written::of(read))
}

/// At most how many characters the Word file at `path` holds, told without reading them.
pub(crate) fn most_chars(path: &Path) -> Option<u64> {
    let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    zipped::unpacked(file).ok()
}

/// The words of a Word file as Kalamu read them before it kept how a text is read ([`earlier`]).
pub(crate) fn earlier_text(bytes: &[u8]) -> Result<String, String> {
    earlier::text(&Parts::of(bytes)?.body)
}

/// How a Word file is read now: in full, unless it holds nothing [`earlier_text`] leaves out.
pub(crate) fn reading(bytes: &[u8]) -> Result<TextReading, String> {
    let parts = Parts::of(bytes)?;
    let text = written(&parts)?.text();
    let same = earlier::text(&parts.body).is_ok_and(|earlier| earlier == text);
    Ok(if same {
        TextReading::Word
    } else {
        TextReading::WordInFull
    })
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
