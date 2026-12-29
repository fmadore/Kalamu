//! The text each page or passage of a correction or a translation was made from, read again from
//! its source: what the review shows beside it, what tells an answer that holds nothing, or that
//! gives the text back, from one that did its work, and what a translation is looked at beside.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kalamu_core::{Job, PieceRef, SourceFile};
use kalamu_media::OpenSource;

use crate::Engine;
use crate::aligned::Lines;
use crate::placed::PlacedPages;

/// A source's text before: the source opened once a piece is asked for, and each piece read once.
/// Nothing for a task that rewrites no text, nor for a source that cannot be read any more.
pub(crate) struct Before<'a> {
    engine: &'a Engine,
    job: &'a Job,
    source: Option<&'a SourceFile>,
    from: OnceCell<From>,
    as_added: OnceCell<bool>,
    read: RefCell<HashMap<PieceRef, Option<String>>>,
}

enum From {
    Nothing,
    /// A translation of a transcript's timed lines reads each passage's lines, with their times
    /// and speakers, rather than the frozen text cut otherwise.
    Lines(Arc<Lines>),
    /// A correction of a frozen extraction reads each page's frozen text.
    Placed(Arc<PlacedPages>),
    /// Any other reads the file.
    Opened(OpenSource),
}

impl Before<'_> {
    pub(crate) fn of(&self, piece: &PieceRef) -> Option<String> {
        self.read_all([piece]);
        self.read.borrow().get(piece).cloned().flatten()
    }

    /// Reads several pieces at once, each for [`Self::of`] to give: a PDF is gone through once.
    pub(crate) fn read_all<'p>(&self, pieces: impl IntoIterator<Item = &'p PieceRef>) {
        let mut read = self.read.borrow_mut();
        let mut asked = HashSet::new();
        let mut new = Vec::new();
        for piece in pieces {
            if !read.contains_key(piece) && asked.insert(piece) {
                new.push(piece);
            }
        }
        let pieces = new;
        if pieces.is_empty() {
            return;
        }
        let texts: Vec<Option<String>> = match self.from() {
            From::Nothing => vec![None; pieces.len()],
            From::Lines(lines) => pieces.iter().map(|p| lines.source_text(p)).collect(),
            From::Placed(pages) => pieces.iter().map(|p| pages.source_text(p)).collect(),
            From::Opened(source) => source.texts_of(&pieces),
        };
        read.extend(pieces.into_iter().cloned().zip(texts));
    }

    /// Whether this is still the text the job read: a file may have changed since it was added,
    /// or be there no more. Told without opening it, but for a frozen text, whose lines or pages
    /// the store may hold.
    pub(crate) fn as_added(&self) -> bool {
        let unchanged = |source| kalamu_media::check_unchanged(source).is_ok();
        *self.as_added.get_or_init(|| match self.source {
            Some(source) if source.derived_from.is_none() => unchanged(source),
            source => match self.from() {
                From::Nothing => false,
                From::Lines(_) | From::Placed(_) => true,
                From::Opened(_) => source.is_some_and(unchanged),
            },
        })
    }

    fn from(&self) -> &From {
        self.from.get_or_init(|| self.open())
    }

    fn open(&self) -> From {
        let Some(source) = self.source.filter(|_| self.job.task.rewrites_text()) else {
            return From::Nothing;
        };
        if let Some(lines) = self.engine.timed_lines(self.job, source).ok().flatten() {
            return From::Lines(lines);
        }
        if let Some(pages) = self.engine.placed_pages(self.job, source).ok().flatten() {
            return From::Placed(pages);
        }
        OpenSource::open(source, self.engine.config.ffmpeg.as_ref())
            .map_or(From::Nothing, From::Opened)
    }
}

impl Engine {
    pub(crate) fn text_before<'a>(
        &'a self,
        job: &'a Job,
        source: Option<&'a SourceFile>,
    ) -> Before<'a> {
        Before {
            engine: self,
            job,
            source,
            from: OnceCell::new(),
            as_added: OnceCell::new(),
            read: RefCell::default(),
        }
    }
}
