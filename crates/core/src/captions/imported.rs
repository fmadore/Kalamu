//! What is kept of a subtitle file once it is a transcript, and of the recording the researcher
//! pairs with it: read back in the transcript's review and written in its provenance.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{CaptionFormat, CaptionMatter, Captions};
use crate::{LanguageCode, SourceFile, Timestamp};

/// How a transcript came from a subtitle file: written once, when it is imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportedCaptions {
    pub format: CaptionFormat,
    pub imported_at: Timestamp,
    pub cues: u32,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    /// The language the file says it is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language: Option<LanguageCode>,
    /// The names the researcher had read as speakers, that the file writes among the words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub names_read_as_speakers: Vec<String>,
    /// What the file has and the transcript does not, and what was found odd in it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<CaptionCount>>")]
    pub notes: Vec<CaptionCount>,
}

/// A [`super::CaptionNote`] as it is kept: its matter and how often.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CaptionCount {
    pub about: CaptionMatter,
    pub count: u32,
}

/// A transcript that came from a subtitle file, as its job keeps it with the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportedTranscript {
    pub captions: ImportedCaptions,
    /// The recording it was made of, once the researcher has paired one with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub recording: Option<Box<SourceFile>>,
}

/// Why a recording may not be the one a transcript was made of. The researcher is told, and
/// pairs them all the same if they say so: no time is ever moved to make them fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum RecordingDoubt {
    /// It ends before the last subtitle does.
    EndsBefore {
        #[ts(type = "number")]
        recording_ms: u64,
        #[ts(type = "number")]
        subtitles_ms: u64,
    },
    /// It goes on long after the last subtitle.
    GoesOn {
        #[ts(type = "number")]
        recording_ms: u64,
        #[ts(type = "number")]
        subtitles_ms: u64,
    },
    /// How long it is cannot be told, so nothing was compared.
    Unmeasured,
}

/// A last subtitle may stay on screen this long after the sound has ended.
const LINGERS_MS: u64 = 3_000;
/// A recording may go on this long after the last subtitle, or a tenth of its own length.
const SILENCE_MS: u64 = 60_000;

impl RecordingDoubt {
    /// What is doubtful about pairing a recording of this length with subtitles whose last ends
    /// at `subtitles_ms`.
    pub fn of(recording_ms: Option<u64>, subtitles_ms: u64) -> Option<Self> {
        let Some(recording_ms) = recording_ms else {
            return Some(Self::Unmeasured);
        };
        if subtitles_ms > recording_ms.saturating_add(LINGERS_MS) {
            return Some(Self::EndsBefore {
                recording_ms,
                subtitles_ms,
            });
        }
        let after = recording_ms.saturating_sub(subtitles_ms);
        (after > SILENCE_MS.max(recording_ms / 10)).then_some(Self::GoesOn {
            recording_ms,
            subtitles_ms,
        })
    }
}

impl Captions {
    /// What is kept of the file once it is imported. `names` are those
    /// [`Captions::with_speakers`] was given.
    pub fn imported(&self, at: Timestamp, names: &[String]) -> ImportedCaptions {
        let (start_ms, end_ms) = self.span();
        ImportedCaptions {
            format: self.format,
            imported_at: at,
            cues: self.cues.len() as u32,
            start_ms,
            end_ms,
            language: self.language.clone(),
            names_read_as_speakers: names.to_vec(),
            notes: self
                .notes
                .iter()
                .map(|n| CaptionCount {
                    about: n.about,
                    count: n.count,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_of_another_length_is_doubted() {
        let minute = 60_000;
        let of = |recording: u64, subtitles: u64| RecordingDoubt::of(Some(recording), subtitles);
        // The last subtitle at the end, just past it, and a minute before.
        assert_eq!(of(45 * minute, 45 * minute), None);
        assert_eq!(of(45 * minute, 45 * minute + 2_500), None);
        assert_eq!(of(45 * minute, 44 * minute), None);
        // A long recording may end on a few minutes of silence.
        assert_eq!(of(45 * minute, 41 * minute), None);
        assert_eq!(
            of(45 * minute, 46 * minute),
            Some(RecordingDoubt::EndsBefore {
                recording_ms: 45 * minute,
                subtitles_ms: 46 * minute
            })
        );
        assert_eq!(
            of(45 * minute, 30 * minute),
            Some(RecordingDoubt::GoesOn {
                recording_ms: 45 * minute,
                subtitles_ms: 30 * minute
            })
        );
        // A short one: a minute is allowed whatever its length.
        assert_eq!(of(2 * minute, minute), None);
        assert_eq!(
            RecordingDoubt::of(None, minute),
            Some(RecordingDoubt::Unmeasured)
        );
        assert_eq!(of(u64::MAX, u64::MAX), None);
    }
}
