use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::SourceId;

/// Something about an input that is likely to hurt the result. Never blocks a job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum WarningKind {
    /// Pages that look like an open double-page spread (wider than tall).
    DoublePageSpread { pages: Vec<u32> },
    /// Pages whose resolution is too low for small print or handwriting.
    LowResolution { pages: Vec<u32>, dpi: u32 },
    /// A PDF that already has a text layer.
    HasTextLayer { pages_with_text: u32 },
    /// Pages whose PDF text layer cannot be read (wrong encoding, words run together, garbled
    /// earlier OCR, or letters drawn as vector shapes): correcting or translating them would waste
    /// money on nonsense; extract text instead (#480).
    UnreadableTextLayer { pages: Vec<u32> },
    /// A text file not saved as UTF-8, read as older Windows programs save text
    /// ([`crate::TextReading::Windows1252`]): right for Western European languages, and the
    /// researcher is told in case it is another.
    NotUtf8,
    /// A word processor's file that holds more than words, which alone are read: how many
    /// pictures (charts and other objects among them), and how many comments in its margins.
    OnlyWords { pictures: u32, comments: u32 },
    /// An image file the app cannot decode or convert yet.
    UnsupportedImage { detail: String },
    /// A file larger than the provider accepts in one request, before splitting.
    LargeFile {
        #[ts(type = "number")]
        size_bytes: u64,
    },
    /// A video or an audio format that needs FFmpeg, which was not found.
    ToolMissing,
    /// A video or recording with no sound to transcribe.
    NoSoundTrack,
    /// A recording long enough to be split into several pieces.
    LongRecording { minutes: u32, pieces: u32 },
    /// Speech so quiet that words may be missed.
    QuietRecording { mean_db: i32 },
    /// A photograph that looks like the same page as `other`, which comes before it in the
    /// order: the page photographed again. `keep` is the sharper of the two, and
    /// `clearly_sharper` says whether the difference is plain or the two are about as sharp.
    SamePage {
        other: SourceId,
        keep: SourceId,
        clearly_sharper: bool,
    },
    /// A photograph that looks blurred, beside the others of the batch or on its own.
    Blurred,
    /// Pages whose lines run from top to bottom: turned on their side, as a page photographed
    /// or scanned a quarter turn off is, unless they are written so. A model misreads a page on
    /// its side, in words that look right (#607). `looked_at` is how many of the file's pages
    /// were looked at, when it was not all of them.
    Sideways {
        pages: Vec<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        looked_at: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InputWarning {
    pub source_id: SourceId,
    #[serde(flatten)]
    pub kind: WarningKind,
}
