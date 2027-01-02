//! Where a page's text sits, for the review's source pane (#84): read from the store, never from
//! a provider. The coordinates and how a region finds its place in the text are core's
//! ([`kalamu_core::regions`]). A block placed whole (Mistral OCR) needs the page's proportions
//! for its estimated lines, which the stored fractions do not keep: they are read from the
//! source file, as the job prepared the page (#53), only for such a result, and kept for the
//! source's other pages.
//!
//! The researcher's own regions, drawn or adjusted, are laid over the engine's ([`drawn`]), in
//! the review and in the exports ([`export`]).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use kalamu_core::{
    Correction, InputKind, JobId, PageHalf, PageRegions, PieceRef, PieceState, PreparedPage,
    SetupId, SourceFile, SourceId,
};
use kalamu_media::{ImageSource, PdfSource};

use crate::control::lock;
use crate::{Engine, EngineError};

pub(crate) mod drawn;
pub(crate) mod export;

/// What the engine keeps for the review alone, between two of its requests.
#[derive(Default)]
pub(crate) struct Review {
    /// The pages' sizes of the source last shown in the review, for estimated lines.
    pub(crate) page_sizes: Mutex<PageSizes>,
    /// The last region cut from a page, by what it was cut from: the estimate cuts it, and the
    /// request that follows sends the same picture without cutting it again.
    pub(crate) region_cut: Mutex<Option<(String, kalamu_core::PreparedInput)>>,
}

/// The sizes one source's pages were read at, by page number, as last measured: the review moves
/// through one source's pages at a time, so its file is opened once for them.
#[derive(Default)]
pub(crate) struct PageSizes {
    /// The source, and what its pages were read after: another job may have prepared them
    /// otherwise.
    source: Option<(SourceId, Vec<PreparedPage>)>,
    sizes: HashMap<u32, ReadSizes>,
}

/// The width and height a page was read at, in any unit: the page's, or those of its two halves,
/// left then right, where it was split at a fold of its own.
type ReadSizes = Vec<(f32, f32)>;

impl PageSizes {
    fn are_of(&self, source: &SourceFile) -> bool {
        self.source
            .as_ref()
            .is_some_and(|(id, prepared)| *id == source.id && *prepared == source.prepared)
    }
}

impl Engine {
    /// The regions the engine stored for piece `index` of a source under a set-up, each placed in
    /// the text the review shows (the correction, else the model's text) where that is certain,
    /// with the researcher's own laid over them: the boxes they adjusted, and those they drew in
    /// `drawn`. No engine's regions for a piece not read, or read by a model that reports no
    /// layout; the researcher's are there all the same.
    pub fn page_regions(
        &self,
        job_id: JobId,
        source_id: SourceId,
        setup_id: SetupId,
        index: u32,
    ) -> Result<PageRegions, EngineError> {
        let pieces = self.store.source_pieces(job_id, setup_id, source_id)?;
        let Some(piece) = pieces.into_iter().find(|p| p.index == index) else {
            return Ok(PageRegions::none(false));
        };
        let regions = self.engine_regions(job_id, source_id, setup_id, &piece)?;
        self.with_researcher(job_id, source_id, &piece.piece, regions)
    }

    /// The engine's regions of one piece alone, with the result they come from.
    fn engine_regions(
        &self,
        job_id: JobId,
        source_id: SourceId,
        setup_id: SetupId,
        piece: &PieceState,
    ) -> Result<PageRegions, EngineError> {
        let corrections = self.store.source_corrections(job_id, setup_id, source_id)?;
        let corrected = Correction::of(&corrections, piece).is_some_and(|c| c.text.is_some());
        let Some(result) = self.store.finished_result(piece)? else {
            return Ok(PageRegions::none(corrected));
        };
        let revision = Some(result.cache_key.clone());
        if result.output.regions.is_empty() {
            return Ok(PageRegions {
                result: revision,
                ..PageRegions::none(corrected)
            });
        }
        let speakers = self.store.speakers(job_id)?;
        // The text as the review shows it: `PieceView`'s corrected text, else its model text.
        let shown = self
            .store
            .text(piece, &corrections, &speakers)?
            .unwrap_or_default();
        let model = kalamu_core::speakers::rename_text(
            &result.output.text,
            speakers.of(setup_id, source_id),
        );
        // Only a block placed whole needs the page's proportions; Tesseract's lines do not.
        let aspect = if result.output.regions.iter().any(|r| r.lines.is_empty()) {
            let job = self.store.job(job_id)?;
            job.source(source_id)
                .and_then(|source| self.page_aspect(source, &piece.piece))
        } else {
            None
        };
        let origin = if result.provider.as_str().is_empty() {
            kalamu_core::regions::RegionOrigin::Imported
        } else {
            kalamu_core::regions::RegionOrigin::Provider
        };
        Ok(PageRegions {
            result: revision,
            ..PageRegions::of_origin(
                &result.output.regions,
                &model,
                &shown,
                corrected,
                aspect,
                origin,
            )
        })
    }

    /// The height over the width of `piece` as it was read, which is how the review shows it: a
    /// PDF page with its own rotation; an image turned upright by its EXIF orientation or as its
    /// file's own turn says, or turned, cropped and split as the researcher set (#53); a split
    /// spread's half alone. None when the file cannot be read (moved or deleted: the review cannot
    /// show the scan either) or the piece is not a page.
    pub(crate) fn page_aspect(&self, source: &SourceFile, piece: &PieceRef) -> Option<f32> {
        let PieceRef::Page { number, half } = *piece else {
            return None;
        };
        if let Some(imported) = source.imported_ocr.as_deref() {
            if let Some(scan) = imported.scan.as_deref()
                && let Some(aspect) = self.page_aspect(scan, piece)
            {
                return Some(aspect);
            }
            let page = imported.pages.iter().find(|p| p.number == number)?;
            return (page.width > 0 && page.height > 0)
                .then_some(page.height as f32 / page.width as f32);
        }
        let sizes = self.read_sizes(source, number)?;
        let (width, height) = match (half, sizes.as_slice()) {
            (None, [page]) => *page,
            // Split at a fold of its own, which need not be in its middle.
            (Some(PageHalf::Left), [left, _]) => *left,
            (Some(PageHalf::Right), [_, right]) => *right,
            // Split in the middle, as its file's spreads are.
            (Some(_), [(width, height)]) => (width / 2.0, *height),
            _ => return None,
        };
        (width > 0.0 && height > 0.0).then_some(height / width)
    }

    /// The sizes page `number` was read at, measured in the source file the first time one of its
    /// pages is asked for. A failed read is not kept, so a file put back is read again.
    fn read_sizes(&self, source: &SourceFile, number: u32) -> Option<ReadSizes> {
        {
            let cache = lock(&self.review.page_sizes);
            if cache.are_of(source)
                && let Some(sizes) = cache.sizes.get(&number)
            {
                return Some(sizes.clone());
            }
        }
        // Read without holding the lock: a large PDF takes a moment to parse.
        let read = read_page_sizes(source, number);
        let mut cache = lock(&self.review.page_sizes);
        if !cache.are_of(source) {
            *cache = PageSizes {
                source: Some((source.id, source.prepared.clone())),
                sizes: HashMap::new(),
            };
        }
        cache.sizes.extend(read);
        cache.sizes.get(&number).cloned()
    }
}

/// The sizes a source's pages were read at: every page of a PDF or an image file, measured at
/// once; of a document of image files, page `number`'s file alone.
fn read_page_sizes(source: &SourceFile, number: u32) -> Vec<(u32, ReadSizes)> {
    let open = |path: &str, sha256: &str| {
        let image = ImageSource::open(Path::new(path)).ok()?;
        Some(image.prepared_by(&source.prepared, sha256))
    };
    let read = |image: &ImageSource, frame: u32| -> Option<ReadSizes> {
        let sizes = image.read_sizes(frame)?;
        Some(sizes.iter().map(|&(w, h)| (w as f32, h as f32)).collect())
    };
    if source.is_page_set() {
        return source
            .page_file(number)
            .and_then(|(page, frame)| read(&open(&page.path, &page.sha256)?, frame))
            .map(|sizes| vec![(number, sizes)])
            .unwrap_or_default();
    }
    match source.kind {
        InputKind::Pdf => PdfSource::open(Path::new(&source.path))
            .map(|pdf| {
                (1..=pdf.page_count())
                    .filter_map(|n| pdf.display_size(n).map(|size| (n, vec![size])))
                    .collect()
            })
            .unwrap_or_default(),
        InputKind::Image => open(&source.path, &source.sha256)
            .map(|image| {
                (1..=image.page_count())
                    .filter_map(|n| read(&image, n).map(|sizes| (n, sizes)))
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}
