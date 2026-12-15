//! The presets made for a YouTube video (#476), read whole, its picture with its sound: a
//! transcript with notes of what is seen, a description scene by scene and a summary with its
//! main parts. The first is a transcription, reviewed against the player and written as
//! subtitles (its notes left out of them); the other two are analyses, reviewed and exported as
//! fields. Their timestamps are written into the text as `[hh:mm:ss]`, as a transcript's are.

use kalamu_core::{AnalysisSchema, FieldKind};

use super::{field, list};

/// For a transcription: what a transcript's request says, the picture named.
pub(super) const VISUAL_NOTES_REQUEST: &str = "Transcribe this video, with notes of what is \
seen, following the instructions given.";

/// For an analysis of a video.
pub(super) const VIDEO_REQUEST: &str =
    "Watch the video above and fill in each field, following the instructions given.";

pub(super) fn video_description() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Overview",
                "What the video is and what it shows as a whole, in {languages}; the first \
                 sentence a summary on its own.",
                FieldKind::Text,
                false,
            ),
            field(
                "Scenes",
                "The video scene by scene, in order, in {languages}: each scene on a new line \
                 starting with the time it begins as [hh:mm:ss], then what is seen.",
                FieldKind::Text,
                false,
            ),
            field(
                "Text on screen",
                "Titles, captions, names under speakers, signs and slide titles, as written, one \
                 per line, each with the time it is first seen as [hh:mm:ss]; empty when there is \
                 none.",
                FieldKind::Text,
                false,
            ),
            field(
                "Keywords",
                "Subjects visibly present or named, in {languages}, specific before general, \
                 with no two saying the same thing.",
                list(12),
                false,
            ),
            field(
                "People",
                "People the video names, on screen or in speech.",
                list(20),
                false,
            ),
            field(
                "Places",
                "Places the video names, on screen or in speech.",
                list(20),
                false,
            ),
            field(
                "Organisations",
                "Organisations the video names, on screen or in speech.",
                list(20),
                false,
            ),
        ],
    }
}

pub(super) fn video_summary() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Summary",
                "What this video in particular says and shows, following the instructions above.",
                FieldKind::Text,
                false,
            ),
            field(
                "Main parts",
                "The video's parts in order: each on a new line starting with the time it begins \
                 as [hh:mm:ss], then one or two sentences on what is said and shown there.",
                FieldKind::Text,
                false,
            ),
            field(
                "Keywords",
                "People, organisations, places, events and specific themes someone would search \
                 for, in {languages}; proper names as the video gives them.",
                list(12),
                false,
            ),
        ],
    }
}
