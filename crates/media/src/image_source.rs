use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Cursor, Read, Seek};
use std::path::Path;

use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader};
use kalamu_core::{PageHalf, Preparation, PreparedPage};

use crate::region::{MIN_REGION_PIXELS, RegionRefusal, pixel_box};
use crate::{MediaError, Unprepared};

mod tiff_pages;

#[cfg(any(test, feature = "test-support"))]
pub use tiff_pages::{sample_tiff, scanned_tiff};
use tiff_pages::{tiff_page, tiff_pages};

/// Longest side sent to a provider; larger scans are scaled down (Claude refuses above 8000 px).
const MAX_SIDE: u32 = 7_680;
/// The most a decoded page may take: a gigabyte.
const DECODED_BYTES: usize = 1 << 30;

/// What an image file's header says of it, with its pages' preparations: how many pages it
/// has, their sizes and how each is read (whole, or as two at a fold). Enough to plan a
/// document's pieces and to check it, without the file's pixels: a document of hundreds of
/// photographs is planned from the first kilobytes of each ([`Shape::read`]).
pub(crate) struct Shape {
    mime: String,
    /// Width and height of each page, as stored (before EXIF orientation).
    sizes: Vec<(u32, u32)>,
    /// The quarter turns clockwise that put each page of a TIFF upright, as its scanner marked
    /// it. Only said here ([`crate::turns_by_file`]): a page is turned by its preparation, which
    /// its job keeps. Empty for any other image.
    lying: Vec<u8>,
    /// Whether EXIF orientation turns the image a quarter turn.
    quarter_turn: bool,
    /// Whether EXIF orientation changes the image at all (a turn, half a turn, a mirror):
    /// such a file is sent upright, decoded and turned, since not every reader honours it
    /// (Tesseract does not).
    oriented: bool,
    /// The preparation of each page that has one (#53), by page of the file.
    prepared: HashMap<u32, Preparation>,
    /// Those of them that are the file's own turn, not the researcher's
    /// ([`PreparedPage::by_file`]).
    by_file: HashSet<u32>,
}

impl Shape {
    /// The shape of the image `reader` gives, a file named with the extension `ext`: read from
    /// its header, and for a TIFF from each page's directory, never from its pixels.
    pub(crate) fn read<R: BufRead + Seek>(reader: R, ext: &str) -> Result<Self, MediaError> {
        let mime = match ext {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "webp" => "image/webp",
            "tif" | "tiff" => "image/tiff",
            "bmp" => "image/bmp",
            "heic" => "image/heic",
            "heif" => "image/heif",
            _ => "application/octet-stream",
        }
        .to_string();
        let mut lying = Vec::new();
        let (sizes, quarter_turn, oriented) = if mime == "image/tiff" {
            let pages = tiff_pages(reader)?;
            lying = pages.turns;
            (pages.sizes, false, false)
        } else if mime.starts_with("image/hei") {
            // No decoder for HEIC here; providers that accept it get the file as it is.
            (vec![(0, 0)], false, false)
        } else {
            let reader = ImageReader::new(reader)
                .with_guessed_format()
                .map_err(|e| MediaError::Image(e.to_string()))?;
            if reader.format() == Some(ImageFormat::Jpeg) {
                jpeg_header(reader.into_inner())?
            } else {
                header(reader)?
            }
        };
        Ok(Self {
            mime,
            sizes,
            lying,
            quarter_turn,
            oriented,
            prepared: HashMap::new(),
            by_file: HashSet::new(),
        })
    }

    /// The shape with the preparations among `prepared` that belong to this file, found by its
    /// content (`sha256`).
    pub(crate) fn prepared_by(mut self, prepared: &[PreparedPage], sha256: &str) -> Self {
        let mine = || {
            prepared
                .iter()
                .filter(|p| p.sha256 == sha256 && !p.preparation.is_as_photographed())
        };
        self.prepared = mine().map(|p| (p.frame, p.preparation)).collect();
        self.by_file = mine().filter(|p| p.by_file).map(|p| p.frame).collect();
        self
    }

    /// See [`crate::turns_by_file`].
    pub(crate) fn turns_by_file(self) -> Vec<u8> {
        self.lying
    }

    /// See [`ImageSource::preparation`].
    pub(crate) fn preparation(&self, number: u32) -> Option<&Preparation> {
        self.prepared.get(&number)
    }

    /// The quarter turns of a page whose preparation is its file's own turn; none for any other.
    fn turns_as_photographed(&self, number: u32) -> u8 {
        self.preparation(number)
            .filter(|_| self.by_file.contains(&number))
            .map_or(0, |prep| prep.turns % 4)
    }

    /// See [`ImageSource::splits`].
    pub(crate) fn splits(&self, number: u32, split_spreads: bool) -> bool {
        match self.preparation(number) {
            Some(prep) if !self.by_file.contains(&number) => prep.fold.is_some(),
            _ => split_spreads && self.is_spread(number),
        }
    }

    pub(crate) fn page_count(&self) -> u32 {
        self.sizes.len() as u32
    }

    /// See [`ImageSource::display_size`].
    pub(crate) fn display_size(&self, number: u32) -> Option<(u32, u32)> {
        let (w, h) = self.unturned_size(number)?;
        Some(if self.turns_as_photographed(number) % 2 == 1 {
            (h, w)
        } else {
            (w, h)
        })
    }

    /// [`Self::display_size`] before the page is turned as its file says: what a preparation is
    /// made on.
    fn unturned_size(&self, number: u32) -> Option<(u32, u32)> {
        let &(w, h) = self.sizes.get(number.checked_sub(1)? as usize)?;
        if w == 0 {
            return None;
        }
        Some(if self.quarter_turn { (h, w) } else { (w, h) })
    }

    /// See [`ImageSource::is_spread`].
    pub(crate) fn is_spread(&self, number: u32) -> bool {
        self.display_size(number)
            .is_some_and(|(w, h)| crate::checks::looks_like_a_spread(w, h))
    }

    /// See [`ImageSource::is_spread_once`].
    pub(crate) fn is_spread_once(&self, number: u32, prep: &Preparation) -> Option<bool> {
        let (w, h) = kept_size(self.unturned_size(number)?, prep);
        Some(crate::checks::looks_like_a_spread(w, h))
    }

    /// See [`ImageSource::read_sizes`].
    pub(crate) fn read_sizes(&self, number: u32) -> Option<Vec<(u32, u32)>> {
        let size = self.unturned_size(number)?;
        let Some(prep) = self.preparation(number) else {
            return Some(vec![size]);
        };
        let (w, h) = kept_size(size, prep);
        Some(match prep.fold_fraction() {
            Some(fold) => {
                let mid = fold_at(w, fold);
                vec![(mid, h), (w - mid, h)]
            }
            None => vec![(w, h)],
        })
    }

    pub(crate) fn is_decodable(&self) -> bool {
        !self.mime.starts_with("image/hei")
    }
}

/// Width and height of what `prep` keeps of a page of `size`, turned and cropped, before it is
/// split.
fn kept_size(size: (u32, u32), prep: &Preparation) -> (u32, u32) {
    let turned = prep.turned_size(size);
    if prep.crop.is_none() {
        return turned;
    }
    let [_, _, w, h] = crate::region::pixel_box(turned, prep.kept());
    (w, h)
}

/// How much of a JPEG is read for its header at first: its size and its EXIF orientation come
/// before its pixels, after what the camera wrote about the photograph (a thumbnail, a colour
/// profile), which this takes but for a rare file.
const JPEG_HEADER: u64 = 512 * 1024;

/// An image's size as stored, whether its EXIF orientation turns it a quarter turn, and whether
/// it changes it at all, from the header its decoder reads.
fn header<R: BufRead + Seek>(reader: ImageReader<R>) -> Result<Header, MediaError> {
    let mut decoder = reader
        .into_decoder()
        .map_err(|e| MediaError::Image(e.to_string()))?;
    let size = decoder.dimensions();
    let orientation = decoder.orientation().ok();
    let turn = orientation.is_some_and(|o| {
        use image::metadata::Orientation::*;
        matches!(o, Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH)
    });
    let oriented = orientation.is_some_and(|o| o != image::metadata::Orientation::NoTransforms);
    Ok((vec![size], turn, oriented))
}

/// The pages' sizes, a quarter turn, any orientation.
type Header = (Vec<(u32, u32)>, bool, bool);

/// A JPEG's [`header`]. Its decoder takes the whole file into memory before it reads the
/// header, megabytes for a photograph: it is given the file's beginning, which holds the
/// header, and the whole file only when that beginning does not.
fn jpeg_header<R: BufRead + Seek>(mut file: R) -> Result<Header, MediaError> {
    let unread = |e: std::io::Error| MediaError::Image(e.to_string());
    file.seek(std::io::SeekFrom::Start(0)).map_err(unread)?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take(JPEG_HEADER)
        .read_to_end(&mut bytes)
        .map_err(unread)?;
    let read = |bytes: &[u8]| {
        let mut reader = ImageReader::new(Cursor::new(bytes));
        reader.set_format(ImageFormat::Jpeg);
        header(reader)
    };
    match read(&bytes) {
        Ok(found) => Ok(found),
        // The header runs past the beginning, or the file cannot be read: the whole says.
        Err(_) => {
            file.read_to_end(&mut bytes).map_err(unread)?;
            read(&bytes)
        }
    }
}

/// An image file: one page, or several for a multi-page TIFF.
pub struct ImageSource {
    bytes: Vec<u8>,
    /// What its header says of it, and its pages' preparations.
    shape: Shape,
}

impl ImageSource {
    pub fn open(path: &Path) -> Result<Self, MediaError> {
        let bytes = std::fs::read(path).map_err(|e| MediaError::Read {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        Self::named(bytes, path)
    }

    /// The image whose file, at `path`, holds `bytes`: its extension says what a file that does
    /// not say so itself is.
    pub(crate) fn named(bytes: Vec<u8>, path: &Path) -> Result<Self, MediaError> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        Self::from_bytes(bytes, &ext)
    }

    pub fn from_bytes(bytes: Vec<u8>, ext: &str) -> Result<Self, MediaError> {
        let shape = Shape::read(Cursor::new(&bytes), ext)?;
        Ok(Self { bytes, shape })
    }

    /// What the file's header says of it, with its pages' preparations.
    pub(crate) fn shape(&self) -> &Shape {
        &self.shape
    }

    /// The image with the preparations among `prepared` that belong to this file, found by its
    /// content (`sha256`): each page of it then read as its preparation says.
    pub fn prepared_by(self, prepared: &[PreparedPage], sha256: &str) -> Self {
        Self {
            bytes: self.bytes,
            shape: self.shape.prepared_by(prepared, sha256),
        }
    }

    /// The preparation of page `number`, if it has one.
    pub fn preparation(&self, number: u32) -> Option<&Preparation> {
        self.shape.preparation(number)
    }

    /// Whether page `number` is read as two pages: as its preparation says, or, without one of
    /// the researcher's, when the file's spreads are split and it is one.
    pub fn splits(&self, number: u32, split_spreads: bool) -> bool {
        self.shape.splits(number, split_spreads)
    }

    pub fn page_count(&self) -> u32 {
        self.shape.page_count()
    }

    /// Width and height as photographed, in pixels, turned upright by the image's EXIF
    /// orientation or as its file's own turn says; `None` when the format cannot be read here.
    pub fn display_size(&self, number: u32) -> Option<(u32, u32)> {
        self.shape.display_size(number)
    }

    /// Whether page `number`, as photographed, is wider than a page: what a page without a
    /// preparation is split by, when its file's spreads are.
    pub fn is_spread(&self, number: u32) -> bool {
        self.shape.is_spread(number)
    }

    /// Whether page `number` would be wider than a page once turned and cropped as `prep` says,
    /// whatever its own preparation; `None` when the format cannot be read here.
    pub fn is_spread_once(&self, number: u32, prep: &Preparation) -> Option<bool> {
        self.shape.is_spread_once(number, prep)
    }

    /// The width and height of each piece page `number` is read as (#53): one, or two halves
    /// when its preparation splits it at a fold, each turned and cropped as its preparation
    /// says. Worked out from the page's size with the same arithmetic as [`Self::upright`]
    /// cuts the picture, so nothing is decoded. `None` when the format cannot be read here.
    /// A page without a preparation is its size as photographed.
    pub fn read_sizes(&self, number: u32) -> Option<Vec<(u32, u32)>> {
        self.shape.read_sizes(number)
    }

    pub fn is_decodable(&self) -> bool {
        self.shape.is_decodable()
    }

    /// The page as bytes in an accepted format: the original file when possible, otherwise
    /// decoded, turned upright, cropped to the requested half and re-encoded.
    pub fn prepare(
        &self,
        number: u32,
        half: Option<PageHalf>,
        accepted: &[&str],
    ) -> Result<(String, Vec<u8>), MediaError> {
        let single_page = self.shape.sizes.len() == 1;
        let oversized = self
            .display_size(number)
            .is_some_and(|(w, h)| w.max(h) > MAX_SIDE);
        if single_page
            && half.is_none()
            && !oversized
            && !self.shape.oriented
            && self.preparation(number).is_none()
            && accepted.contains(&self.shape.mime.as_str())
        {
            return Ok((self.shape.mime.clone(), self.bytes.clone()));
        }
        let mut img = self.upright(number, half)?;
        let (w, h) = img.dimensions();
        if w.max(h) > MAX_SIDE {
            img = img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Lanczos3);
        }
        encode(&img, accepted)
    }

    /// The part of a page, or of one half of it, that the fractions `[left, top, right, bottom]`
    /// of it as shown cover, cut at the image's own pixels after its EXIF turn, in an accepted
    /// image format. Refused when it comes out under [`MIN_REGION_PIXELS`] on a side.
    pub(crate) fn prepare_region(
        &self,
        number: u32,
        half: Option<PageHalf>,
        fractions: [f32; 4],
        accepted: &[&str],
    ) -> Result<(String, Vec<u8>), MediaError> {
        let img = self.upright(number, half)?;
        let [x, y, w, h] = pixel_box(img.dimensions(), fractions);
        if w.min(h) < MIN_REGION_PIXELS {
            return Err(RegionRefusal::TooSmall.into());
        }
        let mut img = img.crop_imm(x, y, w, h);
        if w.max(h) > MAX_SIDE {
            img = img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Lanczos3);
        }
        encode(&img, accepted)
    }

    /// Page `number` decoded, turned upright, prepared as its preparation says (turned,
    /// cropped) and cut to the half asked for: at its fold when it has one, else in the middle.
    pub(crate) fn upright(
        &self,
        number: u32,
        half: Option<PageHalf>,
    ) -> Result<DynamicImage, MediaError> {
        let img = self.unprepared(number)?;
        let prep = self.preparation(number);
        let img = match prep {
            Some(prep) => prepared(img, prep),
            None => img,
        };
        let Some(half) = half else {
            return Ok(img);
        };
        let (w, h) = img.dimensions();
        // Without a fold of its own, in the middle as a spread always was (the left half the
        // narrower of an odd width).
        let mid = prep
            .and_then(Preparation::fold_fraction)
            .map_or(w / 2, |fold| fold_at(w, fold));
        Ok(match half {
            PageHalf::Left => img.crop_imm(0, 0, mid, h),
            PageHalf::Right => img.crop_imm(mid, 0, w - mid, h),
        })
    }

    /// Page `number` as photographed: decoded and turned upright by its EXIF orientation, or as
    /// its file's own turn says, with no preparation of the researcher's; what they prepare it
    /// from.
    pub fn photographed(&self, number: u32) -> Result<DynamicImage, MediaError> {
        let img = self.unprepared(number)?;
        Ok(turned(img, self.shape.turns_as_photographed(number)))
    }

    /// Page `number` decoded and turned upright by its EXIF orientation, with no preparation:
    /// what its preparation is applied to.
    fn unprepared(&self, number: u32) -> Result<DynamicImage, MediaError> {
        if !self.is_decodable() {
            return Err(MediaError::NeedsConversion(Unprepared::ImageFormat(
                self.shape.mime.trim_start_matches("image/").to_uppercase(),
            )));
        }
        // A single image has page 1 only; `decode` reads it whatever the number asked.
        if number == 0 || number > self.page_count() {
            return Err(MediaError::NoSuchPage(number.to_string()));
        }
        self.decode(number)
    }

    fn decode(&self, number: u32) -> Result<DynamicImage, MediaError> {
        if self.shape.mime == "image/tiff" {
            return tiff_page(&self.bytes, number);
        }
        upright(&self.bytes)
    }
}

/// The picture `bytes` hold, turned upright by its EXIF orientation.
fn upright(bytes: &[u8]) -> Result<DynamicImage, MediaError> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| MediaError::Image(e.to_string()))?
        .into_decoder()
        .map_err(|e| MediaError::Image(e.to_string()))?;
    // As much as a TIFF's page may take ([`tiff_pages`]): a small file may claim a picture of
    // any size.
    let mut limits = image::Limits::no_limits();
    limits.max_alloc = Some(DECODED_BYTES as u64);
    limits
        .reserve(decoder.total_bytes())
        .and_then(|()| decoder.set_limits(limits))
        .map_err(|e| MediaError::Image(e.to_string()))?;
    let orientation = decoder.orientation().ok();
    let mut img =
        DynamicImage::from_decoder(decoder).map_err(|e| MediaError::Image(e.to_string()))?;
    if let Some(o) = orientation {
        img.apply_orientation(o);
    }
    Ok(img)
}

/// A page as photographed, turned and cropped as `prep` says (#53): turned first, then the
/// part kept cut from the page so turned, at its own pixels. The fold is the caller's.
pub(crate) fn prepared(img: DynamicImage, prep: &Preparation) -> DynamicImage {
    let img = turned(img, prep.turns);
    if prep.crop.is_none() {
        return img;
    }
    let [x, y, w, h] = crate::region::pixel_box(img.dimensions(), prep.kept());
    img.crop_imm(x, y, w, h)
}

/// The image turned by `turns` quarter turns clockwise.
fn turned(img: DynamicImage, turns: u8) -> DynamicImage {
    match turns % 4 {
        1 => img.rotate90(),
        2 => img.rotate180(),
        3 => img.rotate270(),
        _ => img,
    }
}

/// The column a page `width` pixels wide is split at, for a fold `fold` of its width, keeping
/// a pixel at least on each side when there are two.
pub(crate) fn fold_at(width: u32, fold: f32) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a fraction from 0 to 1 of the page's width, rounded"
    )]
    let at = (fold * width as f32).round() as u32;
    if width < 2 {
        return width / 2;
    }
    at.clamp(1, width - 1)
}

/// PNG keeps fine strokes and is the safe choice for scans; JPEG when PNG is not accepted or
/// would be too large.
pub(crate) fn encode(
    img: &DynamicImage,
    accepted: &[&str],
) -> Result<(String, Vec<u8>), MediaError> {
    const PNG_LIMIT: usize = 15 * 1024 * 1024;
    if accepted.contains(&"image/png") {
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .map_err(|e| MediaError::Image(e.to_string()))?;
        if out.len() <= PNG_LIMIT || !accepted.contains(&"image/jpeg") {
            return Ok(("image/png".into(), out));
        }
    }
    if accepted.contains(&"image/jpeg") {
        let mut out = Vec::new();
        let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
        rgb.write_with_encoder(encoder)
            .map_err(|e| MediaError::Image(e.to_string()))?;
        return Ok(("image/jpeg".into(), out));
    }
    Err(MediaError::NeedsConversion(Unprepared::NoImages))
}

#[cfg(test)]
mod tests;
