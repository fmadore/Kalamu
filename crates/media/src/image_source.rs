use std::collections::HashMap;
use std::io::{BufRead, Cursor, Read, Seek};
use std::path::Path;

use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader};
use kalamu_core::{PageHalf, Preparation, PreparedPage};

use crate::region::{MIN_REGION_PIXELS, RegionRefusal, pixel_box};
use crate::{MediaError, Unprepared};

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
    /// Whether EXIF orientation turns the image a quarter turn.
    quarter_turn: bool,
    /// Whether EXIF orientation changes the image at all (a turn, half a turn, a mirror):
    /// such a file is sent upright, decoded and turned, since not every reader honours it
    /// (Tesseract does not).
    oriented: bool,
    /// The researcher's preparation of each page that has one (#53), by page of the file.
    prepared: HashMap<u32, Preparation>,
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
        let (sizes, quarter_turn, oriented) = if mime == "image/tiff" {
            (tiff_sizes(reader)?, false, false)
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
            quarter_turn,
            oriented,
            prepared: HashMap::new(),
        })
    }

    /// The shape with the preparations among `prepared` that belong to this file, found by its
    /// content (`sha256`).
    pub(crate) fn prepared_by(mut self, prepared: &[PreparedPage], sha256: &str) -> Self {
        self.prepared = prepared
            .iter()
            .filter(|p| p.sha256 == sha256 && !p.preparation.is_as_photographed())
            .map(|p| (p.frame, p.preparation))
            .collect();
        self
    }

    /// See [`ImageSource::preparation`].
    pub(crate) fn preparation(&self, number: u32) -> Option<&Preparation> {
        self.prepared.get(&number)
    }

    /// See [`ImageSource::splits`].
    pub(crate) fn splits(&self, number: u32, split_spreads: bool) -> bool {
        match self.preparation(number) {
            Some(prep) => prep.fold.is_some(),
            None => split_spreads && self.is_spread(number),
        }
    }

    pub(crate) fn page_count(&self) -> u32 {
        self.sizes.len() as u32
    }

    /// See [`ImageSource::display_size`].
    pub(crate) fn display_size(&self, number: u32) -> Option<(u32, u32)> {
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

    /// See [`ImageSource::read_sizes`].
    pub(crate) fn read_sizes(&self, number: u32) -> Option<Vec<(u32, u32)>> {
        let size = self.display_size(number)?;
        let Some(prep) = self.preparation(number) else {
            return Some(vec![size]);
        };
        let (w, h) = if prep.turns % 2 == 1 {
            (size.1, size.0)
        } else {
            size
        };
        let (w, h) = if prep.crop.is_some() {
            let [_, _, w, h] = crate::region::pixel_box((w, h), prep.kept());
            (w, h)
        } else {
            (w, h)
        };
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

    /// Whether page `number` is read as two pages: as its preparation says, or, without one,
    /// when the file's spreads are split and it is one.
    pub fn splits(&self, number: u32, split_spreads: bool) -> bool {
        self.shape.splits(number, split_spreads)
    }

    pub fn page_count(&self) -> u32 {
        self.shape.page_count()
    }

    /// Width and height as displayed, in pixels; `None` when the format cannot be read here.
    pub fn display_size(&self, number: u32) -> Option<(u32, u32)> {
        self.shape.display_size(number)
    }

    /// Whether page `number`, as photographed, is wider than a page: what a page without a
    /// preparation is split by, when its file's spreads are.
    pub fn is_spread(&self, number: u32) -> bool {
        self.shape.is_spread(number)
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
        let img = self.photographed(number)?;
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

    /// Page `number` as photographed: decoded and turned upright by its EXIF orientation, with
    /// no preparation; what the researcher prepares it from.
    pub fn photographed(&self, number: u32) -> Result<DynamicImage, MediaError> {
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
    // As much as a TIFF's page may take ([`tiff_decoder`]): a small file may claim a picture
    // of any size.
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
    let img = match prep.turns % 4 {
        1 => img.rotate90(),
        2 => img.rotate180(),
        3 => img.rotate270(),
        _ => img,
    };
    if prep.crop.is_none() {
        return img;
    }
    let [x, y, w, h] = crate::region::pixel_box(img.dimensions(), prep.kept());
    img.crop_imm(x, y, w, h)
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

fn tiff_err(e: tiff::TiffError) -> MediaError {
    MediaError::Image(e.to_string())
}

/// A TIFF decoder that takes the pages archives scan. The crate's defaults refuse a page that
/// decodes to more than 256 MiB, which a colour A3 page at 600 dpi in 16 bits per channel
/// (7,016 × 9,921 pixels, 418 MB) passes; a gigabyte takes an A2 page so scanned, and a strip
/// read at once up to half that.
fn tiff_decoder<R: Read + Seek>(reader: R) -> Result<tiff::decoder::Decoder<R>, MediaError> {
    let limits = {
        let mut limits = tiff::decoder::Limits::default();
        limits.decoding_buffer_size = DECODED_BYTES;
        limits.intermediate_buffer_size = 1 << 29;
        limits
    };
    Ok(tiff::decoder::Decoder::new(reader)
        .map_err(tiff_err)?
        .with_limits(limits))
}

/// The size of each page of a TIFF, read from the pages' directories alone.
fn tiff_sizes<R: Read + Seek>(reader: R) -> Result<Vec<(u32, u32)>, MediaError> {
    let mut decoder = tiff_decoder(reader)?;
    let mut sizes = vec![decoder.dimensions().map_err(tiff_err)?];
    while decoder.more_images() {
        decoder.next_image().map_err(tiff_err)?;
        sizes.push(decoder.dimensions().map_err(tiff_err)?);
    }
    Ok(sizes)
}

/// One page of a TIFF; `image` reads only the first, so pages are decoded with `tiff` directly.
/// Every bit depth of grey up to 16 bits, palette colour and CMYK are converted: a microfilm's
/// or a library's black-and-white scan is 1-bit, usually compressed as CCITT Group 4.
fn tiff_page(bytes: &[u8], number: u32) -> Result<DynamicImage, MediaError> {
    let mut decoder = tiff_decoder(Cursor::new(bytes))?;
    let index = number
        .checked_sub(1)
        .ok_or_else(|| MediaError::NoSuchPage(number.to_string()))?;
    decoder
        .seek_to_image(index as usize)
        .map_err(|_| MediaError::NoSuchPage(number.to_string()))?;
    let (w, h) = decoder.dimensions().map_err(tiff_err)?;
    let unsupported = |what: String| {
        MediaError::Image(format!(
            "TIFF page {number} uses a colour format that cannot be converted ({what})"
        ))
    };
    let photometric = decoder
        .find_tag_unsigned::<u16>(tiff::tags::Tag::PhotometricInterpretation)
        .map_err(tiff_err)?;
    if photometric == Some(PALETTE) {
        return palette_page(bytes, &mut decoder, index, (w, h))
            .and_then(|img| img.ok_or_else(|| unsupported("palette".into())));
    }
    let color = decoder.colortype().map_err(tiff_err)?;
    let data = decoder.read_image().map_err(tiff_err)?;
    to_image((w, h), color, data).ok_or_else(|| unsupported(format!("{color:?}")))
}

/// PhotometricInterpretation for colours looked up in the page's ColorMap.
const PALETTE: u16 = 3;

/// A page decoded by `tiff`, as an image to convert; `None` for a format it gives that is not
/// converted (floating point, Lab, YCbCr not turned into RGB by its compression).
fn to_image(
    (w, h): (u32, u32),
    color: tiff::ColorType,
    data: tiff::decoder::DecodingResult,
) -> Option<DynamicImage> {
    use tiff::ColorType;
    use tiff::decoder::DecodingResult::{U8, U16};
    Some(match (color, data) {
        // Below 8 bits, rows are packed and start on a byte; white is the highest value, the
        // decoder having turned a page that says "white is zero" round.
        (ColorType::Gray(bits @ (1 | 2 | 4)), U8(buf)) => {
            let max = (1u32 << bits) - 1;
            let row = (w as usize * bits as usize).div_ceil(8);
            let mut grey = Vec::with_capacity(w as usize * h as usize);
            for y in 0..h as usize {
                for x in 0..w as usize {
                    let v = packed(&buf, row, x, y, bits)? as u32;
                    grey.push((v * 255 / max) as u8);
                }
            }
            DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, grey)?)
        }
        (ColorType::Gray(8), U8(buf)) => {
            DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, buf)?)
        }
        (ColorType::GrayA(8), U8(buf)) => {
            DynamicImage::ImageLumaA8(image::GrayAlphaImage::from_raw(w, h, buf)?)
        }
        (ColorType::RGB(8), U8(buf)) => {
            DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, buf)?)
        }
        (ColorType::RGBA(8), U8(buf)) => {
            DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w, h, buf)?)
        }
        (ColorType::Gray(16), U16(buf)) => {
            DynamicImage::ImageLuma16(image::ImageBuffer::from_raw(w, h, buf)?)
        }
        (ColorType::GrayA(16), U16(buf)) => {
            DynamicImage::ImageLumaA16(image::ImageBuffer::from_raw(w, h, buf)?)
        }
        (ColorType::RGB(16), U16(buf)) => {
            DynamicImage::ImageRgb16(image::ImageBuffer::from_raw(w, h, buf)?)
        }
        (ColorType::RGBA(16), U16(buf)) => {
            DynamicImage::ImageRgba16(image::ImageBuffer::from_raw(w, h, buf)?)
        }
        // Ink to light, without a colour profile: near enough for reading a page. Alpha, when
        // there is one, is dropped.
        (ColorType::CMYK(8) | ColorType::CMYKA(8), U8(buf)) => {
            let step = if matches!(color, ColorType::CMYK(_)) {
                4
            } else {
                5
            };
            let rgb = buf
                .chunks_exact(step)
                .flat_map(|p| {
                    let light = |ink: u8| u32::from(255 - ink) * u32::from(255 - p[3]) / 255;
                    [light(p[0]) as u8, light(p[1]) as u8, light(p[2]) as u8]
                })
                .collect();
            DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, rgb)?)
        }
        (ColorType::CMYK(16) | ColorType::CMYKA(16), U16(buf)) => {
            let step = if matches!(color, ColorType::CMYK(_)) {
                4
            } else {
                5
            };
            let rgb = buf
                .chunks_exact(step)
                .flat_map(|p| {
                    let light = |ink: u16| {
                        (u64::from(65_535 - ink) * u64::from(65_535 - p[3]) / 65_535) as u16
                    };
                    [light(p[0]), light(p[1]), light(p[2])]
                })
                .collect();
            DynamicImage::ImageRgb16(image::ImageBuffer::from_raw(w, h, rgb)?)
        }
        _ => return None,
    })
}

/// The `bits`-bit sample at `(x, y)` of rows `row` bytes long, packed from the high bit.
fn packed(buf: &[u8], row: usize, x: usize, y: usize, bits: u8) -> Option<u8> {
    let bit = x * bits as usize;
    let byte = buf.get(y * row + bit / 8)?;
    let shift = 8 - bits as usize - bit % 8;
    Some((byte >> shift) & ((1u16 << bits) - 1) as u8)
}

/// A palette page, which `tiff` does not decode: its indices are read from a copy of the file
/// that calls the page grey, then looked up in the page's ColorMap. `None` for a palette of
/// more than 8 bits or a ColorMap too short for it.
fn palette_page(
    bytes: &[u8],
    decoder: &mut tiff::decoder::Decoder<Cursor<&[u8]>>,
    index: u32,
    (w, h): (u32, u32),
) -> Result<Option<DynamicImage>, MediaError> {
    use tiff::tags::Tag;
    let bits = decoder
        .find_tag_unsigned::<u8>(Tag::BitsPerSample)
        .map_err(tiff_err)?
        .unwrap_or(1);
    let map = decoder.get_tag_u16_vec(Tag::ColorMap).map_err(tiff_err)?;
    let entries = 1usize << bits.min(16);
    if !matches!(bits, 1 | 2 | 4 | 8) || map.len() < 3 * entries {
        return Ok(None);
    }
    let Some(ifd) = decoder.ifd_pointer() else {
        return Ok(None);
    };
    let Some(grey) = called_grey(bytes, decoder.byte_order(), ifd.0) else {
        return Ok(None);
    };
    let mut indices = tiff_decoder(Cursor::new(&grey[..]))?;
    indices.seek_to_image(index as usize).map_err(tiff_err)?;
    let tiff::decoder::DecodingResult::U8(buf) = indices.read_image().map_err(tiff_err)? else {
        return Ok(None);
    };
    let row = (w as usize * bits as usize).div_ceil(8);
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for y in 0..h as usize {
        for x in 0..w as usize {
            let Some(i) = packed(&buf, row, x, y, bits).map(usize::from) else {
                return Ok(None);
            };
            // The ColorMap holds every red, then every green, then every blue, in 16 bits.
            rgb.extend([map[i], map[entries + i], map[2 * entries + i]].map(|c| (c >> 8) as u8));
        }
    }
    Ok(image::RgbImage::from_raw(w, h, rgb).map(DynamicImage::ImageRgb8))
}

/// A copy of a TIFF whose directory at `ifd` calls its page grey (black is zero) instead of
/// palette colour, so its samples decode as they are stored. `None` when the directory cannot
/// be found in the bytes as the format lays it out.
fn called_grey(bytes: &[u8], order: tiff::tags::ByteOrder, ifd: u64) -> Option<Vec<u8>> {
    let little = order == tiff::tags::ByteOrder::LittleEndian;
    let read = |at: usize, len: usize| -> Option<u64> {
        let field = bytes.get(at..at.checked_add(len)?)?;
        let fold = |n: u64, b: &u8| n << 8 | u64::from(*b);
        Some(if little {
            field.iter().rev().fold(0, fold)
        } else {
            field.iter().fold(0, fold)
        })
    };
    // Classic TIFF: a 2-byte entry count, entries of 12 bytes holding their value from byte 8.
    // BigTIFF (version 43): an 8-byte count, entries of 20 bytes, the value from byte 12.
    let big = read(2, 2)? == 43;
    let (count_len, entry_len, value_at) = if big { (8, 20, 12) } else { (2, 12, 8) };
    let ifd = usize::try_from(ifd).ok()?;
    let count = usize::try_from(read(ifd, count_len)?).ok()?;
    let mut copy = bytes.to_vec();
    for n in 0..count {
        let entry = ifd + count_len + n * entry_len;
        // The tag, stored as a SHORT (type 3), so its value is the field's first two bytes.
        if read(entry, 2)? == 262 && read(entry + 2, 2)? == 3 {
            let at = entry + value_at;
            let one = if little { [1, 0] } else { [0, 1] };
            copy.get_mut(at..at + 2)?.copy_from_slice(&one);
            return Some(copy);
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Small TIFFs of the formats scans come in, made for these tests with ImageMagick and
    /// Pillow: 13 × 6 pixels with the left six columns black (red in the palette pages, blue
    /// to their right), the right ones white, so every row ends part-way through a byte; the
    /// grey ones a gradient, one level a row.
    fn fixture(name: &str) -> ImageSource {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("tiff")
            .join(name);
        ImageSource::open(&path).unwrap()
    }

    fn rgb(source: &ImageSource, page: u32, x: u32, y: u32) -> [u8; 3] {
        source.decode(page).unwrap().to_rgb8().get_pixel(x, y).0
    }

    #[test]
    fn one_bit_pages_convert_however_compressed_and_whichever_way_round() {
        for name in ["g4-min-is-white.tif", "g4-min-is-black.tif", "bilevel.tif"] {
            let source = fixture(name);
            let img = source.decode(1).unwrap();
            assert_eq!((img.width(), img.height()), (13, 6), "{name}");
            assert_eq!(rgb(&source, 1, 0, 0), [0, 0, 0], "{name}");
            assert_eq!(rgb(&source, 1, 5, 5), [0, 0, 0], "{name}");
            assert_eq!(rgb(&source, 1, 6, 0), [255, 255, 255], "{name}");
            assert_eq!(rgb(&source, 1, 12, 5), [255, 255, 255], "{name}");
            let (mime, png) = source.prepare(1, None, &["image/png"]).unwrap();
            assert_eq!(mime, "image/png");
            assert!(png.starts_with(b"\x89PNG"), "{name}");
        }
    }

    #[test]
    fn every_page_of_a_multi_page_group_4_file_converts() {
        let source = fixture("g4-min-is-black.tif");
        assert_eq!(source.page_count(), 2);
        assert_eq!(rgb(&source, 2, 0, 0), [0, 0, 0]);
        assert_eq!(rgb(&source, 2, 12, 0), [255, 255, 255]);
        assert!(matches!(source.decode(3), Err(MediaError::NoSuchPage(_))));
        let (_, left) = source
            .prepare(2, Some(PageHalf::Left), &["image/png"])
            .unwrap();
        assert!(left.starts_with(b"\x89PNG"));
    }

    #[test]
    fn grey_of_two_and_four_bits_spreads_over_the_whole_range() {
        // A gradient from black at the top to white at the bottom, one level a row.
        for (name, levels) in [("gray2.tif", 4u32), ("gray4.tif", 16)] {
            let source = fixture(name);
            let img = source.decode(1).unwrap().to_luma8();
            let column: Vec<u8> = (0..levels).map(|y| img.get_pixel(3, y).0[0]).collect();
            assert_eq!(column[0], 0, "{name}");
            assert_eq!(column[levels as usize - 1], 255, "{name}");
            assert!(column.windows(2).all(|w| w[0] < w[1]), "{name}: {column:?}");
        }
    }

    #[test]
    fn palette_pages_take_their_colours_from_the_colour_map() {
        for name in ["palette4.tif", "palette8.tif"] {
            let source = fixture(name);
            assert_eq!(rgb(&source, 1, 0, 0), [255, 0, 0], "{name}");
            assert_eq!(rgb(&source, 1, 8, 0), [0, 0, 255], "{name}");
        }
    }

    #[test]
    fn cmyk_pages_are_turned_into_light() {
        let source = fixture("cmyk.tif");
        assert_eq!(rgb(&source, 1, 0, 0), [0, 0, 0]);
        assert_eq!(rgb(&source, 1, 12, 0), [255, 255, 255]);
        let (mime, _) = source.prepare(1, None, &["image/jpeg"]).unwrap();
        assert_eq!(mime, "image/jpeg");
    }

    /// The directory of an uncompressed 16-bit RGB page of `w` × `h` pixels, whose one strip
    /// runs past the end of the file: enough to see whether a decoder would take its size.
    fn page_header(w: u32, h: u32) -> Vec<u8> {
        let entries: [(u16, u16, u32); 10] = [
            (256, 4, w),         // ImageWidth
            (257, 4, h),         // ImageLength
            (258, 3, 16),        // BitsPerSample, the same for the three samples
            (259, 3, 1),         // Compression: none
            (262, 3, 2),         // PhotometricInterpretation: RGB
            (273, 4, 200),       // StripOffsets
            (277, 3, 3),         // SamplesPerPixel
            (278, 4, h),         // RowsPerStrip
            (279, 4, w * h * 6), // StripByteCounts
            (284, 3, 1),         // PlanarConfiguration: chunky
        ];
        let mut tiff = b"II*\0".to_vec();
        tiff.extend(8u32.to_le_bytes());
        tiff.extend((entries.len() as u16).to_le_bytes());
        for (tag, kind, value) in entries {
            tiff.extend(tag.to_le_bytes());
            tiff.extend(kind.to_le_bytes());
            tiff.extend(1u32.to_le_bytes());
            match kind {
                3 => tiff.extend((value as u16).to_le_bytes().into_iter().chain([0, 0])),
                _ => tiff.extend(value.to_le_bytes()),
            }
        }
        tiff.extend(0u32.to_le_bytes());
        tiff.resize(256, 0);
        tiff
    }

    #[test]
    fn the_decoder_takes_a_colour_a3_page_at_600_dpi_in_16_bits() {
        // 418 MB decoded: refused by the crate's default limits, taken by ours, which then
        // find the file shorter than its strip.
        let header = page_header(7_016, 9_921);
        let mut default = tiff::decoder::Decoder::new(Cursor::new(&header[..])).unwrap();
        assert!(matches!(
            default.read_image(),
            Err(tiff::TiffError::LimitsExceeded)
        ));
        let mut ours = tiff_decoder(Cursor::new(&header[..])).unwrap();
        let read = ours.read_image();
        assert!(
            !matches!(read, Err(tiff::TiffError::LimitsExceeded) | Ok(_)),
            "{read:?}"
        );
    }

    /// A few bytes claiming a picture of 40,000 pixels a side, 4.8 GB decoded: refused before
    /// the memory is asked for.
    #[test]
    fn a_picture_too_large_to_hold_is_refused_before_it_is_decoded() {
        let mut header = b"IHDR".to_vec();
        for side in [40_000u32, 40_000] {
            header.extend(side.to_be_bytes());
        }
        header.extend([8, 2, 0, 0, 0]);
        let mut sum = u32::MAX;
        for byte in &header {
            sum ^= u32::from(*byte);
            for _ in 0..8 {
                sum = (sum >> 1) ^ (0xEDB8_8320 & (sum & 1).wrapping_neg());
            }
        }
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0d".to_vec();
        png.extend(&header);
        png.extend((!sum).to_be_bytes());
        png.extend(b"\0\0\0\0IDAT\x35\xaf\x06\x1e");
        let refused = upright(&png).unwrap_err().to_string();
        assert!(refused.to_lowercase().contains("limit"), "{refused}");
    }

    /// A reader that counts what is read from the file under it.
    struct Counted<R> {
        inner: R,
        read: std::rc::Rc<std::cell::Cell<usize>>,
    }

    impl<R: Read> Read for Counted<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.inner.read(buf)?;
            self.read.set(self.read.get() + n);
            Ok(n)
        }
    }

    impl<R: Seek> Seek for Counted<R> {
        fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
            self.inner.seek(pos)
        }
    }

    /// A photograph's shape is read from its header: a file of megabytes gives its size, its
    /// turn and its pages from a few kilobytes, and the same answers as the file read whole.
    #[test]
    fn a_shape_is_read_from_the_header_not_the_pixels() {
        // Noise, so neither format packs it small.
        let mut seed = 7u32;
        let noisy = image::RgbImage::from_fn(1800, 1200, |_, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8])
        });
        let noisy = DynamicImage::ImageRgb8(noisy);
        for (ext, accepted) in [("png", "image/png"), ("jpg", "image/jpeg")] {
            let (_, bytes) = encode(&noisy, &[accepted]).unwrap();
            assert!(bytes.len() > 500_000, "{ext}: {} bytes", bytes.len());
            let read = std::rc::Rc::new(std::cell::Cell::new(0));
            let counted = Counted {
                inner: Cursor::new(&bytes[..]),
                read: read.clone(),
            };
            let shape = Shape::read(std::io::BufReader::new(counted), ext).unwrap();
            assert!(
                read.get() <= 600 * 1024,
                "{ext}: {} of {} bytes read",
                read.get(),
                bytes.len()
            );
            let whole = ImageSource::from_bytes(bytes, ext).unwrap();
            assert_eq!(shape.display_size(1), Some((1800, 1200)));
            assert_eq!(shape.display_size(1), whole.display_size(1));
            assert_eq!(shape.page_count(), whole.page_count());
            assert_eq!(shape.is_spread(1), whole.is_spread(1));
        }
    }

    /// `jpeg` with an EXIF segment after its first marker giving orientation 6 (a quarter
    /// turn), as a phone writes a photograph held upright, and `padding` bytes of another
    /// segment after it, as a camera's own notes take.
    fn turned_jpeg(jpeg: &[u8], padding: usize) -> Vec<u8> {
        let exif: [u8; 32] = [
            b'E', b'x', b'i', b'f', 0, 0, b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0,
            0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0,
        ];
        let mut out = jpeg[..2].to_vec();
        out.extend_from_slice(&[0xFF, 0xE1]);
        out.extend_from_slice(&(exif.len() as u16 + 2).to_be_bytes());
        out.extend_from_slice(&exif);
        let mut left = padding;
        while left > 0 {
            let len = left.min(60_000);
            out.extend_from_slice(&[0xFF, 0xE5]);
            out.extend_from_slice(&(len as u16 + 2).to_be_bytes());
            out.extend(std::iter::repeat_n(0u8, len));
            left -= len;
        }
        out.extend_from_slice(&jpeg[2..]);
        out
    }

    /// A JPEG's turn is read from its beginning as from the whole file, and a header that runs
    /// past that beginning is still read, from the whole file.
    #[test]
    fn a_jpeg_s_orientation_is_read_from_its_beginning_or_the_whole() {
        let page = DynamicImage::ImageRgb8(image::RgbImage::new(1600, 1000));
        let (_, jpeg) = encode(&page, &["image/jpeg"]).unwrap();
        for padding in [0, JPEG_HEADER as usize + 10_000] {
            let bytes = turned_jpeg(&jpeg, padding);
            let shape = Shape::read(Cursor::new(&bytes[..]), "jpg").unwrap();
            assert_eq!(shape.display_size(1), Some((1000, 1600)), "{padding}");
            assert!(shape.oriented && shape.quarter_turn, "{padding}");
            assert!(!shape.is_spread(1), "{padding}: upright, it is one page");
            // The picture decoded is the one the shape describes.
            let whole = ImageSource::from_bytes(bytes, "jpg").unwrap();
            assert_eq!(whole.photographed(1).unwrap().dimensions(), (1000, 1600));
        }
        // Not a JPEG at all, whatever its name: refused as before.
        assert!(Shape::read(Cursor::new(&b"\xFF\xD8\xFFnothing"[..]), "jpg").is_err());
    }
}
