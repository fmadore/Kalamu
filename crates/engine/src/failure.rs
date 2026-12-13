//! Why a piece failed when no provider's error says it: a file that could not be cut, a source
//! that could not be opened or planned, a document's second step that could not run, a batch
//! given up on. Each keeps the English sentence it always stored (the log, the exports and
//! `provenance.json` write it) and gains the id the interface words it from, in the shape a
//! provider's failure has ([`kalamu_core::ProviderError::reason`]).

use std::path::Path;

use kalamu_core::{FailureReason, PieceState, ProviderError, SourceFile};
use kalamu_media::MediaError;

/// A failure's English sentence and its id for the interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Failure {
    pub(crate) sentence: String,
    pub(crate) reason: FailureReason,
}

impl Failure {
    fn new(sentence: impl Into<String>, reason: FailureReason) -> Self {
        Self {
            sentence: sentence.into(),
            reason,
        }
    }

    /// Marks `state` failed for it.
    pub(crate) fn mark(&self, state: &mut PieceState) {
        state.fail_saying(self.sentence.clone(), self.reason.clone());
    }

    /// A file of `source` that could not be read, cut or converted: media's own id, with the
    /// words of the library or of FFmpeg as the detail, the folders of the source's files left
    /// out of them (FFmpeg names the file it read by its whole path).
    pub(crate) fn media(e: &MediaError, source: &SourceFile) -> Self {
        let mut reason = e.reason();
        if let Some(detail) = reason.detail.take() {
            reason = reason.with_detail(&without_folders(&detail, source));
        }
        Self::new(e.to_string(), reason)
    }

    /// A translation of a transcript whose timed lines are gone.
    pub(crate) fn lines_unreadable() -> Self {
        Self::new(
            "The timed lines of the transcript this text was taken from cannot be read. Send the \
             transcript on again with Use this text in a new job.",
            FailureReason::new("source.lines_unreadable"),
        )
    }

    /// A cited analysis of a text whose frozen transcript is gone.
    pub(crate) fn frozen_unreadable() -> Self {
        Self::new(
            "The transcript this text was frozen from can no longer be read. Send it on again \
             with Use this text in a new job.",
            FailureReason::new("source.frozen_unreadable"),
        )
    }

    /// A cited analysis given a file that is not a text: the command's own id.
    pub(crate) fn not_text(file: &str) -> Self {
        Self::new(
            crate::cited::not_text(file),
            FailureReason::new("job.cited_needs_text"),
        )
    }

    /// A table of contents some of whose pages failed.
    pub(crate) fn pages_unread() -> Self {
        Self::new(
            "Some pages could not be read. Retry them, and their pages will be combined.",
            FailureReason::new("job.pages_unread"),
        )
    }

    /// A table of contents none of whose pages could be read.
    pub(crate) fn no_page_read() -> Self {
        Self::new(
            "No page could be read.",
            FailureReason::new("job.no_page_read"),
        )
    }

    /// A long text none of whose parts could be read.
    pub(crate) fn no_part_read() -> Self {
        Self::new(
            "No part of the text could be read. Retry them, and they will be brought together.",
            FailureReason::new("job.no_part_read"),
        )
    }

    /// A long text's parts to bring together under an analysis with no fields: the prompt's
    /// own id.
    pub(crate) fn no_fields() -> Self {
        Self::new(
            "The analysis has no fields.",
            FailureReason::new("prompt.no_fields"),
        )
    }

    /// A batch the provider ended without answers, in its own words.
    pub(crate) fn batch_ended(words: String) -> Self {
        let reason = FailureReason::new("job.batch_ended").with_detail(&words);
        Self::new(words, reason)
    }

    /// A batch the provider would not say anything about, for an error not worth asking again.
    pub(crate) fn batch_unreadable(err: &ProviderError) -> Self {
        Self::new(
            format!("The batch could not be read from the provider: {err}"),
            batch_reason("job.batch_unreadable", err),
        )
    }

    /// A batch the provider could not be asked about long after it was due.
    pub(crate) fn batch_overdue(err: &ProviderError) -> Self {
        Self::new(
            format!(
                "The provider could not be reached about this batch long after it was due, so \
                 its answers are given up on; retry the failed pages to send them again. Last \
                 error: {err}"
            ),
            batch_reason("job.batch_overdue", err),
        )
    }
}

/// The English sentence, as the log writes it.
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.sentence)
    }
}

/// `id`, with the provider's own words from `err` as the detail.
fn batch_reason(id: &str, err: &ProviderError) -> FailureReason {
    let reason = FailureReason::new(id);
    match err.reason().detail {
        Some(words) => reason.with_detail(&words),
        None => reason,
    }
}

/// `text` with the folders of `source`'s files taken out, so that a path in it is left as the
/// file's name.
fn without_folders(text: &str, source: &SourceFile) -> String {
    let paths =
        std::iter::once(source.path.as_str()).chain(source.pages.iter().map(|p| p.path.as_str()));
    let mut out = text.to_string();
    for path in paths {
        let Some(folder) = Path::new(path).parent() else {
            continue;
        };
        let folder = folder.display().to_string();
        if folder.is_empty() {
            continue;
        }
        for separator in ['/', '\\'] {
            out = out.replace(&format!("{folder}{separator}"), "");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_ffmpeg_names_is_left_as_the_files_name() {
        let Some(mut source) = SourceFile::youtube("https://youtu.be/dQw4w9WgXcQ") else {
            panic!("a source");
        };
        source.path = "/home/someone/Archives/imam 2024.m4a".into();
        assert_eq!(
            without_folders(
                "/home/someone/Archives/imam 2024.m4a: Invalid data found when processing input",
                &source
            ),
            "imam 2024.m4a: Invalid data found when processing input"
        );
        source.path = r"C:\Users\someone\Archives\imam.m4a".into();
        // A Windows path is cut on the system that wrote it; elsewhere it is left whole, and
        // no other text is touched.
        assert_eq!(
            without_folders("moov atom not found", &source),
            "moov atom not found"
        );
    }
}
