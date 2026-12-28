//! Photographs' preparations (#53): found for the pages of an image or a document of images,
//! saved for the next job, frozen into a job when it is made, and the photograph as it was
//! taken, for the researcher to prepare it from. A page its TIFF says lies on a side is turned
//! upright by itself, until the researcher prepares it. The command line prepares every page of
//! a job at once ([`Engine::prepare_every_page`]). Nothing here is sent anywhere.

use std::collections::HashSet;

use kalamu_core::prepared::WHOLE;
use kalamu_core::{
    InputKind, InputWarning, PageFile, Preparation, PreparationError, PreparedPage, SourceFile,
    StoreError,
};
use kalamu_media::{MediaError, OpenSource, Unprepared};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Engine, EngineError};

/// The longest side, in pixels, of the photograph shown to be prepared: enough to place a
/// crop and a fold within a pixel or two of a page's, small enough to come at once.
const SHOWN_SIDE: u32 = 2_000;

/// A page to prepare and its picture: the photograph turned upright by its own orientation,
/// made smaller, as a JPEG. What was done to the page is told as done on the page so shown.
#[derive(Debug, Clone)]
pub struct PreparedView {
    pub page: PageToPrepare,
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// One page of a photograph to prepare, as it was taken and as it is prepared now. The shell
/// sends the picture beside it ([`PreparedView`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PageToPrepare {
    /// Its number in the source, from 1.
    pub page: u32,
    /// The source's pages.
    pub pages: u32,
    /// The photograph's own width and height, in pixels, upright.
    pub width: u32,
    pub height: u32,
    /// The preparation kept for it; `None` when it is read as photographed.
    pub preparation: Option<Preparation>,
    /// Whether, read as photographed, it would be split in two: the file's spreads split and
    /// the page one of them. Where a new preparation's fold starts.
    pub split_as_photographed: bool,
    /// The name of the page's own file.
    pub file_name: String,
}

/// A page of a source and the preparation it is to be kept with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PageChange {
    /// Its number in the source, from 1.
    pub page: u32,
    pub preparation: Preparation,
}

/// What keeping some pages' preparations did: the source's preparations as now kept, and what
/// each page changed had before (as photographed when it had none), to put them back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreparationsSaved {
    pub prepared: Vec<PreparedPage>,
    pub before: Vec<PageChange>,
}

/// What is asked of every page of a source at once (#607): *Turn or crop…* and *Split double
/// pages* done to them all.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EveryPage {
    /// The quarter turns clockwise each image's page is to stand at, from how it is shown.
    /// `None` leaves each as it stands.
    pub turns: Option<u8>,
    /// Each double page read as two.
    pub split: bool,
    /// With `split`, where the two pages of an image meet, in ten-thousandths of its width from
    /// its left edge: the fold a page already has when `None`, or else the middle.
    pub fold: Option<u16>,
}

/// What [`Engine::prepare_every_page`] did to a source.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EveryPageDone {
    /// The pages now read as two, by number.
    pub split: Vec<u32>,
    /// What each page whose preparation it changed had before: saved again, they put it back.
    pub before: Vec<PageChange>,
}

impl Engine {
    /// The preparations kept for the pages of `source`, in its `prepared`, and for a page
    /// without one that its file says lies on a side, the turn that puts it upright; for anything
    /// but an image or a document of images, none. Inspecting, making a document and making a job
    /// call it; a job's are then its own.
    pub fn attach_preparations(&self, source: &mut SourceFile) -> Result<(), EngineError> {
        source.prepared = Vec::new();
        if source.kind != InputKind::Image || source.derived_from.is_some() {
            return Ok(());
        }
        let mut prepared = self.kept_preparations(source)?;
        let kept: HashSet<(String, u32)> = prepared
            .iter()
            .map(|p| (p.sha256.clone(), p.frame))
            .collect();
        prepared.extend(
            self.turns_by_file(source)
                .into_iter()
                .filter(|p| !kept.contains(&(p.sha256.clone(), p.frame))),
        );
        source.prepared = prepared;
        Ok(())
    }

    /// The researcher's own preparations of the pages of `source`, as the database keeps them.
    fn kept_preparations(&self, source: &SourceFile) -> Result<Vec<PreparedPage>, StoreError> {
        let pages: Vec<(String, u32)> = source
            .page_identities()
            .into_iter()
            .map(|(_, sha256, frame)| (sha256, frame))
            .collect();
        self.store.page_preparations(&pages)
    }

    /// The pages of `source` their files say lie on a side or upside down, each with the turn
    /// that puts it upright ([`PreparedPage::by_file`]), whatever the researcher did to them. A
    /// file that cannot be read now says nothing.
    fn turns_by_file(&self, source: &SourceFile) -> Vec<PreparedPage> {
        let alone = PageFile::of(source);
        let mut seen = HashSet::new();
        alone
            .iter()
            .chain(&source.pages)
            .filter(|file| seen.insert(file.sha256.as_str()))
            .flat_map(|file| {
                let turns = self.facts.turns(file);
                (1..)
                    .zip(turns.to_vec())
                    .filter(|(_, turns)| *turns != 0)
                    .map(|(frame, turns)| PreparedPage {
                        sha256: file.sha256.clone(),
                        frame,
                        preparation: Preparation {
                            turns,
                            ..Preparation::default()
                        },
                        by_file: true,
                    })
            })
            .collect()
    }

    /// `source` as photographed: each page as its file says it lies, with nothing of the
    /// researcher's done to it.
    pub(crate) fn as_photographed(&self, source: &SourceFile) -> SourceFile {
        SourceFile {
            prepared: self.turns_by_file(source),
            ..source.clone()
        }
    }

    /// The input checks of a source already inspected, made again with its pages' preparations
    /// as the database holds them now (#53): a page split at its fold is no longer a spread, a
    /// crop that keeps too few pixels is low in resolution, a page found on its side and turned
    /// is upright. Only the images' sizes are read.
    pub fn source_warnings(&self, source: SourceFile) -> Result<Vec<InputWarning>, EngineError> {
        let mut source = source;
        self.attach_preparations(&mut source)?;
        let mut warnings = match source.kind {
            InputKind::Image => OpenSource::open(&source, None)?.warnings(source.id),
            _ => Vec::new(),
        };
        warnings.extend(self.sideways(&source));
        Ok(warnings)
    }

    /// Page `page` of `source` as photographed, with its preparation kept and what it would be
    /// without one. Local only.
    pub fn page_to_prepare(
        &self,
        source: &SourceFile,
        page: u32,
    ) -> Result<PreparedView, EngineError> {
        let mut source = source.clone();
        self.attach_preparations(&mut source)?;
        if source.kind != InputKind::Image || source.derived_from.is_some() {
            return Err(EngineError::UnsupportedSource(source.file_name.clone()));
        }
        let pages = source.page_count.unwrap_or(1).max(1);
        if page == 0 || page > pages {
            return Err(kalamu_media::MediaError::NoSuchPage(page.to_string()).into());
        }
        let photographed = self.as_photographed(&source);
        let opened = OpenSource::open(&photographed, None)?;
        let shown = opened.photographed(page, SHOWN_SIDE)?;
        let file_name = source
            .page_file(page)
            .map_or_else(|| source.file_name.clone(), |(p, _)| p.file_name.clone());
        Ok(PreparedView {
            page: PageToPrepare {
                page,
                pages,
                width: shown.width,
                height: shown.height,
                preparation: seen_on(&photographed, &source, page),
                split_as_photographed: opened.splits_as_photographed(page, source.split_spreads),
                file_name,
            },
            mime: shown.mime,
            bytes: shown.bytes,
        })
    }

    /// Keeps `preparation` for page `page` of `source` for the next job (by the page's own file
    /// and frame), or forgets it when it does nothing; gives back the source's preparations
    /// as now kept. Refused when it is not one a page can have.
    pub fn save_preparation(
        &self,
        source: &SourceFile,
        page: u32,
        preparation: Preparation,
    ) -> Result<Vec<PreparedPage>, EngineError> {
        Ok(self
            .save_preparations(source, &[PageChange { page, preparation }])?
            .prepared)
    }

    /// Keeps each change's preparation for its page, as [`Engine::save_preparation`] does one:
    /// New job's *Keep*, with the pages changed one by one and those given the same preparation
    /// at once. Every change is checked before any is kept, so a refused one keeps none. Gives
    /// back the source's preparations as now kept and what each page changed had before, which
    /// saved again puts them back (*Undo*).
    pub fn save_preparations(
        &self,
        source: &SourceFile,
        changes: &[PageChange],
    ) -> Result<PreparationsSaved, EngineError> {
        if source.derived_from.is_some() || source.kind != InputKind::Image {
            return Err(EngineError::UnsupportedSource(source.file_name.clone()));
        }
        let identities = source.page_identities();
        let photographed = self.as_photographed(source);
        let mut checked = Vec::with_capacity(changes.len());
        for change in changes {
            let preparation = change.preparation.checked()?;
            let (_, sha256, frame) = identities
                .iter()
                .find(|(number, _, _)| *number == change.page)
                .cloned()
                .ok_or_else(|| kalamu_media::MediaError::NoSuchPage(change.page.to_string()))?;
            checked.push((
                change.page,
                PreparedPage {
                    sha256,
                    frame,
                    preparation: preparation.as_stored(turns(&photographed, change.page)),
                    by_file: false,
                },
            ));
        }
        let mut current = source.clone();
        self.attach_preparations(&mut current)?;
        let before = checked
            .iter()
            .map(|(page, _)| PageChange {
                page: *page,
                preparation: seen_on(&photographed, &current, *page).unwrap_or_default(),
            })
            .collect();
        for (_, page) in &checked {
            self.store.put_page_preparation(page)?;
        }
        self.attach_preparations(&mut current)?;
        Ok(PreparationsSaved {
            prepared: current.prepared,
            before,
        })
    }

    /// Turns every page of an image or a document of images, and reads the double pages of
    /// `source` as two, as `asked`. What the researcher did to a page stays: its crop turned with
    /// it, its fold unless another is asked, a double page kept whole. An image's preparations
    /// are kept as [`Engine::save_preparations`] keeps them; a double page nothing was done to
    /// is split in the middle for this job alone, by its file's `split_spreads`, as a PDF's are.
    /// Refused for what cannot be turned: a PDF, a photograph in a format not read here.
    pub fn prepare_every_page(
        &self,
        source: &mut SourceFile,
        asked: &EveryPage,
    ) -> Result<EveryPageDone, EngineError> {
        let pages = 1..=source.page_count.unwrap_or(1).max(1);
        if source.kind != InputKind::Image || source.derived_from.is_some() {
            return split_only(source, asked, pages);
        }
        let photographed = self.as_photographed(source);
        self.attach_preparations(source)?;
        let opened = OpenSource::open(source, None)?;
        let (mut changes, mut split, mut in_the_middle) = (Vec::new(), Vec::new(), false);
        for page in pages {
            let now = seen_on(&photographed, source, page).unwrap_or_default();
            let mut wanted = asked.turns.map_or(now, |turns| now.turned_to(turns));
            // Whether it is a double page once it stands so, and as its file says it lies when
            // nothing is done to it.
            let by_file = photographed.preparation(page).copied().unwrap_or_default();
            let double = opened.is_spread_once(
                page,
                &if wanted.is_as_photographed() {
                    by_file
                } else {
                    wanted.as_stored(by_file.turns)
                },
            );
            if asked.turns.is_some() && double.is_none() {
                return Err(MediaError::NeedsConversion(Unprepared::PhotographFormat).into());
            }
            let mut by_its_file = false;
            if asked.split && double == Some(true) && !wanted.keep_whole {
                by_its_file = wanted.is_as_photographed() && asked.fold.is_none();
                if !by_its_file {
                    wanted.fold = asked.fold.or(wanted.fold).or(Some(WHOLE / 2));
                }
            }
            if by_its_file || wanted.fold.is_some() {
                split.push(page);
            }
            in_the_middle |= by_its_file;
            if wanted != now {
                changes.push(PageChange {
                    page,
                    preparation: wanted,
                });
            }
        }
        if asked.split {
            source.split_spreads = in_the_middle;
        }
        let mut before = Vec::new();
        if !changes.is_empty() {
            let saved = self.save_preparations(source, &changes)?;
            (source.prepared, before) = (saved.prepared, saved.before);
        }
        Ok(EveryPageDone { split, before })
    }
}

/// [`Engine::prepare_every_page`] for what is no image: a PDF's double pages split in the
/// middle, the only thing done to its pages; nothing for a text or a recording.
fn split_only(
    source: &mut SourceFile,
    asked: &EveryPage,
    pages: impl Iterator<Item = u32>,
) -> Result<EveryPageDone, EngineError> {
    let mut done = EveryPageDone::default();
    if source.kind != InputKind::Pdf {
        return Ok(done);
    }
    if asked.turns.is_some() || asked.fold.is_some() {
        return Err(PreparationError::NotAnImage.into());
    }
    if asked.split {
        let opened = OpenSource::open(source, None)?;
        done.split = pages
            .filter(|&page| opened.splits_as_photographed(page, true))
            .collect();
        source.split_spreads = !done.split.is_empty();
    }
    Ok(done)
}

/// The quarter turns page `page` of a source as photographed was given by its file.
fn turns(photographed: &SourceFile, page: u32) -> u8 {
    photographed.preparation(page).map_or(0, |p| p.turns)
}

/// What the researcher did to page `page` of `source`, as done on the page as it is
/// `photographed`; `None` when they did nothing to it.
pub(crate) fn seen_on(
    photographed: &SourceFile,
    source: &SourceFile,
    page: u32,
) -> Option<Preparation> {
    let kept = source.prepared_page(page).filter(|p| !p.by_file)?;
    Some(kept.preparation.as_shown(turns(photographed, page)))
}
