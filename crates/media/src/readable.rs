//! Whether a model that takes these formats can be given a source of this kind at all, decided
//! from the kind alone. [`OpenSource::prepare`](crate::OpenSource::prepare) asks it before
//! preparing a piece, and the engine asks it before a job is made, so a job a model cannot read
//! is refused up front with the message each piece would otherwise fail with. What depends on
//! the file itself (a scan without a text layer, a TIFF of several pages) is still found piece
//! by piece.

use kalamu_core::{InputKind, YOUTUBE_LINK};

use crate::{MediaError, Unprepared};

/// How a task reads its sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// The whole document at once: an analysis.
    Whole,
    /// Page by page, passage by passage or piece by piece: extraction, contents, correction,
    /// translation, transcription (where videos have their sound track extracted).
    Pieces,
    /// A quick decision: PDFs page by page, images per image, texts whole, audio in segments,
    /// video files whole (picture and sound, requiring `video/*`), and YouTube links.
    Decision,
}

/// Refuses a source of this kind for a model taking `accepted` formats (the provider's for the
/// task, narrowed to the model's), with the message a researcher reads. Recordings are left to
/// FFmpeg when the model reads at least one audio format.
pub fn readable(kind: InputKind, reading: Reading, accepted: &[&str]) -> Result<(), MediaError> {
    let has = |mime: &str| accepted.contains(&mime);
    let images = accepted.iter().any(|m| m.starts_with("image/"));
    let audios = accepted.iter().any(|m| m.starts_with("audio/"));
    let videos = accepted
        .iter()
        .any(|m| m.starts_with("video/") && *m != YOUTUBE_LINK);
    let text_only = accepted == ["text/plain"];
    let refuse = |why: Unprepared| Err(MediaError::NeedsConversion(why));
    match (kind, reading) {
        (InputKind::Audio, _) if audios => Ok(()),
        (InputKind::Audio, _) => refuse(Unprepared::NoAudio),
        (InputKind::Video, Reading::Decision) if videos => Ok(()),
        (InputKind::Video, Reading::Decision) => refuse(Unprepared::NoVideo),
        // For transcription, FFmpeg extracts the sound track of a video into an audio format.
        (InputKind::Video, _) if audios => Ok(()),
        (InputKind::Video, _) => refuse(Unprepared::NoAudio),
        (InputKind::YouTube, _) if has(YOUTUBE_LINK) => Ok(()),
        (InputKind::YouTube, _) => refuse(Unprepared::NoYouTube),
        (InputKind::Captions | InputKind::OcrXml, _) => Err(MediaError::UnsupportedKind),
        (InputKind::Text, _) if has("text/plain") => Ok(()),
        (InputKind::Text, _) => refuse(Unprepared::NoTextFiles),
        (InputKind::Pdf, Reading::Whole) if has("application/pdf") => Ok(()),
        (InputKind::Image, Reading::Whole) if images => Ok(()),
        (InputKind::Pdf | InputKind::Image, Reading::Whole) if text_only => {
            refuse(Unprepared::AnalysisOfTextOnly)
        }
        // A model that reads texts and single page images, not whole PDFs (the offline language
        // models).
        (InputKind::Pdf, Reading::Whole) => refuse(Unprepared::NoWholePdf),
        (InputKind::Image, Reading::Whole) => refuse(Unprepared::DocumentKind),
        // A model that reads text only gets a PDF page's text layer (not in Decision).
        (InputKind::Pdf, Reading::Pieces)
            if text_only || has("application/pdf") || has("image/png") =>
        {
            Ok(())
        }
        (InputKind::Pdf, Reading::Decision) if has("application/pdf") || has("image/png") => Ok(()),
        (InputKind::Pdf, Reading::Pieces | Reading::Decision) => {
            refuse(Unprepared::NoPagesNorImages)
        }
        (InputKind::Image, Reading::Pieces | Reading::Decision) if text_only => {
            refuse(Unprepared::NoTextForModel)
        }
        (InputKind::Image, Reading::Pieces | Reading::Decision) if images => Ok(()),
        (InputKind::Image, Reading::Pieces | Reading::Decision) => refuse(Unprepared::NoImages),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &[&str] = &["text/plain"];
    const ALL: &[&str] = &["application/pdf", "image/png", "image/jpeg", "text/plain"];
    const IMAGES_AND_TEXT: &[&str] = &["image/png", "image/jpeg", "text/plain"];

    #[test]
    fn a_text_model_reads_text_and_a_pdfs_text_layer_but_no_image() {
        assert!(readable(InputKind::Text, Reading::Whole, TEXT).is_ok());
        assert!(readable(InputKind::Pdf, Reading::Pieces, TEXT).is_ok());
        assert!(readable(InputKind::Pdf, Reading::Whole, TEXT).is_err());
        assert!(readable(InputKind::Image, Reading::Whole, TEXT).is_err());
        assert!(readable(InputKind::Image, Reading::Pieces, TEXT).is_err());
    }

    #[test]
    fn a_model_reading_images_but_not_pdfs_reads_pdf_pages_not_whole_pdfs() {
        assert!(readable(InputKind::Image, Reading::Whole, IMAGES_AND_TEXT).is_ok());
        assert!(readable(InputKind::Pdf, Reading::Pieces, IMAGES_AND_TEXT).is_ok());
        assert!(readable(InputKind::Pdf, Reading::Whole, IMAGES_AND_TEXT).is_err());
    }

    #[test]
    fn a_model_reading_everything_reads_every_document() {
        for kind in [InputKind::Pdf, InputKind::Image, InputKind::Text] {
            for reading in [Reading::Whole, Reading::Pieces] {
                assert!(readable(kind, reading, ALL).is_ok());
            }
        }
        assert!(readable(InputKind::YouTube, Reading::Whole, ALL).is_err());
    }
}
