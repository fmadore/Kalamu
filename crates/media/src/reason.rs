//! Why a file could not be read or cut, as an id the interface words in its own language: the
//! English sentence stays the error's own (the log, the exports and `provenance.json` write
//! it), and [`MediaError::reason`] gives the id, the values it names and the technical words a
//! library or FFmpeg gave, which stay untranslated.

use kalamu_core::FailureReason;
use thiserror::Error;

use crate::MediaError;

/// A file that cannot be given to the model as it is, and why.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Unprepared {
    #[error("This file holds no text to correct. Extract its text first, then correct the result.")]
    NoTextToCorrect,
    #[error(
        "This model reads text only, and this file has none. Choose a model that reads PDFs and images."
    )]
    NoTextForModel,
    /// The page's label.
    #[error(
        "Page {0} has no text to read: it is a scan without a text layer. Extract its text first, or choose a model that reads page images."
    )]
    PageWithoutText(String),
    #[error("This model does not read PDFs of several pages.")]
    NoPdfOfPages,
    #[error("This model cannot read text files.")]
    NoTextFiles,
    #[error(
        "This model reads text only. Extract the text first, then analyse the result, or choose a model that reads PDFs and images."
    )]
    AnalysisOfTextOnly,
    #[error(
        "This model does not read PDFs whole. Extract the text first, then analyse the result, or choose a model that reads PDFs."
    )]
    NoWholePdf,
    #[error("This model does not accept images.")]
    NoImages,
    /// The images' format, as `TIFF`.
    #[error(
        "This model does not accept {0} images and they cannot be converted yet. Convert them to JPEG or PNG, or choose Gemini, which reads them directly."
    )]
    ImageFormat(String),
    #[error("This model reads neither PDF pages nor page images.")]
    NoPagesNorImages,
    #[error("This photograph cannot be shown: convert it to JPEG or PNG first.")]
    PhotographFormat,
    #[error(
        "An analysis reads a document as one file. Extract the text of these pages first, then analyse the result."
    )]
    AnalysisOfPages,
    /// The image's pages.
    #[error(
        "This image holds {0} pages, and an analysis reads a document as one. Save the pages as a single PDF to analyse them together."
    )]
    AnalysisOfImagePages(u32),
    #[error("This model cannot read this kind of document.")]
    DocumentKind,
    #[error("This model cannot read YouTube videos. Choose a Gemini model that reads them.")]
    NoYouTube,
    #[error("This model cannot read recordings. Choose a model that reads audio.")]
    NoAudio,
    #[error("This model cannot read video files. Choose Gemini Decision 2.")]
    NoVideo,
    /// The video's container extension, as `MKV`.
    #[error(
        "This model does not accept {0} video files directly. Convert the video to MP4 or WebM first."
    )]
    VideoFormat(String),
    /// The video's size and the model's limit, in MB.
    #[error(
        "This video is {mb} MB, above the {max_mb} MB this model accepts in one request. Trim or compress it first."
    )]
    VideoTooLarge { mb: u64, max_mb: u64 },
    #[error("Reading this file needs FFmpeg, which was not found next to the app.")]
    ReadingNeedsFfmpeg,
    #[error(
        "This model needs the recording converted or split, which needs FFmpeg; it was not found next to the app."
    )]
    ConvertingNeedsFfmpeg,
    #[error("No audio format this model takes can be written.")]
    NoAudioFormat,
    #[error("Playing this recording needs FFmpeg, which was not found next to the app.")]
    PlayingNeedsFfmpeg,
    #[error("No audio format to play")]
    NoPlayingFormat,
}

impl Unprepared {
    /// The id the interface words it from.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoTextToCorrect => "media.no_text_to_correct",
            Self::NoTextForModel => "media.no_text_for_model",
            Self::PageWithoutText(_) => "media.page_without_text",
            Self::NoPdfOfPages => "media.no_pdf_of_pages",
            Self::NoTextFiles => "media.no_text_files",
            Self::AnalysisOfTextOnly => "media.analysis_of_text_only",
            Self::NoWholePdf => "media.no_whole_pdf",
            Self::NoImages => "media.no_images",
            Self::ImageFormat(_) => "media.image_format",
            Self::NoPagesNorImages => "media.no_pages_nor_images",
            Self::PhotographFormat => "media.photograph_format",
            Self::AnalysisOfPages => "media.analysis_of_pages",
            Self::AnalysisOfImagePages(_) => "media.analysis_of_image_pages",
            Self::DocumentKind => "media.document_kind",
            Self::NoYouTube => "media.no_youtube",
            Self::NoAudio => "media.no_audio",
            Self::NoVideo => "media.no_video",
            Self::VideoFormat(_) => "media.video_format",
            Self::VideoTooLarge { .. } => "media.video_too_large",
            Self::ReadingNeedsFfmpeg => "media.reading_needs_ffmpeg",
            Self::ConvertingNeedsFfmpeg => "media.converting_needs_ffmpeg",
            Self::NoAudioFormat => "media.no_audio_format",
            Self::PlayingNeedsFfmpeg => "media.playing_needs_ffmpeg",
            Self::NoPlayingFormat => "media.no_playing_format",
        }
    }

    fn reason(&self) -> FailureReason {
        let reason = FailureReason::new(self.code());
        match self {
            Self::PageWithoutText(page) => reason.with_param("page", page.clone()),
            Self::AnalysisOfImagePages(pages) => reason.with_param("pages", pages.to_string()),
            Self::ImageFormat(format) => reason.with_param("format", format.clone()),
            Self::VideoFormat(format) => reason.with_param("format", format.clone()),
            Self::VideoTooLarge { mb, max_mb } => reason
                .with_param("mb", mb.to_string())
                .with_param("max_mb", max_mb.to_string()),
            _ => reason,
        }
    }
}

impl MediaError {
    /// The id the interface words the failure from.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Read { .. } => "media.read",
            Self::UnsupportedKind => "media.unsupported",
            Self::Pdf(_) => "media.pdf",
            Self::Encrypted => "media.encrypted",
            Self::Image(_) => "media.image",
            Self::NoSuchPage(_) => "media.no_such_page",
            Self::NeedsConversion(why) => why.code(),
            Self::Tool(_) => "media.ffmpeg",
            Self::Stopped => "provider.interrupted",
            Self::Changed => "media.changed",
            Self::PageChanged(_) => "media.page_changed",
            Self::Region(r) => r.code(),
            Self::Captions(refused) => match refused.at() {
                Some(_) => "media.captions",
                None => "media.no_captions",
            },
            Self::OcrXml(_) => "media.ocr_xml",
        }
    }

    /// The failure as the interface words it: [`Self::code`], the values its sentence names
    /// (a page, a file's name), and as the detail the words of the system, the library or
    /// FFmpeg; a file that could not be read is named by its file's name, never its path.
    pub fn reason(&self) -> FailureReason {
        let reason = FailureReason::new(self.code());
        match self {
            Self::Read { path, message } => match file_name(path) {
                Some(file) => reason.with_param("file", file).with_detail(message),
                None => reason.with_detail(message),
            },
            Self::Pdf(words) | Self::Image(words) | Self::Tool(words) => reason.with_detail(words),
            Self::NoSuchPage(page) => reason.with_param("page", page.clone()),
            Self::PageChanged(file) => reason.with_param("file", file.clone()),
            Self::NeedsConversion(why) => why.reason(),
            Self::Captions(refused) => match refused.at() {
                Some((subtitle, line)) => reason
                    .with_param("subtitle", subtitle.to_string())
                    .with_param("line", line.to_string()),
                None => reason,
            },
            Self::OcrXml(refused) => {
                let mut r = reason
                    .with_param("line", refused.line.to_string())
                    .with_detail(&refused.message);
                if let Some(el) = &refused.element {
                    r = r.with_param("element", el.clone());
                }
                r
            }
            Self::UnsupportedKind
            | Self::Encrypted
            | Self::Stopped
            | Self::Changed
            | Self::Region(_) => reason,
        }
    }
}

/// The last part of a path, whichever system wrote it.
fn file_name(path: &str) -> Option<String> {
    path.rsplit(['/', '\\'])
        .next()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_not_read_is_named_by_its_name_alone() {
        let read = MediaError::Read {
            path: r"C:\Users\someone\Archives\registre.pdf".into(),
            message: "The system cannot find the file specified. (os error 2)".into(),
        };
        let reason = read.reason();
        assert_eq!(reason.id, "media.read");
        assert_eq!(
            reason
                .params
                .and_then(|p| p.get("file").cloned())
                .as_deref(),
            Some("registre.pdf")
        );
        assert_eq!(
            reason.detail.as_deref(),
            Some("The system cannot find the file specified. (os error 2)")
        );
        let unix = MediaError::Read {
            path: "/home/someone/registre.pdf".into(),
            message: "No such file or directory (os error 2)".into(),
        };
        assert!(!format!("{:?}", unix.reason()).contains("/home/someone"));
    }

    #[test]
    fn a_page_without_text_names_its_page_and_keeps_its_english_sentence() {
        let e = MediaError::from(Unprepared::PageWithoutText("3".into()));
        assert!(e.to_string().starts_with("Page 3 has no text to read"));
        let reason = e.reason();
        assert_eq!(reason.id, "media.page_without_text");
        assert_eq!(
            reason
                .params
                .and_then(|p| p.get("page").cloned())
                .as_deref(),
            Some("3")
        );
        // FFmpeg's own words are the detail, untranslated.
        let ffmpeg = MediaError::Tool("moov atom not found".into()).reason();
        assert_eq!(
            (ffmpeg.id.as_str(), ffmpeg.detail.as_deref()),
            ("media.ffmpeg", Some("moov atom not found"))
        );
    }
}
