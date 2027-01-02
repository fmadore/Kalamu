//! A source file opened for processing: its pieces listed, and each prepared in a form the model
//! that reads it accepts.

use std::path::Path;

use kalamu_core::{
    InputKind, InputWarning, PagesRead, PieceRef, Preparation, PreparedInput, SourceFile, SourceId,
    StopSignal, Task, YOUTUBE_LINK,
};

use crate::audio::{AudioSource, Playback};
use crate::ffmpeg::Ffmpeg;
use crate::fitted::within_side;
use crate::image_source::{self, ImageSource};
use crate::page_set::PageSet;
use crate::pdf::PdfSource;
use crate::readable::{Reading, readable};
use crate::reason::Unprepared;
use crate::region::{Crop, MIN_REGION_PIXELS, RegionRefusal};
use crate::text_source::TextSource;
use crate::video::VideoSource;
use crate::{MediaError, check_unchanged, checks, render};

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
        // Imported files (subtitles, PAGE/ALTO XML) are never prepared for a model.
        if source.kind.is_imported() {
            return Err(MediaError::UnsupportedKind);
        }
        // A document of images, or an image, is read with its pages' preparations (#53); a
        // PDF has none yet.
        if source.is_page_set() {
            return Ok(Self::Pages(
                PageSet::new(source.pages.clone()).prepared_by(source.prepared.clone()),
            ));
        }
        let path = Path::new(&source.path);
        match source.kind {
            InputKind::Pdf => Ok(Self::Pdf(Box::new(
                PdfSource::open(path)?.read_as(source.read_as),
            ))),
            InputKind::Image => Ok(Self::Image(
                ImageSource::open(path)?.prepared_by(&source.prepared, &source.sha256),
            )),
            InputKind::Video if task == Task::QuickDecision => {
                Ok(Self::Video(VideoSource::open(source)))
            }
            InputKind::Audio | InputKind::Video => Ok(Self::Audio(AudioSource::open_with_stop(
                source, ffmpeg, stop,
            )?)),
            InputKind::Text => Ok(Self::Text(TextSource::of_job(source)?)),
            InputKind::YouTube => Ok(Self::YouTube(source.path.clone())),
            InputKind::Captions | InputKind::OcrXml => Err(MediaError::UnsupportedKind),
        }
    }

    /// The pieces to process, in reading order: every page, each spread as two pages when the
    /// user asked for it (a prepared page as two pages exactly when its preparation has a
    /// fold), and only those of `pages` when some were chosen or a sample is tried; recordings
    /// in pieces of at most about `piece_ms`, cut at pauses (which decodes the whole file).
    /// Empty for a recording whose pass was stopped; see [`Self::try_pieces`].
    pub fn pieces(
        &self,
        split_spreads: bool,
        pages: impl Into<PagesRead>,
        piece_ms: u64,
    ) -> Vec<PieceRef> {
        self.try_pieces(split_spreads, pages, piece_ms)
            .unwrap_or_default()
    }

    /// [`Self::pieces`], or [`MediaError::Stopped`] when the source was opened with a stop
    /// signal that was raised while a recording's pauses were being found. That is the only
    /// error: a pass that fails otherwise cuts at fixed marks.
    pub fn try_pieces(
        &self,
        split_spreads: bool,
        pages: impl Into<PagesRead>,
        piece_ms: u64,
    ) -> Result<Vec<PieceRef>, MediaError> {
        let mut pieces = Vec::new();
        let count = match self {
            Self::Pdf(pdf) => pdf.page_count(),
            Self::Image(img) => img.page_count(),
            Self::Pages(set) => set.page_count(),
            Self::Audio(audio) => return audio.try_pieces(piece_ms),
            // A video file in a quick decision and a YouTube link are each sent whole.
            Self::Video(_) | Self::Text(_) | Self::YouTube(_) => {
                return Ok(vec![PieceRef::Whole]);
            }
        };
        for number in pages.into().of(count) {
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
    /// split), the pages or passages of a text file; only those of `pages` when some were
    /// chosen or a sample is tried, a text file's passages counted as its pages. Images and
    /// recordings hold no text to correct.
    pub fn text_pieces(&self, pages: impl Into<PagesRead>) -> Result<Vec<PieceRef>, MediaError> {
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
        Ok(pages.into().among(pieces))
    }

    /// The pages or passages of a text that hold no letter nor figure: known to say nothing
    /// before any model is asked. Of any other source, none is: a page without a text layer may
    /// be a scan.
    pub fn blank_pieces(&self) -> Result<Vec<PieceRef>, MediaError> {
        let Self::Text(text) = self else {
            return Ok(Vec::new());
        };
        let blank = |text: &str| !text.chars().any(char::is_alphanumeric);
        let sections = text.sections()?.into_iter();
        Ok(sections
            .filter(|(_, text)| blank(text))
            .map(|(piece, _)| piece)
            .collect())
    }

    /// The text of each page of a PDF or a text, or of each passage, line by line, by its
    /// number: what a bibliography is looked for in. Empty for a page without text; no page at
    /// all of a photograph or a recording.
    pub fn page_texts(&self) -> Result<Vec<(u32, String)>, MediaError> {
        match self {
            Self::Pdf(pdf) => {
                let pages: Vec<_> = (1..=pdf.page_count()).map(|n| (n, None)).collect();
                Ok((1..).zip(pdf.texts(&pages)?).collect())
            }
            Self::Text(text) => {
                let mut pages: Vec<(u32, String)> = Vec::new();
                for (piece, text) in text.sections()? {
                    let (PieceRef::Page { number, .. }
                    | PieceRef::Passage { number }
                    | PieceRef::Chapter { number, .. }) = piece
                    else {
                        continue;
                    };
                    match pages.last_mut() {
                        // The two halves of a page.
                        Some((last, page)) if *last == number => {
                            page.push('\n');
                            page.push_str(&text);
                        }
                        _ => pages.push((number, text)),
                    }
                }
                Ok(pages)
            }
            _ => Ok(Vec::new()),
        }
    }

    /// Whether the passages of [`Self::text_pieces`] are cut otherwise than an earlier version
    /// cut them ([`TextSource::cut_anew`]).
    pub fn cut_anew(&self) -> Result<bool, MediaError> {
        match self {
            Self::Text(text) => text.cut_anew(),
            _ => Ok(false),
        }
    }

    /// The text a page or passage holds before any model reads it, as a correction sends it.
    pub fn text_of(&self, piece: &PieceRef) -> Result<String, MediaError> {
        self.piece_text(piece)
    }

    /// [`Self::text_of`] each of several pieces, none for one without text: a PDF is gone
    /// through once for all of them.
    pub fn texts_of(&self, pieces: &[&PieceRef]) -> Vec<Option<String>> {
        let page = |piece: &&PieceRef| match piece {
            PieceRef::Page { number, half } => Some((*number, *half)),
            _ => None,
        };
        if let Self::Pdf(pdf) = self
            && let Some(pages) = pieces.iter().map(page).collect::<Option<Vec<_>>>()
            && let Ok(texts) = pdf.page_texts(&pages)
        {
            let holds = |text: &String| text.chars().any(char::is_alphanumeric);
            return texts.into_iter().map(|t| Some(t).filter(holds)).collect();
        }
        pieces
            .iter()
            .map(|piece| self.text_of(piece).ok())
            .collect()
    }

    /// The text of a page or passage, for a model that reads text only: a PDF page's text
    /// layer, or a text file's page or passage.
    fn piece_text(&self, piece: &PieceRef) -> Result<String, MediaError> {
        let text = match (self, piece) {
            (Self::Pdf(pdf), PieceRef::Page { number, half }) => pdf.page_text(*number, *half)?,
            (
                Self::Text(text),
                PieceRef::Page { .. } | PieceRef::Passage { .. } | PieceRef::Chapter { .. },
            ) => text.section(piece)?,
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

    /// [`OpenSource::prepare_fitted`] for a job's run, which may send the piece days after it
    /// opened `source`: a file read again for it is refused once changed, since the answer would
    /// be kept as that of the file that was added.
    pub fn prepare_as_added(
        &self,
        source: &SourceFile,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
        most_bytes: Option<u64>,
        max_side: Option<u32>,
    ) -> Result<PreparedInput, MediaError> {
        if self.reads_again(piece) {
            check_unchanged(source)?;
        }
        self.prepare_fitted(piece, accepted, file_stem, most_bytes, max_side)
    }

    /// Whether `piece` is taken from the file on the disk rather than from what was read of it
    /// when it was opened. A document's pages look at their own files.
    fn reads_again(&self, piece: &PieceRef) -> bool {
        match self {
            Self::Text(_) | Self::Audio(_) | Self::Video(_) => true,
            Self::Pdf(_) => *piece == PieceRef::Whole,
            Self::Image(_) | Self::Pages(_) | Self::YouTube(_) => false,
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
        if text_only
            || matches!(piece, PieceRef::Passage { .. } | PieceRef::Chapter { .. })
            || matches!(self, Self::Text(_))
        {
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
    /// its EXIF orientation or as its file's own turn says and with no preparation of the
    /// researcher's, made at most `longest` pixels on its longest side: what they prepare it
    /// from (#53). Its width and height are the photograph's own, before it was made smaller.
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

    /// Whether page `number` of an image or a document of images would be a double page once
    /// turned and cropped as `prep` says, whatever its own preparation; `None` when its format
    /// cannot be read here, and for a page of anything else, which nothing turns.
    pub fn is_spread_once(&self, number: u32, prep: &Preparation) -> Option<bool> {
        match self {
            Self::Image(img) => img.is_spread_once(number, prep),
            Self::Pages(set) => set.is_spread_once(number, prep),
            _ => None,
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

    /// What may hurt the result or is not read, found from page sizes, metadata and how a text
    /// is saved.
    pub fn warnings(&self, source_id: SourceId) -> Vec<InputWarning> {
        let kinds = match self {
            Self::Pdf(pdf) => checks::pdf_warnings(pdf),
            Self::Image(img) => checks::image_warnings(img.shape()),
            Self::Pages(set) => set.warnings(),
            Self::Text(text) => text.warning().into_iter().collect(),
            // A recording is checked with FFmpeg as it is added (`inspect_all`); a YouTube video
            // is not seen before the provider reads it.
            Self::Audio(_) | Self::Video(_) | Self::YouTube(_) => Vec::new(),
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
