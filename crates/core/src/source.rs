use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::SourceId;

/// The broad kind of a source file, from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum InputKind {
    Pdf,
    Image,
    Audio,
    Video,
    Text,
    /// A YouTube video added by its link: no file, read by the provider from its address.
    #[serde(rename = "youtube")]
    YouTube,
    /// A subtitle file (SRT, WebVTT): a transcript made elsewhere, imported as it stands
    /// ([`crate::captions`]). No model reads it, so no task takes one.
    Captions,
    /// A PAGE XML or ALTO XML file: a placed extraction made elsewhere, imported as it stands
    /// ([`crate::ocr_xml`]). No model reads it, so no task takes one.
    OcrXml,
}

impl InputKind {
    /// The file extensions of each kind of file, lowercase: the one table [`Self::from_path`]
    /// reads, and the one the interface's file pickers are given (`coreLists.json`), so a file
    /// is offered exactly when it is read. A YouTube video has no file, so none.
    pub const EXTENSIONS: [(InputKind, &'static [&'static str]); 7] = [
        (Self::Pdf, &["pdf"]),
        (
            Self::Image,
            &[
                "png", "jpg", "jpeg", "tif", "tiff", "webp", "bmp", "heic", "heif",
            ],
        ),
        (
            Self::Audio,
            &[
                "mp3", "wav", "m4a", "aac", "flac", "ogg", "opus", "wma", "aiff", "aif",
            ],
        ),
        (
            Self::Video,
            &[
                "mp4", "mov", "mkv", "avi", "webm", "wmv", "m4v", "mts", "m2ts", "ts", "flv",
                "3gp", "ogv",
            ],
        ),
        // What `kalamu-media`'s text source opens: a spreadsheet (`.xlsx`) is not read.
        (
            Self::Text,
            &[
                "txt", "md", "docx", "odt", "rtf", "epub", "html", "htm", "csv",
            ],
        ),
        (Self::Captions, &["srt", "vtt"]),
        (Self::OcrXml, &["xml"]),
    ];

    /// The extensions of files of this kind.
    pub fn extensions(self) -> &'static [&'static str] {
        Self::EXTENSIONS
            .iter()
            .find(|(kind, _)| *kind == self)
            .map_or(&[], |(_, extensions)| *extensions)
    }

    /// Whether files of this kind are imported as they stand rather than read by a task: what a
    /// job is offered, or a project, leaves them to the import.
    pub fn is_imported(self) -> bool {
        matches!(self, Self::Captions | Self::OcrXml)
    }

    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Self::EXTENSIONS
            .iter()
            .find(|(_, extensions)| extensions.contains(&ext.as_str()))
            .map(|(kind, _)| *kind)
    }
}

/// Words beyond which a page's text layer is small print in columns, a newspaper's: about twice
/// a book's page. A page of the Daily Nebraskan of 1911 holds about 1,900.
pub const DENSE_PAGE_WORDS: usize = 900;

/// A file added to a job, identified by the hash of its content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SourceFile {
    pub id: SourceId,
    /// Absolute path on this PC, or the address of a YouTube video.
    pub path: String,
    pub file_name: String,
    /// SHA-256 of the file's bytes, lowercase hex, or of a YouTube video's id. Part of every
    /// cache key.
    pub sha256: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// When the file was last modified, in milliseconds since 1970, as it was when hashed: a
    /// run reads the file again only if its size or this changed since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub modified_ms: Option<i64>,
    pub kind: InputKind,
    /// Pages in a PDF or multi-page TIFF, once known.
    pub page_count: Option<u32>,
    /// Length of an audio or video file, once known; of a subtitle file, when its last subtitle
    /// ends.
    #[ts(type = "number | null")]
    pub duration_ms: Option<u64>,
    /// Split open double-page spreads into two pages before processing.
    #[serde(default)]
    pub split_spreads: bool,
    /// Even out a recording's volume before transcription (quiet or uneven speakers).
    #[serde(default)]
    pub even_out_volume: bool,
    /// Of a PDF's pages, how many carry a text layer of small print (a newspaper's, more than
    /// 900 words a page), counted on its first ten pages when it was added: an estimate prices
    /// them as dense pages whatever the prompt. `None` for any other source, and for a PDF
    /// added before Kalamu counted them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dense_pages: Option<u32>,
    /// How the words of a text file, or those a PDF carries, are read ([`crate::text_reading`]),
    /// found when it was added or when the job was made of it. `None` for any other source, for
    /// a text Kalamu wrote, and in a job made before Kalamu kept it, which goes on reading its
    /// files as it did then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_as: Option<crate::TextReading>,
    /// A YouTube video's title, as YouTube gives it, when it could be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// A frozen copy of an earlier result's corrected text, read instead of a file of the
    /// researcher's: which result, and the original beside which results are written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub derived_from: Option<crate::DerivedFrom>,
    /// For a document of image files read as its pages, the files in the document's order
    /// (#52); empty for every other source. `path` then names the document in its first
    /// page's folder and `sha256` is [`crate::ordered::manifest_sha256`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::PageFile>>")]
    pub pages: Vec<crate::PageFile>,
    /// The preparations of its pages that differ from the photograph (#53): each by its page's
    /// file and frame, as the job database kept them when the job was made, which freezes them
    /// for the job, and the turn of a page its TIFF says lies on a side. Empty for every source
    /// but an image or a document of images.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::PreparedPage>>")]
    pub prepared: Vec<crate::PreparedPage>,
    /// For a pseudonymised copy, and a text read from one, the SHA-256 of the original's
    /// content: what ties it to its document, and to a project kept on this computer
    /// (`KeptHere`). `None` for every other source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub origin_sha256: Option<String>,
    /// For a pseudonymised copy of a text file no job had read, where that file lies: results
    /// are written beside it, as beside [`crate::DerivedFrom::original_path`] for the copy of a
    /// result. Never sent, nor written in a result's files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub origin_path: Option<String>,
    /// The pages of it the job reads, when the researcher chose some ([`crate::page_ranges`]):
    /// its bibliography's, for one. Empty for every page. Only for a job that reads its pages one
    /// by one, and of that job alone: a document kept from it has every page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::PageRange>>")]
    pub chosen_pages: Vec<crate::PageRange>,
    /// For a subtitle file imported as a transcript (#674), how it was read and the recording
    /// the researcher paired with it. `None` for every other source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub imported: Option<Box<crate::ImportedTranscript>>,
    /// For PAGE XML or ALTO XML imported as a placed extraction (#699), how it was read and the
    /// scan or PDF paired with it. `None` for every other source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub imported_ocr: Option<Box<crate::ImportedOcr>>,
}

impl SourceFile {
    /// Whether this is a pseudonymised copy, or a text read from one: what Kalamu sends and
    /// writes about it never names the original.
    pub fn pseudonymised(&self) -> bool {
        self.origin_sha256.is_some() || self.derived_from.as_ref().is_some_and(|d| d.pseudonymised)
    }

    /// The researcher's own file, beside which results are written: the original a text Kalamu
    /// froze was made from, or this file itself.
    pub fn original_path(&self) -> &str {
        self.derived_from
            .as_ref()
            .map(|d| d.original_path.as_str())
            .or(self.origin_path.as_deref())
            .unwrap_or(&self.path)
    }

    /// The recording the researcher paired with this subtitle file: what its transcript's review
    /// plays. Never sent, and no part of what the transcript is.
    pub fn recording(&self) -> Option<&SourceFile> {
        self.imported.as_ref()?.recording.as_deref()
    }

    /// The scan, PDF or ordered image document paired with an imported PAGE/ALTO XML extraction
    /// (#699). Kept local during import; never sent unless a later job asks for vision input.
    pub fn scan(&self) -> Option<&SourceFile> {
        self.imported_ocr.as_ref()?.scan.as_deref()
    }

    /// Of `read` pages of this source (all of them, a sample's first ones, a spread's halves),
    /// how many are dense pages ([`SourceFile::dense_pages`]), in the share they hold of all its
    /// pages; none when they were not counted.
    pub fn dense_of(&self, read: u32) -> u32 {
        match (self.dense_pages, self.page_count) {
            (Some(dense), Some(pages)) if pages > 0 => {
                let share = f64::from(dense.min(pages)) / f64::from(pages);
                (f64::from(read) * share).round() as u32
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_pages_are_counted_in_their_share_of_the_pages_read() {
        let mut source = SourceFile::image_document("issue", Vec::new());
        source.kind = InputKind::Pdf;
        assert_eq!(source.dense_of(4), 0, "not counted");
        source.page_count = Some(4);
        source.dense_pages = Some(4);
        assert_eq!(source.dense_of(4), 4);
        assert_eq!(source.dense_of(8), 8, "a spread's halves");
        assert_eq!(source.dense_of(2), 2, "a sample's first pages");
        source.dense_pages = Some(1);
        assert_eq!(source.dense_of(4), 1);
        source.page_count = Some(0);
        assert_eq!(source.dense_of(4), 0);
    }

    #[test]
    fn every_extension_reads_as_its_kind_in_any_case() {
        for (kind, extensions) in InputKind::EXTENSIONS {
            assert!(!extensions.is_empty(), "{kind:?}");
            assert_eq!(kind.extensions(), extensions);
            for ext in extensions {
                assert_eq!(*ext, ext.to_ascii_lowercase(), "{ext}");
                for name in [
                    format!("a.{ext}"),
                    format!("A.{}", ext.to_ascii_uppercase()),
                ] {
                    assert_eq!(InputKind::from_path(Path::new(&name)), Some(kind), "{name}");
                }
            }
        }
    }

    #[test]
    fn no_extension_belongs_to_two_kinds() {
        let all: Vec<&str> = InputKind::EXTENSIONS
            .iter()
            .flat_map(|(_, e)| e.iter().copied())
            .collect();
        let unique: std::collections::BTreeSet<&str> = all.iter().copied().collect();
        assert_eq!(all.len(), unique.len());
    }

    #[test]
    fn files_kalamu_does_not_read_have_no_kind() {
        for name in [
            "table.xlsx",
            "slides.odp",
            "archive.zip",
            "README",
            "dossier.",
        ] {
            assert_eq!(InputKind::from_path(Path::new(name)), None, "{name}");
        }
        assert!(InputKind::YouTube.extensions().is_empty());
    }
}
