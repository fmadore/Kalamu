//! Text inputs: plain text, Markdown, CSV and the files of word processors, read as text.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use kalamu_core::{
    InputKind, PageHalf, PieceRef, SourceFile, TextReading, WarningKind, text_reading,
};

use crate::written::{Processor, Unread};
use crate::{MediaError, epub, html, word};

/// Structured text formats parsed into paragraphs, tables, notes or chapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Processor(Processor),
    Epub,
    Html,
}

impl Format {
    fn of(path: &Path) -> Option<Self> {
        if let Some(p) = Processor::of(path) {
            return Some(Self::Processor(p));
        }
        match extension(path).as_str() {
            "epub" => Some(Self::Epub),
            "html" | "htm" => Some(Self::Html),
            _ => None,
        }
    }
}

pub struct TextSource {
    path: PathBuf,
    how: How,
    /// The structured format when it is not plain text alone.
    format: Option<Format>,
    /// The text in its pieces, once one was asked for: they are asked for one after the other.
    cut: OnceLock<Vec<(PieceRef, String)>>,
}

/// How a text file is read.
#[derive(Debug, Clone, Copy)]
enum How {
    /// As its bytes say.
    Found,
    /// As they said when the file was added.
    Kept(TextReading),
    /// As before Kalamu kept it.
    Earlier,
}

impl TextSource {
    /// A job's text source, read as the job reads it. One made before Kalamu kept how a text is
    /// read ([`SourceFile::read_as`]) goes on reading its files as it did then: its quotations,
    /// and the memos on them, are places in that text.
    pub fn of_job(source: &SourceFile) -> Result<Self, MediaError> {
        Ok(Self {
            how: source.read_as.map_or(How::Earlier, How::Kept),
            ..Self::open(Path::new(&source.path))?
        })
    }

    /// The text file at `path`, as Kalamu reads one now.
    pub fn open(path: &Path) -> Result<Self, MediaError> {
        let ext = extension(path);
        // The one table of what is read as text, which the file pickers are given too.
        if !InputKind::Text.extensions().contains(&ext.as_str()) {
            return Err(MediaError::UnsupportedKind);
        }
        Ok(Self {
            path: path.to_path_buf(),
            how: How::Found,
            format: Format::of(path),
            cut: OnceLock::new(),
        })
    }

    /// The document's text: the paragraphs, tables and notes of a word processor's, EPUB's or web
    /// page's file, any other read in the encoding it is saved in ([`text_reading`]).
    pub fn text(&self) -> Result<String, MediaError> {
        let bytes = self.bytes()?;
        match (self.format, self.how) {
            (Some(Format::Processor(Processor::Word)), How::Earlier) => {
                word::earlier_text(&bytes).map_err(|e| self.failed(e))
            }
            (Some(Format::Processor(processor)), _) => {
                let read = processor.read(&bytes).map_err(|e| self.failed(e))?;
                Ok(read.text())
            }
            (Some(Format::Epub), _) => {
                let book = epub::read(&bytes).map_err(|e| self.failed(e))?;
                Ok(book.text())
            }
            (Some(Format::Html), _) => {
                let page = html::read_web_page(&bytes).map_err(|e| self.failed(e))?;
                Ok(page.text())
            }
            (None, How::Found) => Ok(text_reading::read(&bytes)),
            (None, How::Kept(reading)) => Ok(text_reading::read_as(&bytes, reading)),
            (None, How::Earlier) => Ok(text_reading::as_utf8(&bytes)),
        }
    }

    /// For an EPUB book, its chapters in reading order so cited analyses and snapshots can place
    /// each quotation in its chapter (#590). `None` for every other text format.
    pub fn chapters(&self) -> Result<Option<Vec<(PieceRef, String)>>, MediaError> {
        if self.format != Some(Format::Epub) {
            return Ok(None);
        }
        let bytes = self.bytes()?;
        let book = epub::read(&bytes).map_err(|e| self.failed(e))?;
        Ok(Some(book.parts()))
    }

    /// What the researcher is told of the file as it is added: that a word processor's, EPUB's
    /// or web page's file holds pictures or comments, which no model is given, or that a text is
    /// not saved as UTF-8. A file that cannot be read is reported by its job.
    pub(crate) fn warning(&self) -> Option<WarningKind> {
        self.warning_of(&self.bytes().ok()?)
    }

    /// [`Self::warning`], of the file whose `bytes` have been read.
    pub(crate) fn warning_of(&self, bytes: &[u8]) -> Option<WarningKind> {
        let unread = match self.format {
            Some(Format::Processor(processor)) => processor.read(bytes).ok()?.unread,
            Some(Format::Epub) => epub::read(bytes).ok()?.unread,
            Some(Format::Html) => html::read_web_page(bytes).ok()?.unread,
            None => {
                return matches!(self.reading_of(bytes), Ok(TextReading::Windows1252))
                    .then_some(WarningKind::NotUtf8);
            }
        };
        let Unread { pictures, comments } = unread;
        (pictures + comments > 0).then_some(WarningKind::OnlyWords { pictures, comments })
    }

    /// How the document is read: what its job keeps, else what its bytes say.
    pub fn reading(&self) -> Result<TextReading, MediaError> {
        match self.how {
            How::Kept(reading) => Ok(reading),
            How::Found | How::Earlier => self.reading_of(&self.bytes()?),
        }
    }

    /// [`Self::reading`], of the file whose `bytes` have been read.
    pub(crate) fn reading_of(&self, bytes: &[u8]) -> Result<TextReading, MediaError> {
        if let How::Kept(reading) = self.how {
            return Ok(reading);
        }
        match self.format {
            Some(Format::Processor(Processor::Word)) => {
                word::reading(bytes).map_err(|e| self.failed(e))
            }
            Some(Format::Processor(Processor::OpenDocument)) => Ok(TextReading::OpenDocument),
            Some(Format::Processor(Processor::Rtf)) => Ok(TextReading::Rtf),
            Some(Format::Epub) => Ok(TextReading::Epub),
            Some(Format::Html) => Ok(TextReading::Html),
            None => Ok(text_reading::reading(bytes)),
        }
    }

    /// At most how many characters the text holds, told from the file's size without reading it:
    /// a text has no more than its bytes, and a Word file, which is compressed, no more than it
    /// says its own unpack to. `None` where that is not known.
    pub fn most_chars(&self, size_bytes: u64) -> Option<u64> {
        match self.format {
            Some(Format::Processor(Processor::Word)) => word::most_chars(&self.path),
            Some(_) => None,
            None => (size_bytes > 0).then_some(size_bytes),
        }
    }

    /// How many bytes the text takes, where its file's size tells it: the file is its text. Not
    /// a word processor's, EPUB or HTML file, nor one in UTF-16: those have to be read to know.
    pub fn bytes_told(&self, size_bytes: u64) -> Option<u64> {
        let apart = self.format.is_some() || matches!(self.how, How::Kept(TextReading::Utf16));
        (!apart).then_some(size_bytes)
    }

    /// How the text is read once it can be, for a file that cannot be read now. `None` for a file
    /// that is its text alone, whose bytes say.
    pub(crate) fn reading_once_read(&self) -> Option<TextReading> {
        Some(match self.format? {
            Format::Processor(Processor::Word) => TextReading::WordInFull,
            Format::Processor(Processor::OpenDocument) => TextReading::OpenDocument,
            Format::Processor(Processor::Rtf) => TextReading::Rtf,
            Format::Epub => TextReading::Epub,
            Format::Html => TextReading::Html,
        })
    }

    fn bytes(&self) -> Result<Vec<u8>, MediaError> {
        std::fs::read(&self.path).map_err(|e| self.failed(e.to_string()))
    }

    fn failed(&self, message: String) -> MediaError {
        MediaError::Read {
            path: self.path.display().to_string(),
            message,
        }
    }
}

/// At most this many characters in a passage of a text file sent for correction: a few pages,
/// well within every model's output limit when the passage comes back corrected.
pub const PASSAGE_CHARS: usize = 12_000;

impl TextSource {
    /// The text in the pieces a correction sends: an EPUB book chapter by chapter (cutting any
    /// chapter longer than [`PASSAGE_CHARS`] into parts), the pages of a text that marks them as
    /// Kalamu and zmo-ai-pipelines write them (`--- Page 3 ---`), otherwise passages of at most
    /// [`PASSAGE_CHARS`] cut at paragraph breaks. The same text always gives the same pieces,
    /// and a job made by an earlier version goes on with those it has.
    pub fn sections(&self) -> Result<Vec<(PieceRef, String)>, MediaError> {
        if self.format == Some(Format::Epub) {
            let bytes = self.bytes()?;
            let book = epub::read(&bytes).map_err(|e| self.failed(e))?;
            return Ok(epub_sections(&book));
        }
        let text = self.text()?;
        Ok(match self.how {
            How::Earlier => sections(&text),
            How::Found | How::Kept(_) => sections(&plain_line_ends(&text)),
        })
    }

    /// Whether the passages are cut otherwise than an earlier version cut them. A passage is
    /// known by its number: the answer kept for the one that had it then is not this one's.
    pub fn cut_anew(&self) -> Result<bool, MediaError> {
        if matches!(self.how, How::Earlier) || self.format == Some(Format::Epub) {
            return Ok(false);
        }
        let text = self.text()?;
        Ok(match plain_line_ends(&text) {
            Cow::Borrowed(_) => false,
            Cow::Owned(plain) => sections(&plain) != sections(&text),
        })
    }

    /// The text of one piece of [`TextSource::sections`], the file read once for all of them.
    pub fn section(&self, piece: &PieceRef) -> Result<String, MediaError> {
        let cut = match self.cut.get() {
            Some(cut) => cut,
            None => {
                let cut = self.sections()?;
                self.cut.get_or_init(|| cut)
            }
        };
        let found = cut.iter().find(|(p, _)| p == piece);
        found
            .map(|(_, text)| text.clone())
            .ok_or_else(|| MediaError::NoSuchPage(piece.label()))
    }
}

/// A text too long for one passage with its lines ended by `\n` alone: in one written on Windows
/// no blank line was seen, and it was cut wherever a line ended (#581). One sent whole is left
/// as it is.
fn plain_line_ends(text: &str) -> Cow<'_, str> {
    if text.contains("\r\n") && text.chars().count() > PASSAGE_CHARS {
        Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

fn epub_sections(book: &epub::EpubBook) -> Vec<(PieceRef, String)> {
    let mut out = Vec::new();
    for chapter in &book.chapters {
        if chapter.text.chars().count() <= PASSAGE_CHARS {
            out.push((
                PieceRef::chapter(chapter.number, chapter.title.clone()),
                chapter.text.clone(),
            ));
        } else {
            let parts = passages(&chapter.text);
            let multi = parts.len() > 1;
            for (idx, part_text) in parts.into_iter().enumerate() {
                out.push((
                    PieceRef::Chapter {
                        number: chapter.number,
                        title: chapter.title.clone(),
                        part: multi.then_some(idx as u32 + 1),
                    },
                    part_text,
                ));
            }
        }
    }
    out
}

pub(crate) fn sections(text: &str) -> Vec<(PieceRef, String)> {
    let mut pages: Vec<(PieceRef, String)> = Vec::new();
    for line in text.lines() {
        if let Some(piece) = page_marker(line) {
            pages.push((piece, String::new()));
        } else if let Some((_, page)) = pages.last_mut() {
            page.push_str(line);
            page.push('\n');
        } else if !line.trim().is_empty() {
            // Text before the first marker: not a paged text after all.
            pages.clear();
            break;
        }
    }
    if !pages.is_empty() {
        return pages
            .into_iter()
            .map(|(piece, page)| (piece, page.trim().to_string()))
            .collect();
    }
    passages(text)
        .into_iter()
        .enumerate()
        .map(|(i, passage)| {
            (
                PieceRef::Passage {
                    number: i as u32 + 1,
                },
                passage,
            )
        })
        .collect()
}

/// `--- Page 3 ---` or `--- Page 3 (left) ---`.
fn page_marker(line: &str) -> Option<PieceRef> {
    let inner = line
        .trim()
        .strip_prefix("--- Page ")?
        .strip_suffix(" ---")?
        .trim();
    let (number, half) = match inner.split_once(' ') {
        Some((n, "(left)")) => (n, Some(PageHalf::Left)),
        Some((n, "(right)")) => (n, Some(PageHalf::Right)),
        Some(_) => return None,
        None => (inner, None),
    };
    Some(PieceRef::Page {
        number: number.parse().ok()?,
        half,
    })
}

/// Paragraphs gathered into passages of at most [`PASSAGE_CHARS`]; a longer paragraph is cut
/// at a line break, else at a space.
fn passages(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for paragraph in text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
        for part in cut(paragraph) {
            if !current.is_empty()
                && current.chars().count() + part.chars().count() + 2 > PASSAGE_CHARS
            {
                out.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push_str("\n\n");
            }
            current.push_str(&part);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn cut(paragraph: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = paragraph;
    while rest.chars().count() > PASSAGE_CHARS {
        let limit = rest
            .char_indices()
            .nth(PASSAGE_CHARS)
            .map_or(rest.len(), |(i, _)| i);
        let head = &rest[..limit];
        let at = head
            .rfind('\n')
            .or_else(|| head.rfind(' '))
            .filter(|&i| i > 0)
            .unwrap_or(limit);
        out.push(rest[..at].trim().to_string());
        rest = rest[at..].trim_start();
    }
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    out
}

pub(crate) fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn reads_word_paragraphs_and_tables_and_plain_text() {
        use docx_rs::{Docx, Paragraph, Run, Table, TableCell, TableRow};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lettre.docx");
        let file = std::fs::File::create(&path).unwrap();
        Docx::new()
            .add_paragraph(Paragraph::new().add_run(Run::new().add_text("Bamako, le 3 mai")))
            .add_table(Table::new(vec![TableRow::new(vec![
                TableCell::new()
                    .add_paragraph(Paragraph::new().add_run(Run::new().add_text("Nom"))),
                TableCell::new()
                    .add_paragraph(Paragraph::new().add_run(Run::new().add_text("Imam"))),
            ])]))
            .build()
            .pack(file)
            .unwrap();
        let text = TextSource::open(&path).unwrap().text().unwrap();
        assert_eq!(text, "Bamako, le 3 mai\nNom\tImam");

        let txt = dir.path().join("notes.txt");
        std::fs::write(&txt, "\u{feff}Entretien\n").unwrap();
        assert_eq!(
            TextSource::open(&txt).unwrap().text().unwrap(),
            "Entretien\n"
        );
        assert!(TextSource::open(&dir.path().join("table.xlsx")).is_err());
    }

    #[test]
    fn a_text_saved_by_an_older_program_keeps_its_accents() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("entretien.txt");
        // Notepad on a French Windows, saved as *ANSI*: « Né à Ségou », l’œuvre… 5 €
        std::fs::write(
            &path,
            b"\xab\xa0N\xe9 \xe0 S\xe9gou\xa0\xbb, l\x92\x9cuvre\x85 5 \x80",
        )
        .unwrap();
        assert_eq!(
            TextSource::open(&path).unwrap().text().unwrap(),
            "«\u{a0}Né à Ségou\u{a0}», l’œuvre… 5 €"
        );
        // The same program's *Unicode*, which is UTF-16 with its mark.
        let mut wide = vec![0xff, 0xfe];
        wide.extend("Né à Ségou".encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(&path, wide).unwrap();
        assert_eq!(
            TextSource::open(&path).unwrap().text().unwrap(),
            "Né à Ségou"
        );
    }

    /// A job goes on reading its file as it was found to be when added, whatever its bytes would
    /// say now, and one made before Kalamu kept that as it was read then.
    #[test]
    fn a_job_reads_its_text_as_it_was_added() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lettre.txt");
        std::fs::write(&path, b"N\xe9").unwrap();
        let added = crate::inspect(&path, None).unwrap();
        assert_eq!(added.read_as, Some(TextReading::Windows1252));
        let read = |read_as| {
            let source = SourceFile {
                read_as,
                ..added.clone()
            };
            TextSource::of_job(&source).unwrap().text().unwrap()
        };
        assert_eq!(read(added.read_as), "Né");
        assert_eq!(read(Some(TextReading::Utf8)), "N\u{fffd}");
        assert_eq!(read(None), "N\u{fffd}");
    }

    #[test]
    fn a_paged_text_is_cut_at_its_page_markers() {
        let text = "--- Page 1 ---\n\nLe Hajj\n\n--- Page 2 (left) ---\n\nSuite.\n";
        let found = sections(text);
        assert_eq!(
            found,
            vec![
                (PieceRef::page(1), "Le Hajj".to_string()),
                (
                    PieceRef::Page {
                        number: 2,
                        half: Some(PageHalf::Left)
                    },
                    "Suite.".to_string()
                ),
            ]
        );
        // Text before the first marker: passages instead.
        assert_eq!(
            sections("Préface\n\n--- Page 1 ---\nx")[0].0,
            PieceRef::Passage { number: 1 }
        );
    }

    #[test]
    fn a_long_text_is_cut_into_passages_at_paragraphs() {
        let paragraph = "mot ".repeat(1_000);
        let text = [paragraph.trim(); 8].join("\n\n");
        let found = sections(&text);
        assert!(found.len() > 2);
        assert!(
            found
                .iter()
                .all(|(_, p)| p.chars().count() <= PASSAGE_CHARS)
        );
        assert_eq!(found[1].0, PieceRef::Passage { number: 2 });
        let words: usize = found
            .iter()
            .map(|(_, p)| p.split_whitespace().count())
            .sum();
        assert_eq!(words, 8_000, "nothing lost or repeated");
        // One paragraph longer than a passage is cut at a space.
        let long = "a ".repeat(PASSAGE_CHARS);
        assert!(sections(&long).len() == 2);
    }

    #[test]
    fn a_long_text_written_on_windows_is_cut_at_its_paragraphs_too() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("entretien.txt");
        // Six paragraphs of twenty lines each, longer than two passages.
        let paragraph = |n: usize| vec![format!("Paragraphe {n}. {}", "mot ".repeat(49)); 20];
        let text: Vec<String> = (1..=6).map(|n| paragraph(n).join("\r\n")).collect();
        std::fs::write(&path, text.join("\r\n\r\n")).unwrap();
        let added = crate::inspect(&path, None).unwrap();

        let now = TextSource::of_job(&added).unwrap();
        let passages = now.sections().unwrap();
        assert_eq!(passages.len(), 3);
        for (piece, passage) in &passages {
            let paragraphs: Vec<_> = passage.split("\n\n").collect();
            assert_eq!(paragraphs.len(), 2, "{piece:?} holds two paragraphs, whole");
            assert!(paragraphs.iter().all(|p| p.lines().count() == 20));
        }
        assert!(now.cut_anew().unwrap());

        // A job made by an earlier version goes on with the passages it was cut into.
        let earlier = SourceFile {
            read_as: None,
            ..added
        };
        let earlier = TextSource::of_job(&earlier).unwrap();
        assert_ne!(earlier.sections().unwrap(), passages);
        assert!(!earlier.cut_anew().unwrap());

        // A short one is sent as it was.
        std::fs::write(&path, "Un.\r\n\r\nDeux.\r\n").unwrap();
        let short = TextSource::open(&path).unwrap();
        assert_eq!(short.sections().unwrap()[0].1, "Un.\r\n\r\nDeux.");
        assert!(!short.cut_anew().unwrap());
    }
}
