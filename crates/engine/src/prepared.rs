//! Photographs' preparations (#53): found for the pages of an image or a document of images,
//! saved for the next job, frozen into a job when it is made, and the photograph as it was
//! taken, for the researcher to prepare it from. Nothing here is sent anywhere.

use kalamu_core::{InputKind, Preparation, PreparedPage, SourceFile};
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
        let preparation = preparation.checked()?;
        let (_, sha256, frame) = source
            .page_identities()
            .into_iter()
            .find(|(number, _, _)| *number == page)
            .ok_or_else(|| kalamu_media::MediaError::NoSuchPage(page.to_string()))?;
        if source.derived_from.is_some() {
            return Err(EngineError::UnsupportedSource(source.file_name.clone()));
        }
        self.store.put_page_preparation(&PreparedPage {
            sha256,
            frame,
            preparation,
        })?;
        let mut source = source.clone();
        self.attach_preparations(&mut source)?;
        Ok(source.prepared)
    }
}
