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
mod draft;
mod expand;
mod ffmpeg;
mod fitted;
mod image_source;
mod look_for;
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
mod wav;

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::time::UNIX_EPOCH;

use kalamu_core::{
    InputKind, InputWarning, PageSample, PieceRef, PreparedInput, SourceFile, SourceId, StopSignal,
    Task, YOUTUBE_LINK,
};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub use audio::{AudioSource, DEFAULT_PIECE_MS, Playback, audio_mime, plan};
pub use draft::read_draft;
pub use expand::{Expanded, Refused, expand, is_apple_double};
pub use ffmpeg::{AudioFormat, Ffmpeg, Probe};
pub use fitted::within_side;
pub use image_source::ImageSource;
pub use look_for::{Bounds, look_for};
pub use page_set::PageSet;
pub use pdf::PdfSource;
#[cfg(any(test, feature = "test-support"))]
pub use pdf::sample_pdf;
pub use photos::{PhotoReport, PhotoView, VIEW_WIDTH, check_photos};
pub use readable::{Reading, readable};
pub use reason::Unprepared;
pub use region::{Crop, MIN_REGION_PIXELS, RegionRefusal};
pub use render::{THUMBNAIL_MAX_WIDTH, thumbnail};
pub use text_source::TextSource;
pub use video::{VideoSource, video_mime};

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
    })
}

/// When a file was last modified, in milliseconds since 1970, where the system says.
pub(crate) fn modified_ms(metadata: &std::fs::Metadata) -> Option<i64> {
    let since = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(since.as_millis()).ok()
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

/// A source opened for processing: parsed once, then asked for one piece at a time.
pub enum OpenSource {
    Pdf(Box<PdfSource>),
    Image(ImageSource),
    /// A document of image files, read as its pages in its order.
    Pages(PageSet),
    /// A recording, or the sound track of a video.
    Audio(AudioSource),
    /// A video file sent whole with picture and sound (quick decisions on Gemini Decision 2).
    Video(VideoSource),
    /// Plain text, Markdown, CSV or Word, for summaries.
    Text(TextSource),
    /// A YouTube video's address; the provider reads the video itself.
    YouTube(String),
}

impl OpenSource {
    pub fn open(source: &SourceFile, ffmpeg: Option<&Ffmpeg>) -> Result<Self, MediaError> {
        Self::open_with_stop(source, ffmpeg, &StopSignal::default())
    }

    /// [`Self::open`] for a job's run: FFmpeg's work on a recording (the pass that finds its
    /// pauses, each piece cut) ends as soon as `stop` is raised, with [`MediaError::Stopped`].
    pub fn open_with_stop(
        source: &SourceFile,
        ffmpeg: Option<&Ffmpeg>,
        stop: &StopSignal,
    ) -> Result<Self, MediaError> {
        Self::open_for_task(Task::AudioTranscription, source, ffmpeg, stop)
    }

    /// [`Self::open_with_stop`] for a specific `task`: in [`Task::QuickDecision`], video files
    /// are opened whole ([`Self::Video`]) so picture and sound reach the decision model together;
    /// in transcription, video files open as their sound track ([`Self::Audio`]).
    pub fn open_for_task(
        task: Task,
        source: &SourceFile,
        ffmpeg: Option<&Ffmpeg>,
        stop: &StopSignal,
    ) -> Result<Self, MediaError> {
        // A document of images, or an image, is read with its pages' preparations (#53); a
        // PDF has none yet.
        if source.is_page_set() {
            return Ok(Self::Pages(
                PageSet::new(source.pages.clone()).prepared_by(source.prepared.clone()),
            ));
        }
        let path = Path::new(&source.path);
        match source.kind {
            InputKind::Pdf => Ok(Self::Pdf(Box::new(PdfSource::open(path)?))),
            InputKind::Image => Ok(Self::Image(
                ImageSource::open(path)?.prepared_by(&source.prepared, &source.sha256),
            )),
            InputKind::Video if task == Task::QuickDecision => {
                Ok(Self::Video(VideoSource::open(source)))
            }
            InputKind::Audio | InputKind::Video => Ok(Self::Audio(AudioSource::open_with_stop(
                source, ffmpeg, stop,
            )?)),
            InputKind::Text => Ok(Self::Text(TextSource::open(path)?)),
            InputKind::YouTube => Ok(Self::YouTube(source.path.clone())),
        }
    }

    /// The pieces to process, in reading order: every page, each spread as two pages when the
    /// user asked for it (a prepared page as two pages exactly when its preparation has a
    /// fold), and only the pages of `sample` when trying a sample; recordings in
    /// pieces of at most about `piece_ms`, cut at pauses (which decodes the whole file).
    /// Empty for a recording whose pass was stopped; see [`Self::try_pieces`].
    pub fn pieces(&self, split_spreads: bool, sample: PageSample, piece_ms: u64) -> Vec<PieceRef> {
        self.try_pieces(split_spreads, sample, piece_ms)
            .unwrap_or_default()
    }

    /// [`Self::pieces`], or [`MediaError::Stopped`] when the source was opened with a stop
    /// signal that was raised while a recording's pauses were being found. That is the only
    /// error: a pass that fails otherwise cuts at fixed marks.
    pub fn try_pieces(
        &self,
        split_spreads: bool,
        sample: PageSample,
        piece_ms: u64,
    ) -> Result<Vec<PieceRef>, MediaError> {
        let mut pieces = Vec::new();
        let pages = match self {
            Self::Pdf(pdf) => pdf.page_count(),
            Self::Image(img) => img.page_count(),
            Self::Pages(set) => set.page_count(),
            Self::Audio(audio) => return audio.try_pieces(piece_ms),
            // A video file in a quick decision and a YouTube link are each sent whole.
            Self::Video(_) | Self::Text(_) | Self::YouTube(_) => {
                return Ok(vec![PieceRef::Whole]);
            }
        };
        for number in sample.pages(pages) {
            let spread = match self {
                Self::Pdf(pdf) => split_spreads && pdf.is_spread(number),
                Self::Image(img) => img.splits(number, split_spreads),
                Self::Pages(set) => set.splits(number, split_spreads),
                Self::Audio(_) | Self::Video(_) | Self::Text(_) | Self::YouTube(_) => false,
            };
            if spread {
                for half in [kalamu_core::PageHalf::Left, kalamu_core::PageHalf::Right] {
                    pieces.push(PieceRef::Page {
                        number,
                        half: Some(half),
                    });
                }
            } else {
                pieces.push(PieceRef::page(number));
            }
        }
        Ok(pieces)
    }

    /// The pieces a correction sends: every page of a PDF (its text layer, so spreads are not
    /// split), the pages or passages of a text file; only those of `sample` when trying a
    /// sample, a text file's passages counted as its pages. Images and recordings hold no text
    /// to correct.
    pub fn text_pieces(&self, sample: PageSample) -> Result<Vec<PieceRef>, MediaError> {
        let pieces: Vec<PieceRef> = match self {
            Self::Pdf(pdf) => (1..=pdf.page_count()).map(PieceRef::page).collect(),
            Self::Text(text) => text.sections()?.into_iter().map(|(p, _)| p).collect(),
            Self::Image(_)
            | Self::Pages(_)
            | Self::Audio(_)
            | Self::Video(_)
            | Self::YouTube(_) => {
                return Err(MediaError::NeedsConversion(Unprepared::NoTextToCorrect));
            }
        };
        let kept = sample.pages(pieces.len() as u32);
        Ok(kept
            .into_iter()
            .filter_map(|n| pieces.get((n as usize).checked_sub(1)?).cloned())
            .collect())
    }

    /// The text a page or passage holds before any model reads it, as a correction sends it.
    pub fn text_of(&self, piece: &PieceRef) -> Result<String, MediaError> {
        self.piece_text(piece)
    }

    /// The text of a page or passage, for a model that reads text only: a PDF page's text
    /// layer, or a text file's page or passage.
    fn piece_text(&self, piece: &PieceRef) -> Result<String, MediaError> {
        let text = match (self, piece) {
            (Self::Pdf(pdf), PieceRef::Page { number, .. }) => pdf.page_text(*number)?,
            (Self::Text(text), PieceRef::Page { .. } | PieceRef::Passage { .. }) => {
                text.section(piece)?
            }
            _ => {
                return Err(MediaError::NeedsConversion(Unprepared::NoTextForModel));
            }
        };
        if !text.chars().any(char::is_alphanumeric) {
            return Err(MediaError::NeedsConversion(Unprepared::PageWithoutText(
                piece.label(),
            )));
        }
        Ok(text)
    }

    /// One piece of a recording converted to listen to; see [`AudioSource::listening_copy`].
    pub fn listening_copy(
        &self,
        piece: &PieceRef,
        playback: &Playback,
    ) -> Result<PreparedInput, MediaError> {
        match self {
            Self::Audio(audio) => audio.listening_copy(piece, playback),
            _ => Err(MediaError::UnsupportedKind),
        }
    }

    /// Whole pages `first..=last` of a PDF as one input, for a model that reads several pages
    /// in one call. Only a PDF read as pages (not split into halves) has them.
    pub fn prepare_pages(
        &self,
        first: u32,
        last: u32,
        accepted: &[&str],
        file_stem: &str,
    ) -> Result<PreparedInput, MediaError> {
        let Self::Pdf(pdf) = self else {
            return Err(MediaError::UnsupportedKind);
        };
        if !accepted.contains(&"application/pdf") {
            return Err(MediaError::NeedsConversion(Unprepared::NoPdfOfPages));
        }
        Ok(PreparedInput {
            piece: PieceRef::page(first),
            file_name: format!("{file_stem}-p{first}-{last}.pdf"),
            mime: "application/pdf".into(),
            bytes: pdf.pages_pdf(first, last)?.into(),
        })
    }

    /// One piece in the first of `accepted` MIME types this crate can produce.
    pub fn prepare(
        &self,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
    ) -> Result<PreparedInput, MediaError> {
        self.prepare_within(piece, accepted, file_stem, None)
    }

    /// [`OpenSource::prepare`] for a model whose requests weigh at most `most_bytes`: a
    /// recording heavier than that is converted rather than sent as it is.
    pub fn prepare_within(
        &self,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
        most_bytes: Option<u64>,
    ) -> Result<PreparedInput, MediaError> {
        self.prepare_drawn(piece, accepted, file_stem, most_bytes, None)
    }

    /// [`OpenSource::prepare_within`] for a model that reads pictures no larger than `max_side`
    /// pixels on their longest side, when it has such a limit: the piece made to fit
    /// ([`within_side`]), a PDF's page drawn at once at the size it would be made to fit
    /// rather than drawn in full, written, read back and made smaller
    /// ([`render::first_page_png_within`]). Without a limit, the piece as
    /// [`OpenSource::prepare_within`] gives it.
    pub fn prepare_fitted(
        &self,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
        most_bytes: Option<u64>,
        max_side: Option<u32>,
    ) -> Result<PreparedInput, MediaError> {
        let input = self.prepare_drawn(piece, accepted, file_stem, most_bytes, max_side)?;
        match max_side {
            Some(side) => within_side(input, side),
            None => Ok(input),
        }
    }

    /// The piece, a PDF's page drawn for a model that reads images only within `max_side`
    /// when there is one.
    fn prepare_drawn(
        &self,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
        most_bytes: Option<u64>,
        max_side: Option<u32>,
    ) -> Result<PreparedInput, MediaError> {
        if let Self::Audio(audio) = self {
            return audio.prepare(piece, accepted, file_stem, most_bytes);
        }
        if let Self::Video(video) = self {
            return video.prepare(piece, accepted, file_stem, most_bytes);
        }
        if let Self::YouTube(url) = self {
            return youtube_link(url, piece, accepted, file_stem);
        }
        if *piece == PieceRef::Whole {
            return self.prepare_whole(accepted, file_stem);
        }
        readable(self.kind(), Reading::Pieces, accepted)?;
        // A model that reads text only (a correction, a text model reading a page) gets the
        // piece's text.
        let text_only = accepted == ["text/plain"];
        if text_only || matches!(piece, PieceRef::Passage { .. }) || matches!(self, Self::Text(_)) {
            if !accepted.contains(&"text/plain") {
                return Err(MediaError::NeedsConversion(Unprepared::NoTextFiles));
            }
            let text = self.piece_text(piece)?;
            let label = piece.descriptor().replace(':', "-");
            return Ok(PreparedInput {
                piece: piece.clone(),
                file_name: format!("{file_stem}-{label}.txt"),
                mime: "text/plain".into(),
                bytes: text.into_bytes().into(),
            });
        }
        let PieceRef::Page { number, half } = piece else {
            return Err(MediaError::NoSuchPage(piece.label()));
        };
        let suffix = match half {
            None => String::new(),
            Some(h) => format!("-{h:?}").to_lowercase(),
        };
        let (mime, bytes) = match self {
            Self::Pdf(pdf) => {
                let page = pdf.page_pdf(*number, *half)?;
                if accepted.contains(&"application/pdf") {
                    ("application/pdf".to_string(), page)
                } else if accepted.contains(&"image/png") {
                    // An engine that reads images only (Tesseract): the same page, drawn.
                    let png = match max_side {
                        Some(side) => render::first_page_png_within(page, side)?,
                        None => render::first_page_png(page)?,
                    };
                    ("image/png".to_string(), png)
                } else {
                    return Err(MediaError::NeedsConversion(Unprepared::NoPagesNorImages));
                }
            }
            Self::Image(img) => img.prepare(*number, *half, accepted)?,
            Self::Pages(set) => set.prepare(*number, *half, accepted)?,
            Self::Audio(_) | Self::Video(_) | Self::Text(_) | Self::YouTube(_) => {
                unreachable_audio()?
            }
        };
        let ext = mime
            .rsplit('/')
            .next()
            .unwrap_or("bin")
            .replace("jpeg", "jpg");
        Ok(PreparedInput {
            piece: piece.clone(),
            file_name: format!("{file_stem}-p{number}{suffix}.{ext}"),
            mime,
            bytes: bytes.into(),
        })
    }

    /// The part of a page a region covers, cut from the original at full resolution, as an
    /// image a provider accepts (#84). `region` is in fractions of the piece as the review shows
    /// it (`kalamu_core::regions`), cut exactly and clamped to the piece. A PDF page is drawn at
    /// [`render::DPI`] with only that part in view, so a small box is as sharp as the page
    /// allows; an image is cut at its own pixels after its EXIF turn. Always a picture, PNG
    /// where accepted, even for a model that reads PDFs.
    pub fn prepare_region(
        &self,
        piece: &PieceRef,
        region: Crop,
        accepted: &[&str],
        file_stem: &str,
    ) -> Result<PreparedInput, MediaError> {
        if matches!(
            self,
            Self::Audio(_) | Self::Video(_) | Self::Text(_) | Self::YouTube(_)
        ) {
            return Err(RegionRefusal::NoPage.into());
        }
        if !accepted
            .iter()
            .any(|m| matches!(*m, "image/png" | "image/jpeg"))
        {
            return Err(RegionRefusal::NoImages.into());
        }
        let PieceRef::Page { number, half } = piece else {
            return Err(MediaError::NoSuchPage(piece.label()));
        };
        let fractions = region.clamped()?;
        let (mime, bytes) = match self {
            Self::Pdf(pdf) => {
                let (page, (w, h)) = pdf.region_pdf(*number, *half, fractions)?;
                let pixels = |points: f32| points * render::DPI / 72.0;
                if pixels(w).min(pixels(h)) < MIN_REGION_PIXELS as f32 {
                    return Err(RegionRefusal::TooSmall.into());
                }
                let png = render::first_page_png(page)?;
                if accepted.contains(&"image/png") {
                    ("image/png".to_string(), png)
                } else {
                    let drawn = image::load_from_memory(&png)
                        .map_err(|e| MediaError::Image(e.to_string()))?;
                    image_source::encode(&drawn, accepted)?
                }
            }
            Self::Image(img) => img.prepare_region(*number, *half, fractions, accepted)?,
            Self::Pages(set) => set.prepare_region(*number, *half, fractions, accepted)?,
            Self::Audio(_) | Self::Video(_) | Self::Text(_) | Self::YouTube(_) => {
                unreachable_audio()?
            }
        };
        let suffix = match half {
            None => String::new(),
            Some(h) => format!("-{h:?}").to_lowercase(),
        };
        let ext = mime
            .rsplit('/')
            .next()
            .unwrap_or("bin")
            .replace("jpeg", "jpg");
        Ok(PreparedInput {
            piece: piece.clone(),
            file_name: format!("{file_stem}-p{number}{suffix}-region.{ext}"),
            mime,
            bytes: bytes.into(),
        })
    }

    /// Page `number` of an image or a document of images as photographed, turned upright by
    /// its EXIF orientation and with no preparation, made at most `longest` pixels on its
    /// longest side: what the researcher prepares it from (#53). Its width and height are the
    /// photograph's own, before it was made smaller.
    pub fn photographed(&self, number: u32, longest: u32) -> Result<Photographed, MediaError> {
        let img = match self {
            Self::Image(img) => {
                if !img.is_decodable() {
                    return Err(MediaError::NeedsConversion(Unprepared::PhotographFormat));
                }
                img.photographed(number)?
            }
            Self::Pages(set) => set.photographed(number)?,
            _ => return Err(MediaError::UnsupportedKind),
        };
        let (width, height) = (img.width(), img.height());
        let shown = if width.max(height) > longest {
            img.resize(longest, longest, image::imageops::FilterType::Triangle)
        } else {
            img
        };
        let (mime, bytes) = image_source::encode(&shown, &["image/jpeg"])?;
        Ok(Photographed {
            mime,
            bytes,
            width,
            height,
        })
    }

    /// Whether page `number` would be read as two pages without a preparation: the file's
    /// spreads split and the page one of them.
    pub fn splits_as_photographed(&self, number: u32, split_spreads: bool) -> bool {
        split_spreads
            && match self {
                Self::Pdf(pdf) => pdf.is_spread(number),
                Self::Image(img) => img.is_spread(number),
                Self::Pages(set) => set.is_spread(number),
                Self::Audio(_) | Self::Video(_) | Self::Text(_) | Self::YouTube(_) => false,
            }
    }

    /// The kind of source it was opened from; a video's sound track counts as a recording.
    pub fn kind(&self) -> InputKind {
        match self {
            Self::Pdf(_) => InputKind::Pdf,
            Self::Image(_) | Self::Pages(_) => InputKind::Image,
            Self::Audio(_) => InputKind::Audio,
            Self::Video(_) => InputKind::Video,
            Self::Text(_) => InputKind::Text,
            Self::YouTube(_) => InputKind::YouTube,
        }
    }

    /// Problems likely to hurt the result, found from page sizes and metadata only.
    pub fn warnings(&self, source_id: SourceId) -> Vec<InputWarning> {
        let kinds = match self {
            Self::Pdf(pdf) => checks::pdf_warnings(pdf),
            Self::Image(img) => checks::image_warnings(img.shape()),
            Self::Pages(set) => set.warnings(),
            // Recordings are checked with FFmpeg by `recording_warnings`; a YouTube video is not
            // seen before the provider reads it.
            Self::Audio(_) | Self::Video(_) | Self::Text(_) | Self::YouTube(_) => Vec::new(),
        };
        kinds
            .into_iter()
            .map(|kind| InputWarning { source_id, kind })
            .collect()
    }
}

impl OpenSource {
    /// The whole document, for an analysis: a PDF as it is, a photographed page as an image,
    /// other documents as text.
    fn prepare_whole(
        &self,
        accepted: &[&str],
        file_stem: &str,
    ) -> Result<PreparedInput, MediaError> {
        readable(self.kind(), Reading::Whole, accepted)?;
        let (mime, bytes) = match self {
            Self::Pdf(pdf) => ("application/pdf".to_string(), pdf.whole()?),
            Self::Text(text) => ("text/plain".to_string(), text.text()?.into_bytes()),
            // Several files are not one request; the engine refuses an analysis of them before
            // this is reached.
            Self::Pages(_) => {
                return Err(MediaError::NeedsConversion(Unprepared::AnalysisOfPages));
            }
            // One image per call: the pages of a multi-page TIFF would be read apart.
            Self::Image(img) if img.page_count() > 1 => {
                return Err(MediaError::NeedsConversion(
                    Unprepared::AnalysisOfImagePages(img.page_count()),
                ));
            }
            Self::Image(img) => img.prepare(1, None, accepted)?,
            _ => {
                return Err(MediaError::NeedsConversion(Unprepared::DocumentKind));
            }
        };
        let ext = mime
            .rsplit('/')
            .next()
            .unwrap_or("bin")
            .replace("jpeg", "jpg")
            .replace("plain", "txt");
        Ok(PreparedInput {
            piece: PieceRef::Whole,
            file_name: format!("{file_stem}.{ext}"),
            mime,
            bytes: bytes.into(),
        })
    }
}

/// A page as photographed, made smaller to be shown: [`OpenSource::photographed`].
#[derive(Debug, Clone)]
pub struct Photographed {
    pub mime: String,
    pub bytes: Vec<u8>,
    /// The photograph's own width and height in pixels, turned upright.
    pub width: u32,
    pub height: u32,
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

/// A YouTube video as its link, for a model that reads YouTube links.
fn youtube_link(
    url: &str,
    piece: &PieceRef,
    accepted: &[&str],
    file_stem: &str,
) -> Result<PreparedInput, MediaError> {
    if !accepted.contains(&YOUTUBE_LINK) {
        return Err(MediaError::NeedsConversion(Unprepared::NoYouTube));
    }
    Ok(PreparedInput {
        piece: piece.clone(),
        mime: YOUTUBE_LINK.to_string(),
        bytes: url.as_bytes().to_vec().into(),
        file_name: file_stem.to_string(),
    })
}

/// Audio returns earlier in `prepare`; this keeps the match exhaustive without a panic.
fn unreachable_audio() -> Result<(String, Vec<u8>), MediaError> {
    Err(MediaError::UnsupportedKind)
}

#[cfg(test)]
mod tests;
