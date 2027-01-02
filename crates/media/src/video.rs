//! Video files sent whole to a model that reads picture and sound together (quick decisions on
//! Gemini Decision 2): Kalamu's bundled FFmpeg is audio-only, so video files are never split or
//! re-encoded. A file in an accepted container within the model's request size limit is sent as
//! it is; anything else is refused with a clear reason.

use std::path::{Path, PathBuf};

use kalamu_core::{PieceRef, PreparedInput, SourceFile, YOUTUBE_LINK};

use crate::{MediaError, Unprepared};

/// The MIME type providers expect for a video file, from its extension.
pub fn video_mime(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mpg" | "mpeg" => "video/mpeg",
        "avi" => "video/x-msvideo",
        "wmv" => "video/x-ms-wmv",
        "mkv" => "video/x-matroska",
        "flv" => "video/x-flv",
        "3gp" => "video/3gpp",
        "ogv" => "video/ogg",
        _ => return None,
    })
}

pub struct VideoSource {
    path: PathBuf,
    mime: Option<&'static str>,
}

impl VideoSource {
    pub fn open(source: &SourceFile) -> Self {
        let path = PathBuf::from(&source.path);
        let mime = video_mime(&path);
        Self { path, mime }
    }

    /// Reads the video file whole when the model reads video files, accepts this container, and
    /// the file fits within `most_bytes`.
    pub fn prepare(
        &self,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
        most_bytes: Option<u64>,
    ) -> Result<PreparedInput, MediaError> {
        if *piece != PieceRef::Whole {
            return Err(MediaError::NoSuchPage(piece.label()));
        }
        let reads_video = accepted
            .iter()
            .any(|m| m.starts_with("video/") && *m != YOUTUBE_LINK);
        if !reads_video {
            return Err(MediaError::NeedsConversion(Unprepared::NoVideo));
        }
        let ext = self
            .path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("mp4");
        let Some(mime) = self.mime.filter(|m| accepted.contains(m)) else {
            return Err(MediaError::NeedsConversion(Unprepared::VideoFormat(
                ext.to_ascii_uppercase(),
            )));
        };
        if let Some(most) = most_bytes {
            let meta = std::fs::metadata(&self.path).map_err(|e| MediaError::Read {
                path: self.path.display().to_string(),
                message: e.to_string(),
            })?;
            if meta.len() > most {
                return Err(MediaError::NeedsConversion(Unprepared::VideoTooLarge {
                    mb: meta.len().div_ceil(1_000_000),
                    max_mb: most.div_ceil(1_000_000),
                }));
            }
        }
        let bytes = std::fs::read(&self.path).map_err(|e| MediaError::Read {
            path: self.path.display().to_string(),
            message: e.to_string(),
        })?;
        Ok(PreparedInput {
            piece: PieceRef::Whole,
            file_name: format!("{file_stem}.{ext}"),
            mime: mime.to_owned(),
            bytes: bytes.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_mime_maps_common_containers() {
        assert_eq!(video_mime(Path::new("clip.mp4")), Some("video/mp4"));
        assert_eq!(video_mime(Path::new("clip.MOV")), Some("video/quicktime"));
        assert_eq!(video_mime(Path::new("clip.webm")), Some("video/webm"));
        assert_eq!(video_mime(Path::new("clip.mkv")), Some("video/x-matroska"));
        assert_eq!(video_mime(Path::new("clip.avi")), Some("video/x-msvideo"));
        assert_eq!(video_mime(Path::new("clip.wmv")), Some("video/x-ms-wmv"));
        assert_eq!(video_mime(Path::new("clip.txt")), None);
    }

    #[test]
    fn video_source_enforces_format_and_size_limit() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let mp4 = dir.path().join("clip.mp4");
        std::fs::write(&mp4, vec![0u8; 2_000_000]).unwrap_or_else(|e| panic!("{e}"));
        let mkv = dir.path().join("clip.mkv");
        std::fs::write(&mkv, b"fake mkv").unwrap_or_else(|e| panic!("{e}"));

        let make = |p: &Path| SourceFile {
            id: kalamu_core::SourceId::new(),
            path: p.display().to_string(),
            file_name: p.file_name().unwrap_or_default().to_string_lossy().into(),
            sha256: "aa".into(),
            size_bytes: 10,
            modified_ms: None,
            kind: kalamu_core::InputKind::Video,
            page_count: None,
            duration_ms: Some(10_000),
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: None,
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256: None,
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: None,
        };

        let video = VideoSource::open(&make(&mp4));
        // Model without video/* is refused with NoVideo.
        let Err(err) = video.prepare(&PieceRef::Whole, &["text/plain", "audio/wav"], "clip", None)
        else {
            panic!("expected NoVideo");
        };
        assert_eq!(err.code(), "media.no_video");

        // Model accepting video/mp4 succeeds when within limit.
        let ok = video
            .prepare(&PieceRef::Whole, &["video/mp4"], "clip", Some(5_000_000))
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(ok.mime, "video/mp4");
        assert_eq!(ok.bytes.len(), 2_000_000);

        // Over limit fails with VideoTooLarge.
        let Err(too_big) = video.prepare(&PieceRef::Whole, &["video/mp4"], "clip", Some(1_000_000))
        else {
            panic!("expected VideoTooLarge");
        };
        assert_eq!(too_big.code(), "media.video_too_large");

        // Unsupported container fails with VideoFormat.
        let mkv_src = VideoSource::open(&make(&mkv));
        let Err(bad_fmt) =
            mkv_src.prepare(&PieceRef::Whole, &["video/mp4", "video/webm"], "clip", None)
        else {
            panic!("expected VideoFormat");
        };
        assert_eq!(bad_fmt.code(), "media.video_format");
    }
}
