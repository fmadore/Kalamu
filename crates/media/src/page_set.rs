//! A document of image files read as its pages (#52): each file opened only when one of its
//! pages is read, and checked then against the hash it was added with, so a page whose file
//! was moved, deleted or replaced fails on its own with a reason naming the file, while the
//! other pages are read. Originals are only read.
//!
//! Planning the document's pieces and checking it ask only how each file's pages are shaped
//! (their sizes, a spread, a preparation): that is read from the file's header
//! ([`Shape`]), so a document of hundreds of photographs is not read whole before its first
//! page is.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use kalamu_core::{PageFile, PageHalf, Preparation, PreparedPage, WarningKind};
use sha2::{Digest, Sha256};

use crate::image_source::Shape;
use crate::{ImageSource, MediaError, checks, modified_ms};

/// The files of a document of pages, in its order.
pub struct PageSet {
    pages: Vec<PageFile>,
    /// The preparations of the pages that have one (#53), each by its file's content and frame.
    prepared: Vec<PreparedPage>,
    /// The file last opened, kept for the next page, which is most often in the same file (a
    /// multi-page TIFF, or the two halves of a spread).
    last: Mutex<Option<(usize, Arc<ImageSource>)>>,
    /// The shape of each file asked about so far, read from its header.
    shapes: Mutex<HashMap<usize, Arc<Shape>>>,
}

impl PageSet {
    pub fn new(pages: Vec<PageFile>) -> Self {
        Self {
            pages,
            prepared: Vec::new(),
            last: Mutex::new(None),
            shapes: Mutex::new(HashMap::new()),
        }
    }

    /// The document with its pages' preparations, each page then read as its own says.
    pub fn prepared_by(mut self, prepared: Vec<PreparedPage>) -> Self {
        self.prepared = prepared;
        self
    }

    /// Every page of every file, in order.
    pub fn page_count(&self) -> u32 {
        self.pages.iter().map(|p| p.frames.max(1)).sum()
    }

    /// The file holding page `number` of the document, its place in the list, and which of the
    /// file's pages it is.
    fn locate(&self, number: u32) -> Option<(usize, u32)> {
        let mut first = 1;
        for (i, page) in self.pages.iter().enumerate() {
            let frames = page.frames.max(1);
            if number >= first && number < first + frames {
                return Some((i, number - first + 1));
            }
            first += frames;
        }
        None
    }

    /// The file at `index`, read and checked against what it held when it was added.
    fn open(&self, index: usize) -> Result<Arc<ImageSource>, MediaError> {
        let mut last = self.last.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((i, img)) = last.as_ref()
            && *i == index
        {
            return Ok(img.clone());
        }
        let page = self
            .pages
            .get(index)
            .ok_or_else(|| MediaError::NoSuchPage(index.to_string()))?;
        let img = Arc::new(read_page(page)?.prepared_by(&self.prepared, &page.sha256));
        *last = Some((index, img.clone()));
        Ok(img)
    }

    /// The shape of the file at `index`, from its header, checked against what the file held
    /// when it was added as [`Self::open`] checks it. Kept once read: a document's pages are
    /// asked about several times (its pieces, then its checks) before any is read.
    fn shape(&self, index: usize) -> Result<Arc<Shape>, MediaError> {
        let mut shapes = self.shapes.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(shape) = shapes.get(&index) {
            return Ok(shape.clone());
        }
        let page = self
            .pages
            .get(index)
            .ok_or_else(|| MediaError::NoSuchPage(index.to_string()))?;
        let shape = Arc::new(read_shape(page)?.prepared_by(&self.prepared, &page.sha256));
        shapes.insert(index, shape.clone());
        Ok(shape)
    }

    pub fn is_spread(&self, number: u32) -> bool {
        self.page(number)
            .is_some_and(|(shape, frame)| shape.is_spread(frame))
    }

    /// See [`ImageSource::is_spread_once`].
    pub fn is_spread_once(&self, number: u32, prep: &Preparation) -> Option<bool> {
        let (shape, frame) = self.page(number)?;
        shape.is_spread_once(frame, prep)
    }

    /// Whether page `number` is read as two pages ([`ImageSource::splits`]).
    pub fn splits(&self, number: u32, split_spreads: bool) -> bool {
        self.page(number)
            .is_some_and(|(shape, frame)| shape.splits(frame, split_spreads))
    }

    /// The shape of the file holding page `number`, and which of its pages it is; `None` when
    /// it cannot be read, which fails the page when it is.
    fn page(&self, number: u32) -> Option<(Arc<Shape>, u32)> {
        let (index, frame) = self.locate(number)?;
        Some((self.shape(index).ok()?, frame))
    }

    /// Page `number` as photographed ([`ImageSource::photographed`]).
    pub fn photographed(&self, number: u32) -> Result<image::DynamicImage, MediaError> {
        let (index, frame) = self
            .locate(number)
            .ok_or_else(|| MediaError::NoSuchPage(number.to_string()))?;
        self.open(index)?.photographed(frame)
    }

    /// Page `number` of the document in an accepted format.
    pub fn prepare(
        &self,
        number: u32,
        half: Option<PageHalf>,
        accepted: &[&str],
    ) -> Result<(String, Vec<u8>), MediaError> {
        let (index, frame) = self
            .locate(number)
            .ok_or_else(|| MediaError::NoSuchPage(number.to_string()))?;
        self.open(index)?.prepare(frame, half, accepted)
    }

    /// The part of page `number` of the document that the fractions cover; see
    /// [`ImageSource::prepare_region`].
    pub(crate) fn prepare_region(
        &self,
        number: u32,
        half: Option<PageHalf>,
        fractions: [f32; 4],
        accepted: &[&str],
    ) -> Result<(String, Vec<u8>), MediaError> {
        let (index, frame) = self
            .locate(number)
            .ok_or_else(|| MediaError::NoSuchPage(number.to_string()))?;
        self.open(index)?
            .prepare_region(frame, half, fractions, accepted)
    }

    /// Each file's checks, its pages numbered as the document numbers them. A file that cannot
    /// be read is left to fail when its page is.
    pub fn warnings(&self) -> Vec<WarningKind> {
        let mut spreads = Vec::new();
        let mut low: Vec<u32> = Vec::new();
        let mut lowest: Option<u32> = None;
        let mut unsupported: Option<String> = None;
        let mut first = 1;
        for (i, page) in self.pages.iter().enumerate() {
            if let Ok(shape) = self.shape(i) {
                for kind in checks::image_warnings(&shape) {
                    match kind {
                        WarningKind::DoublePageSpread { pages } => {
                            spreads.extend(pages.into_iter().map(|n| n + first - 1));
                        }
                        WarningKind::LowResolution { pages, dpi } => {
                            low.extend(pages.into_iter().map(|n| n + first - 1));
                            lowest = Some(lowest.map_or(dpi, |l| l.min(dpi)));
                        }
                        WarningKind::UnsupportedImage { detail } => unsupported = Some(detail),
                        _ => {}
                    }
                }
            }
            first += page.frames.max(1);
        }
        let mut out = Vec::new();
        if let Some(detail) = unsupported {
            out.push(WarningKind::UnsupportedImage { detail });
        }
        if !spreads.is_empty() {
            out.push(WarningKind::DoublePageSpread { pages: spreads });
        }
        if let Some(dpi) = lowest {
            out.push(WarningKind::LowResolution { pages: low, dpi });
        }
        out
    }
}

/// The quarter turns clockwise that put each page of an image file upright, as its scanner
/// marked it there (a TIFF's Orientation), in order: empty for any other image, turned as it is
/// decoded. Read from the pages' directories alone, and refused when the file is not what was
/// added.
pub fn turns_by_file(file: &PageFile) -> Result<Vec<u8>, MediaError> {
    let tiff = matches!(extension(Path::new(&file.path)).as_str(), "tif" | "tiff");
    if !tiff {
        return Ok(Vec::new());
    }
    Ok(read_shape(file)?.turns_by_file())
}

/// A page's file read whole, refused when it is not what was added: its size or, when the time
/// it was last changed moved, its hash differs.
fn read_page(page: &PageFile) -> Result<ImageSource, MediaError> {
    let (path, metadata) = as_added(page)?;
    let bytes = std::fs::read(path).map_err(|e| unread(page, &e))?;
    if !same_time(page, &metadata) && hex::encode(Sha256::digest(&bytes)) != page.sha256 {
        return Err(MediaError::PageChanged(page.file_name.clone()));
    }
    ImageSource::from_bytes(bytes, &extension(path))
}

/// The shape of a page's file, refused as [`read_page`] refuses it. Only the header is read
/// when the file's size and the time it was last changed are those it was added with; when
/// that time moved the file is read whole, once, for its hash, as reading its page does.
fn read_shape(page: &PageFile) -> Result<Shape, MediaError> {
    let (path, metadata) = as_added(page)?;
    if !same_time(page, &metadata) {
        let bytes = std::fs::read(path).map_err(|e| unread(page, &e))?;
        if hex::encode(Sha256::digest(&bytes)) != page.sha256 {
            return Err(MediaError::PageChanged(page.file_name.clone()));
        }
        return Shape::read(std::io::Cursor::new(&bytes), &extension(path));
    }
    let file = std::fs::File::open(path).map_err(|e| unread(page, &e))?;
    Shape::read(std::io::BufReader::new(file), &extension(path))
}

/// Checks each page's file as reading it would, with nothing decoded: hashed only when the time
/// it was last changed moved.
pub(crate) fn check_files(pages: &[PageFile]) -> Result<(), MediaError> {
    for page in pages {
        let (path, metadata) = as_added(page)?;
        if !same_time(page, &metadata) && crate::hash_file(path)? != page.sha256 {
            return Err(MediaError::PageChanged(page.file_name.clone()));
        }
    }
    Ok(())
}

/// The page's file and what the disk says of it, refused when its size is not the one it was
/// added with.
fn as_added(page: &PageFile) -> Result<(&Path, std::fs::Metadata), MediaError> {
    let path = Path::new(&page.path);
    let metadata = std::fs::metadata(path).map_err(|e| unread(page, &e))?;
    if metadata.len() != page.size_bytes {
        return Err(MediaError::PageChanged(page.file_name.clone()));
    }
    Ok((path, metadata))
}

/// Whether the file was last changed when it was added: its hash is then taken as read.
fn same_time(page: &PageFile, metadata: &std::fs::Metadata) -> bool {
    page.modified_ms.is_some() && modified_ms(metadata) == page.modified_ms
}

fn unread(page: &PageFile, e: &std::io::Error) -> MediaError {
    MediaError::Read {
        path: page.path.clone(),
        message: e.to_string(),
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests;
