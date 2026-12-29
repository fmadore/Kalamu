//! Turning source files into pieces a provider accepts, and checking inputs before a job.
//!
//! PDFs are cut into single-page PDFs, never rendered, as in zmo- and iwac-ai-pipelines: every
//! first-stage provider reads PDF pages directly, at full quality. Images are passed through
//! when the provider takes their format, and converted otherwise. Recordings and videos are
//! split at pauses and converted by the bundled FFmpeg. A YouTube video is passed on as its
//! link, for the provider to fetch. Originals are only read, never modified.

mod audio;
mod audio_format;
pub mod bundled;
mod checks;
mod expand;
mod ffmpeg;
mod fitted;
mod image_source;
mod look_for;
mod new_files;
mod open_document;
mod open_source;
mod page_set;
mod pdf;
mod photos;
pub mod program;
mod readable;
mod reason;
mod region;
mod render;
mod text_quality;
mod text_source;
mod video;
mod walk;
mod wav;
mod word;
mod written;

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use kalamu_core::{InputKind, InputWarning, SourceFile, SourceId, TextReading};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub use audio::{AudioSource, DEFAULT_PIECE_MS, OVERLAP_MS, Playback, audio_mime, plan};
pub use expand::{Expanded, Refused, expand, is_a_programs, is_apple_double};
pub use ffmpeg::{AudioFormat, Ffmpeg, Probe};
pub use fitted::within_side;
pub use image_source::ImageSource;
#[cfg(any(test, feature = "test-support"))]
pub use image_source::{sample_tiff, scanned_tiff};
pub use look_for::look_for;
pub use new_files::{LookedIn, Looking, look_in};
#[cfg(any(test, feature = "test-support"))]
pub use open_document::sample_odt;
pub use open_source::{OpenSource, Photographed};
pub use page_set::{PageSet, turns_by_file};
pub use pdf::PdfSource;
#[cfg(any(test, feature = "test-support"))]
pub use pdf::samples::{sample_pdf, sample_pdf_of_words, scanned_pdf};
pub use photos::{Lines, PhotoReport, PhotoView, VIEW_WIDTH, check_lines, check_photos};
pub use readable::{Reading, readable};
pub use reason::Unprepared;
pub use region::{Crop, MIN_REGION_PIXELS, RegionRefusal};
pub use render::{THUMBNAIL_MAX_WIDTH, thumbnail};
pub use text_source::{PASSAGE_CHARS, TextSource};
pub use video::{VideoSource, video_mime};
pub use walk::Bounds;
#[cfg(any(test, feature = "test-support"))]
pub use word::{sample_docx, with_picture};
pub use written::read_draft;

#[derive(Debug, Error)]
pub enum MediaError {
    #[error("Could not read {path}: {message}")]
    Read { path: String, message: String },
    #[error("This file type is not supported yet")]
    UnsupportedKind,
    #[error("The PDF could not be opened: {0}")]
    Pdf(String),
    #[error("The PDF is password-protected")]
    Encrypted,
    #[error("The image could not be read: {0}")]
    Image(String),
    #[error("Page {0} does not exist in this file")]
    NoSuchPage(String),
    /// A file that cannot be given to the model as it is; [`Unprepared::code`] names why.
    #[error(transparent)]
    NeedsConversion(#[from] Unprepared),
    #[error("FFmpeg failed: {0}")]
    Tool(String),
    /// The job was paused or cancelled while FFmpeg worked; it was ended, and nothing failed.
    #[error("Stopped before the file was converted")]
    Stopped,
    #[error(
        "This file has changed since it was added to the job. Start a new job with it to read it as it is now"
    )]
    Changed,
    /// One file of a document of pages holds something else now than when it was added.
    #[error(
        "The page's file {0} has changed since it was added to the job. Start a new job with it to read it as it is now"
    )]
    PageChanged(String),
    /// A region of a page that cannot be cut; [`RegionRefusal::code`] names which.
    #[error(transparent)]
    Region(#[from] RegionRefusal),
}

/// Hashes a file and works out what it is, without loading it all into memory twice. FFmpeg,
/// when there is one, gives the length of recordings and videos; without it, a WAV file's
/// header gives its own.
pub fn inspect(path: &Path, ffmpeg: Option<&Ffmpeg>) -> Result<SourceFile, MediaError> {
    let read_err = |e: std::io::Error| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let kind = InputKind::from_path(path).ok_or(MediaError::UnsupportedKind)?;
    let metadata = std::fs::metadata(path).map_err(read_err)?;
    // An image is read whole for its pages, so its fingerprint is taken from the same bytes.
    let (sha256, image_pages) = if kind == InputKind::Image {
        let bytes = std::fs::read(path).map_err(read_err)?;
        let sha256 = hex::encode(Sha256::digest(&bytes));
        (sha256, ImageSource::named(bytes, path).ok())
    } else {
        (hash_file(path)?, None)
    };
    // A PDF's pages, and how many of them are a newspaper's small print, which an estimate
    // prices as such whatever the prompt.
    let (page_count, dense_pages) = match kind {
        InputKind::Pdf => {
            let pdf = PdfSource::open(path)?;
            (Some(pdf.page_count()), Some(pdf.dense_pages()))
        }
        InputKind::Image => (image_pages.map(|i| i.page_count()), None),
        _ => (None, None),
    };
    // A length FFmpeg does not give (none found, or a file whose container does not say it)
    // is left unknown, never zero, so that a recording is never priced as lasting no time; a
    // WAV file's header gives its own.
    let probed = || {
        audio::probe(path, ffmpeg)
            .map(|p| p.duration_ms)
            .filter(|&ms| ms > 0)
    };
    let duration_ms = match kind {
        InputKind::Audio => probed().or_else(|| wav::duration_ms(path)),
        InputKind::Video => probed(),
        _ => None,
    };
    Ok(SourceFile {
        id: SourceId::new(),
        path: path.display().to_string(),
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        sha256,
        size_bytes: metadata.len(),
        modified_ms: modified_ms(&metadata),
        kind,
        page_count,
        duration_ms,
        split_spreads: false,
        even_out_volume: false,
        dense_pages,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        read_as: text_reading(kind, path),
    })
}

/// How the text of a file is read ([`kalamu_core::text_reading`]); `None` for a file of a kind
/// that holds none, or a text that cannot be read, which its job reports. A word processor's file
/// that cannot be read now is read in full once it can.
pub fn text_reading(kind: InputKind, path: &Path) -> Option<TextReading> {
    match kind {
        InputKind::Text => {
            let text = TextSource::open(path).ok()?;
            text.reading().ok().or_else(|| text.reading_once_read())
        }
        InputKind::Pdf => Some(TextReading::PdfByPlace),
        InputKind::Image | InputKind::Audio | InputKind::Video | InputKind::YouTube => None,
    }
}

/// When a file was last modified, in milliseconds since 1970, where the system says.
pub fn modified_ms(metadata: &std::fs::Metadata) -> Option<i64> {
    since_1970(metadata.modified().ok()?)
}

/// A date in milliseconds since 1970; `None` before then.
pub(crate) fn since_1970(date: SystemTime) -> Option<i64> {
    i64::try_from(date.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
}

/// Checks that a file still holds what was hashed when it was added. Its size and modification
/// time settle it when they are known and unchanged; otherwise it is hashed again, so a file
/// touched but not changed is still read. A changed file is refused: what it holds now would be
/// cached under the fingerprint of what it held then.
pub fn check_unchanged(source: &SourceFile) -> Result<(), MediaError> {
    // A document of pages is checked page by page as each is read, so one file moved or
    // replaced fails its page alone (`PageSet`).
    if source.kind == InputKind::YouTube || source.is_page_set() {
        return Ok(());
    }
    let path = Path::new(&source.path);
    let metadata = std::fs::metadata(path).map_err(|e| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    if metadata.len() != source.size_bytes {
        return Err(MediaError::Changed);
    }
    if source.modified_ms.is_some() && modified_ms(&metadata) == source.modified_ms {
        return Ok(());
    }
    if hash_file(path)? == source.sha256 {
        Ok(())
    } else {
        Err(MediaError::Changed)
    }
}

/// [`check_unchanged`] for a document whose files are looked at before a job is made of it: each
/// file of a document of pages is checked too, with nothing decoded, where a run leaves it to
/// the page it fails.
pub fn check_as_added(source: &SourceFile) -> Result<(), MediaError> {
    if source.is_page_set() {
        return page_set::check_files(&source.pages);
    }
    check_unchanged(source)
}

pub fn hash_file(path: &Path) -> Result<String, MediaError> {
    let read_err = |e: std::io::Error| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let mut reader = BufReader::new(File::open(path).map_err(read_err)?);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = reader.read(&mut buf).map_err(read_err)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Checks on a recording or video before a job: FFmpeg missing, no sound track, quiet, long.
pub fn recording_warnings(source: &SourceFile, ffmpeg: Option<&Ffmpeg>) -> Vec<InputWarning> {
    let path = Path::new(&source.path);
    let probe = audio::probe(path, ffmpeg);
    audio::warnings(path, source.kind, probe.as_ref(), ffmpeg)
        .into_iter()
        .map(|kind| InputWarning {
            source_id: source.id,
            kind,
        })
        .collect()
}

#[cfg(test)]
mod tests;
