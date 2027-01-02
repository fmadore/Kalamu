//! A text written in a word processor, as Kalamu reads it whatever program saved it: its
//! paragraphs in the order they are read, each with its place in a table, its notes, and what the
//! file holds beside words. [`word`] and [`open_document`] each read their own kind of file into
//! it; the text a model is given ([`Written::text`]) and the draft whose quotations are checked
//! ([`read_draft`]) are then made the same way. A file is only ever read, in memory.

mod paragraph;
pub(crate) mod xml;
pub(crate) mod zipped;

use std::collections::HashMap;
use std::path::Path;

use kalamu_core::draft::{Draft, DraftNote, DraftParagraph};

pub(crate) use paragraph::{Cell, NoteId, ReadParagraph, Style, Styles, Tables};

use crate::text_source::extension;
use crate::{MediaError, open_document, rtf, word};

/// The word processors whose files are read, told by a file's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Processor {
    Word,
    /// LibreOffice, OpenOffice and those that save as they do.
    OpenDocument,
    /// Rich Text Format (`.rtf`).
    Rtf,
}

impl Processor {
    pub(crate) fn of(path: &Path) -> Option<Self> {
        match extension(path).as_str() {
            "docx" => Some(Self::Word),
            "odt" => Some(Self::OpenDocument),
            "rtf" => Some(Self::Rtf),
            _ => None,
        }
    }

    pub(crate) fn read(self, bytes: &[u8]) -> Result<Written, String> {
        match self {
            Self::Word => word::read(bytes),
            Self::OpenDocument => open_document::read(bytes),
            Self::Rtf => rtf::read(bytes),
        }
    }
}

/// Reads the file at `path`, a word processor's, as a draft.
pub fn read_draft(path: &Path) -> Result<Draft, MediaError> {
    let failed = |message: String| MediaError::Read {
        path: path.display().to_string(),
        message,
    };
    let processor = Processor::of(path).ok_or(MediaError::UnsupportedKind)?;
    let bytes = std::fs::read(path).map_err(|e| failed(e.to_string()))?;
    Ok(processor.read(&bytes).map_err(failed)?.draft())
}

/// What a file says, as its XML gives it.
#[derive(Default)]
pub(crate) struct Story {
    pub(crate) paragraphs: Vec<ReadParagraph>,
    pub(crate) notes: HashMap<NoteId, Vec<DraftParagraph>>,
    pub(crate) unread: Unread,
}

/// What a file holds beside its words, which nothing reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Unread {
    /// Its pictures, charts and other objects.
    pub(crate) pictures: u32,
    /// The comments in its margins.
    pub(crate) comments: u32,
}

impl std::ops::AddAssign for Unread {
    fn add_assign(&mut self, more: Self) {
        self.pictures += more.pictures;
        self.comments += more.comments;
    }
}

pub(crate) struct Written {
    /// In reading order, each with its place in a table.
    paragraphs: Vec<(DraftParagraph, Option<Cell>)>,
    /// As [`Draft::notes`].
    notes: Vec<DraftNote>,
    pub(crate) unread: Unread,
}

impl Written {
    /// The notes numbered by where the text calls them, whatever their ids: the footnotes, then
    /// the endnotes. One nothing calls is left out.
    pub(crate) fn of(story: Story) -> Self {
        let Story {
            paragraphs,
            notes: mut theirs,
            unread,
        } = story;
        let mut notes = Vec::new();
        let mut at: HashMap<NoteId, usize> = HashMap::new();
        for endnote in [false, true] {
            let mut number = 0;
            let called = paragraphs.iter().flat_map(|p| p.calls.iter());
            for (_, note) in called.filter(|(_, note)| note.endnote == endnote) {
                let Some(paragraphs) = theirs.remove(note) else {
                    continue;
                };
                number += 1;
                at.insert(note.clone(), notes.len());
                notes.push(DraftNote {
                    number,
                    endnote,
                    paragraphs,
                });
            }
        }
        let paragraphs = paragraphs
            .into_iter()
            .map(|p| {
                let calls = p.calls.iter();
                let calls = calls.filter_map(|(place, note)| Some((*place, *at.get(note)?)));
                let paragraph = DraftParagraph {
                    calls: calls.collect(),
                    ..p.paragraph
                };
                (paragraph, p.cell)
            })
            .collect();
        Self {
            paragraphs,
            notes,
            unread,
        }
    }

    pub(crate) fn draft(self) -> Draft {
        Draft {
            paragraphs: self.paragraphs.into_iter().map(|(p, _)| p).collect(),
            notes: self.notes,
        }
    }

    /// The words for a model: a line for each paragraph and for each row of a table, its cells
    /// apart by tabs. Where a note is called stands `[^1]`, and the notes follow the text, one
    /// after the other, the endnotes numbered on from the footnotes.
    pub(crate) fn text(&self) -> String {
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::{InputKind, SourceId, WarningKind, draft};

    use super::*;

    /// What a draft may be is what is read as one, and every word processor's file a job may read.
    #[test]
    fn a_draft_is_any_word_processors_file_a_job_reads() {
        let texts = InputKind::Text.extensions().iter().copied();
        let read: Vec<_> = texts
            .filter(|e| Processor::of(Path::new(&format!("a.{e}"))).is_some())
            .collect();
        assert_eq!(read, draft::EXTENSIONS);
    }

    #[test]
    fn a_file_is_read_as_the_word_processor_that_saves_it_so() {
        let dir = tempfile::tempdir().unwrap();
        let written = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };
        let odt = crate::sample_odt("Né à Ségou", "Triaud");
        let docx = crate::sample_docx("Né à Ségou", "Triaud");
        for path in [written("a.ODT", &odt), written("a.docx", &docx)] {
            let draft = read_draft(&path).unwrap();
            assert_eq!(draft.paragraphs[0].text, "Né à Ségou", "{path:?}");
            assert_eq!(draft.notes[0].paragraphs[0].text, "Triaud", "{path:?}");
        }
        // A file is taken for what its name says it is, and one that is not that says so.
        assert!(matches!(
            read_draft(&written("b.odt", &docx)),
            Err(MediaError::Read { .. })
        ));
        assert!(matches!(
            read_draft(&written("b.txt", b"x")),
            Err(MediaError::UnsupportedKind)
        ));
    }

    /// Pictures and comments are said to be left out, in a file of either kind; a file of words
    /// alone says nothing.
    #[test]
    fn what_a_file_holds_beside_words_is_said() {
        let dir = tempfile::tempdir().unwrap();
        let told = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            let source = crate::inspect(&path, None).unwrap();
            let warnings = crate::OpenSource::open(&source, None)
                .unwrap()
                .warnings(SourceId::new());
            warnings.into_iter().map(|w| w.kind).collect::<Vec<_>>()
        };
        let one_of_each = [WarningKind::OnlyWords {
            pictures: 1,
            comments: 1,
        }];
        let chapter = include_bytes!("../tests/fixtures/written/chapter.odt");
        assert_eq!(told("chapter.odt", chapter), one_of_each);
        let chapter = include_bytes!("../tests/fixtures/written/chapter.docx");
        assert_eq!(told("chapter.docx", chapter), one_of_each);
        assert!(told("plain.docx", &crate::sample_docx("Né à Ségou", "Triaud")).is_empty());
        assert!(told("notes.txt", "Né à Ségou".as_bytes()).is_empty());
    }
}
