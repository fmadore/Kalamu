#![allow(clippy::unwrap_used)]

use super::tiff_pages::tiff_decoder;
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

/// Colour scans as archives often store them, 48 × 32 pixels with the left half red and the right
/// half blue: a JPEG within the TIFF, its light and its colours apart and the colours at half the
/// size, and a page whose reds, greens and blues follow one another. Both were added to a job,
/// then failed page after page (#581).
#[test]
fn a_jpeg_within_a_tiff_and_a_page_stored_channel_by_channel_convert() {
    for (name, close) in [("ycbcr-jpeg.tif", 6), ("planar-rgb.tif", 0)] {
        let source = fixture(name);
        let img = source.decode(1).unwrap();
        assert_eq!((img.width(), img.height()), (48, 32), "{name}");
        for (x, expected) in [(3, [200, 40, 30]), (44, [30, 60, 200])] {
            let read = rgb(&source, 1, x, 20);
            assert!(
                read.iter()
                    .zip(expected)
                    .all(|(a, b)| a.abs_diff(b) <= close),
                "{name}: {read:?} at {x}"
            );
        }
        let (mime, _) = source.prepare(1, None, &["image/png"]).unwrap();
        assert_eq!(mime, "image/png");
    }
}

/// A grey page with a transparency, all of it opaque, as image editors save one.
#[test]
fn a_grey_page_with_a_transparency_converts() {
    let source = fixture("gray-alpha.tif");
    assert_eq!(rgb(&source, 1, 5, 5), [0, 0, 0]);
    assert_eq!(rgb(&source, 1, 6, 0), [255, 255, 255]);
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
        b'E', b'x', b'i', b'f', 0, 0, b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0,
        0, 1, 0, 6, 0, 0, 0, 0, 0, 0,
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
