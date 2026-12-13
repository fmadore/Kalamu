//! Photographs' preparations (#53): found for the pages of an image or a document of images,
//! saved for the next job, frozen into a job when it is made, and the photograph as it was
//! taken, for the researcher to prepare it from. Nothing here is sent anywhere.

use kalamu_core::{InputKind, InputWarning, Preparation, PreparedPage, SourceFile};
use kalamu_media::OpenSource;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Engine, EngineError};

/// The longest side, in pixels, of the photograph shown to be prepared: enough to place a
/// crop and a fold within a pixel or two of a page's, small enough to come at once.
const SHOWN_SIDE: u32 = 2_000;

/// A page to prepare and its picture: the photograph turned upright by its own orientation,
/// made smaller, as a JPEG.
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

impl Engine {
    /// The preparations kept for the pages of `source`, in its `prepared`; for anything but an
    /// image or a document of images, none. Inspecting, making a document and making a job
    /// call it; a job's are then its own.
    pub fn attach_preparations(&self, source: &mut SourceFile) -> Result<(), EngineError> {
        source.prepared = Vec::new();
        if source.kind != InputKind::Image || source.derived_from.is_some() {
            return Ok(());
        }
        let pages: Vec<(String, u32)> = source
            .page_identities()
            .into_iter()
            .map(|(_, sha256, frame)| (sha256, frame))
            .collect();
        source.prepared = self.store.page_preparations(&pages)?;
        Ok(())
    }

    /// The input checks of a source already inspected, made again with its pages' preparations
    /// as the database holds them now (#53): a page split at its fold is no longer a spread, a
    /// crop that keeps too few pixels is low in resolution. Only the images' sizes are read.
    pub fn source_warnings(&self, source: SourceFile) -> Result<Vec<InputWarning>, EngineError> {
        let mut source = source;
        self.attach_preparations(&mut source)?;
        Ok(match source.kind {
            InputKind::Image => OpenSource::open(&source, None)?.warnings(source.id),
            _ => Vec::new(),
        })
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
        let opened = OpenSource::open(&source, None)?;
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
                preparation: source.preparation(page).copied(),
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
                    preparation,
                },
            ));
        }
        let mut current = source.clone();
        self.attach_preparations(&mut current)?;
        let before = checked
            .iter()
            .map(|(page, _)| PageChange {
                page: *page,
                preparation: current.preparation(*page).copied().unwrap_or_default(),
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
}
