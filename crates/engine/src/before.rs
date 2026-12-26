//! The text each page or passage of a correction or a translation was made from, read again from
//! its source: what the review shows beside it, and what tells an answer that holds nothing, or
//! that gives the text back, from one that did its work.

use std::sync::Arc;

use kalamu_core::{Job, PieceRef, SourceFile};
use kalamu_media::OpenSource;

use crate::Engine;
use crate::aligned::Lines;
use crate::placed::PlacedPages;

/// A source's text before, read once for all its pieces. Nothing for a task that rewrites no text,
/// nor for a source that cannot be read any more.
#[derive(Default)]
pub(crate) struct Before {
    /// A translation of a transcript's timed lines reads each passage's lines, with their times
    /// and speakers, rather than the frozen text cut otherwise.
    lines: Option<Arc<Lines>>,
    /// A correction of a frozen extraction reads each page's frozen text.
    placed: Option<Arc<PlacedPages>>,
    /// Any other reads the file.
    opened: Option<OpenSource>,
}

impl Before {
    pub(crate) fn of(&self, piece: &PieceRef) -> Option<String> {
        match (&self.lines, &self.placed) {
            (Some(lines), _) => lines.source_text(piece),
            (None, Some(placed)) => placed.source_text(piece),
            (None, None) => self.opened.as_ref()?.text_of(piece).ok(),
        }
    }
}

impl Engine {
    pub(crate) fn text_before(&self, job: &Job, source: Option<&SourceFile>) -> Before {
        let Some(source) = source.filter(|_| job.task.rewrites_text()) else {
            return Before::default();
        };
        let lines = self.timed_lines(job, source).ok().flatten();
        let placed = self.placed_pages(job, source).ok().flatten();
        let opened = match (&lines, &placed) {
            (None, None) => OpenSource::open(source, self.config.ffmpeg.as_ref()).ok(),
            _ => None,
        };
        Before {
            lines,
            placed,
            opened,
        }
    }
}
