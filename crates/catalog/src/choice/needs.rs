//! What a task's files ask of a model, and whether a model reads it.

use kalamu_core::{InputKind, SourceFile, Task, YOUTUBE_LINK};

use crate::ModelInfo;

/// Any image format, as [`needs_of`] asks for one: the engine converts an image into one the
/// model reads.
pub const IMAGES: &str = "image/*";

/// Any audio format, as [`needs_of`] asks for one for a quick decision: the engine converts a
/// recording into one the model reads.
pub const AUDIOS: &str = "audio/*";

/// Any video file format (not a YouTube link), as [`needs_of`] asks for one for a quick decision:
/// video files go whole to a model that reads video, never split by Kalamu's audio-only FFmpeg.
pub const VIDEOS: &str = "video/*";

/// What every chosen model must read, as the engine refuses a job otherwise (media's
/// `readable`): YouTube links; images when an image is among the sources, since a model that
/// reads text only fails on each of them; for an analysis, which reads a document whole, PDFs
/// when a PDF is among them. Nothing more for the other tasks, which read a PDF's text or pages.
pub fn needs_of(task: Task, sources: &[SourceFile]) -> Vec<String> {
    let has = |kind: InputKind| sources.iter().any(|s| s.kind == kind);
    if !sources.is_empty() && sources.iter().all(|s| s.kind == InputKind::YouTube) {
        return vec![YOUTUBE_LINK.to_string()];
    }
    let mut needs = Vec::new();
    if has(InputKind::YouTube) {
        needs.push(YOUTUBE_LINK.to_string());
    }
    if has(InputKind::Image) {
        needs.push(IMAGES.to_string());
    }
    if task == Task::QuickDecision && has(InputKind::Audio) {
        needs.push(AUDIOS.to_string());
    }
    if task == Task::QuickDecision && has(InputKind::Video) {
        needs.push(VIDEOS.to_string());
    }
    if task == Task::Analysis && has(InputKind::Pdf) {
        needs.push("application/pdf".to_string());
    }
    needs
}

/// Whether a model reads every input in `needs` for a task: a format it lists, or any
/// image/audio/video file for [`IMAGES`], [`AUDIOS`] and [`VIDEOS`] (excluding YouTube links
/// from [`VIDEOS`]).
pub fn reads_input(model: &ModelInfo, task: Task, needs: &[String]) -> bool {
    let inputs = model.inputs_for(task);
    needs.iter().all(|input| {
        if input == IMAGES {
            inputs.iter().any(|i| i.starts_with("image/"))
        } else if input == AUDIOS {
            inputs.iter().any(|i| i.starts_with("audio/"))
        } else if input == VIDEOS {
            inputs
                .iter()
                .any(|i| i.starts_with("video/") && i != YOUTUBE_LINK)
        } else {
            inputs.contains(input)
        }
    })
}

/// Combines source-derived requirements (`needs_of`) with explicit extra input requirements
/// (such as `video/x-youtube` in YouTube mode before links are added, or `text/plain` / `image/*`
/// in targeted dialogs).
pub fn merge_needs(task: Task, sources: &[SourceFile], extra: &[String]) -> Vec<String> {
    if extra.iter().any(|n| n == YOUTUBE_LINK) {
        return vec![YOUTUBE_LINK.to_string()];
    }
    let mut needs = needs_of(task, sources);
    for item in extra {
        if !needs.iter().any(|n| n == item) {
            needs.push(item.clone());
        }
    }
    needs
}
