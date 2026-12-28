//! PDF pages drawn as images, for engines that read images only (Tesseract), and pages drawn
//! small for the review's strip of thumbnails.
//!
//! hayro, a PDF rasterizer written in Rust with no unsafe code, draws the single-page PDF that
//! the other models are sent, so a page split into halves is drawn as the half the others read.
//! The specification first named PDFium; hayro needs no library shipped beside the app on each
//! system ([decision](../../../docs/decisions/2026-11-04-tesseract.md)).

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::Pixmap;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

use crate::MediaError;

/// Pages are drawn at this resolution, Tesseract's own recommendation for print.
pub const DPI: f32 = 300.0;
/// The longest side a page is drawn at, so a poster-sized page does not take gigabytes.
const MAX_SIDE: f32 = 7000.0;

/// The widest a thumbnail is drawn, whatever is asked.
pub const THUMBNAIL_MAX_WIDTH: u32 = 400;

/// The `tEXt` keyword under which a drawn page states the resolution it was drawn at, in dots
/// per inch (`300`, `241.32`), which Tesseract's record of the page reads back. A scan given
/// as a PNG never carries it, so a scan's own resolution tag is not taken for a drawing.
pub const RESOLUTION_KEYWORD: &str = "Kalamu drawn dpi";

/// The first page of `pdf` as a PNG on a white ground, at [`DPI`] or less for a very large page.
/// The PNG states the resolution used twice: as its `pHYs` chunk, for any program that reads
/// one, and exactly, under [`RESOLUTION_KEYWORD`]. Its pixels are the same either way.
///
/// The page's bytes are taken, not borrowed: the rasterizer keeps what it reads, and a page cut
/// for this is not copied again to be drawn.
pub fn first_page_png(pdf: Vec<u8>) -> Result<Vec<u8>, MediaError> {
    let mut used = DPI;
    let png = draw_first_page(pdf, |width, height| {
        let scale = full_scale(width, height);
        used = scale * 72.0;
        (scale, scale)
    })?;
    Ok(with_resolution(png, used))
}

/// The scale [`first_page_png`] draws a page `width` by `height` points at.
fn full_scale(width: f32, height: f32) -> f32 {
    let scale = DPI / 72.0;
    let longest = width.max(height) * scale;
    if longest > MAX_SIDE {
        scale * MAX_SIDE / longest
    } else {
        scale
    }
}

/// The first page of `pdf` as a PNG no larger than `max_side` pixels on its longest side, for a
/// model that reads pictures up to that size: the picture [`first_page_png`] gives when it fits,
/// and otherwise the page drawn at once at the size that picture would be made to fit
/// ([`crate::within_side`]), pixel for pixel in width and height. A page of 2,479 by 3,508
/// pixels at 300 dpi was drawn, written as a PNG, read back, made smaller and written again;
/// drawn at 2,048 it is a third of the pixels, written once.
///
/// The picture is the same size as the one made smaller, not the same pixels: the rasterizer
/// places each stroke at the smaller size where the other averaged the pixels of the larger.
/// Like the one made smaller, it states no resolution.
pub fn first_page_png_within(pdf: Vec<u8>, max_side: u32) -> Result<Vec<u8>, MediaError> {
    let mut full = None;
    let png = draw_first_page(pdf, |width, height| {
        let scale = full_scale(width, height);
        // The size the rasterizer gives the page at that scale, each side cut to a whole pixel.
        let drawn = (pixels(width * scale), pixels(height * scale));
        match fitted_size(drawn, max_side) {
            // Half a pixel more than the side wanted, so that cut to a whole pixel it is
            // that side whatever the last digit of the product.
            Some((w, h)) => ((w as f32 + 0.5) / width, (h as f32 + 0.5) / height),
            None => {
                full = Some(scale * 72.0);
                (scale, scale)
            }
        }
    })?;
    Ok(match full {
        Some(dpi) => with_resolution(png, dpi),
        None => png,
    })
}

/// A length in pixels as the rasterizer cuts it to a whole number.
fn pixels(length: f32) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a page's side in pixels, cut as the rasterizer cuts it"
    )]
    let cut = length as u16;
    u32::from(cut)
}

/// The size a picture `drawn` is made to fit within `max_side` at, as [`crate::within_side`]
/// makes it (the `image` crate's own arithmetic: one ratio for both sides, each rounded, a
/// pixel at least); `None` when it fits already.
fn fitted_size((width, height): (u32, u32), max_side: u32) -> Option<(u32, u32)> {
    let max_side = max_side.max(1);
    if width.max(height) <= max_side || width == 0 || height == 0 {
        return None;
    }
    let ratio = f64::min(
        f64::from(max_side) / f64::from(width),
        f64::from(max_side) / f64::from(height),
    );
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a side no longer than max_side, rounded"
    )]
    let side = |length: u32| ((f64::from(length) * ratio).round() as u32).max(1);
    Some((side(width), side(height)))
}

/// A resolution as written in the PNG: two decimals at most, `300` rather than `300.00`.
fn written(dpi: f32) -> String {
    let text = format!("{dpi:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `png` with a `pHYs` chunk (pixels per metre) and a `tEXt` chunk stating `dpi`, both placed
/// right after the header, where the format allows them. Nothing else changes.
fn with_resolution(png: Vec<u8>, dpi: f32) -> Vec<u8> {
    // The signature (8 bytes), then the header chunk: length, type, 13 bytes of data, CRC.
    const AFTER_HEADER: usize = 8 + 4 + 4 + 13 + 4;
    if png.len() < AFTER_HEADER || &png[12..16] != b"IHDR" {
        return png;
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a resolution of a few hundred dots per inch, rounded"
    )]
    let per_metre = (dpi / 0.0254).round() as u32;
    let mut physical = Vec::with_capacity(9);
    physical.extend_from_slice(&per_metre.to_be_bytes());
    physical.extend_from_slice(&per_metre.to_be_bytes());
    physical.push(1); // the unit is the metre
    let mut text = RESOLUTION_KEYWORD.as_bytes().to_vec();
    text.push(0);
    text.extend_from_slice(written(dpi).as_bytes());
    let mut out = Vec::with_capacity(png.len() + 64);
    out.extend_from_slice(&png[..AFTER_HEADER]);
    chunk(&mut out, b"pHYs", &physical);
    chunk(&mut out, b"tEXt", &text);
    out.extend_from_slice(&png[AFTER_HEADER..]);
    out
}

/// A PNG chunk: its length, its type, its data and the CRC of type and data.
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    let length = u32::try_from(data.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(kind.iter().chain(data)).to_be_bytes());
}

/// The CRC-32 PNG chunks carry (ISO 3309, as zlib computes it).
fn crc32<'a>(bytes: impl Iterator<Item = &'a u8>) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A page drawn `width` pixels wide (at most [`THUMBNAIL_MAX_WIDTH`]), for a thumbnail: a
/// single-page PDF drawn as a PNG, or an image made smaller as a JPEG. Returns the picture's
/// media type and bytes: a scan's thumbnail is then a few kilobytes, not the whole page.
pub fn thumbnail(bytes: &[u8], mime: &str, width: u32) -> Result<(String, Vec<u8>), MediaError> {
    let width = width.clamp(1, THUMBNAIL_MAX_WIDTH);
    if mime == "application/pdf" {
        let png = draw_first_page(bytes.to_vec(), |page_width, _| {
            let scale = width as f32 / page_width.max(1.0);
            (scale, scale)
        })?;
        return Ok(("image/png".into(), png));
    }
    let image = image::load_from_memory(bytes)
        .map_err(|e| MediaError::Image(format!("the page could not be read: {e}")))?;
    let small = image.thumbnail(width, width.saturating_mul(4)).into_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)
        .encode_image(&small)
        .map_err(|e| MediaError::Image(format!("the thumbnail could not be saved: {e}")))?;
    Ok(("image/jpeg".into(), out))
}

/// The first page of `pdf` in greys, at most `max_side` pixels on its longest side: its width,
/// its height and a byte for each pixel, for a check that looks at how the page lies and keeps
/// nothing of it.
pub(crate) fn first_page_grey(
    pdf: Vec<u8>,
    max_side: u32,
) -> Result<(usize, usize, Vec<u8>), MediaError> {
    let drawn = first_page_drawn(pdf, |width, height| {
        let scale = full_scale(width, height).min(max_side as f32 / width.max(height).max(1.0));
        (scale, scale)
    })?;
    let grey = drawn
        .data()
        .iter()
        .map(|p| {
            // The weights the `image` crate gives a photograph's colours.
            let sum = 2126 * u32::from(p.r) + 7152 * u32::from(p.g) + 722 * u32::from(p.b);
            u8::try_from(sum / 10_000).unwrap_or(u8::MAX)
        })
        .collect();
    Ok((
        usize::from(drawn.width()),
        usize::from(drawn.height()),
        grey,
    ))
}

/// The first page of `pdf` on a white ground as a PNG, at the scales across and down that
/// `scale` gives for the page's size in points.
fn draw_first_page(
    pdf: Vec<u8>,
    scale: impl FnMut(f32, f32) -> (f32, f32),
) -> Result<Vec<u8>, MediaError> {
    first_page_drawn(pdf, scale)?
        .into_png()
        .map_err(|e| MediaError::Image(format!("the drawn page could not be saved: {e:?}")))
}

/// The first page of `pdf` drawn on a white ground, at the scales across and down that `scale`
/// gives for the page's size in points.
fn first_page_drawn(
    pdf: Vec<u8>,
    mut scale: impl FnMut(f32, f32) -> (f32, f32),
) -> Result<Pixmap, MediaError> {
    let pdf = Pdf::new(pdf)
        .map_err(|e| MediaError::Pdf(format!("the page could not be drawn: {e:?}")))?;
    let pages = pdf.pages();
    let page = pages
        .first()
        .ok_or_else(|| MediaError::Pdf("the page could not be drawn: no page".into()))?;
    let (width, height) = page.render_dimensions();
    let (x_scale, y_scale) = scale(width, height);
    Ok(render(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale,
            y_scale,
            bg_color: WHITE,
        },
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The chunks of a PNG, in order: type and data, each CRC checked.
    fn chunks(png: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
        let mut out = Vec::new();
        let mut at = 8;
        while at + 12 <= png.len() {
            let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let kind: [u8; 4] = png[at + 4..at + 8].try_into().unwrap();
            let data = png[at + 8..at + 8 + length].to_vec();
            let crc =
                u32::from_be_bytes(png[at + 8 + length..at + 12 + length].try_into().unwrap());
            assert_eq!(crc, crc32(kind.iter().chain(&data)), "{kind:?}");
            out.push((kind, data));
            at += 12 + length;
        }
        out
    }

    fn stated(png: &[u8]) -> Option<String> {
        chunks(png).into_iter().find_map(|(kind, data)| {
            let text = String::from_utf8(data).ok()?;
            let (keyword, value) = text.split_once('\0')?;
            (&kind == b"tEXt" && keyword == RESOLUTION_KEYWORD).then(|| value.to_owned())
        })
    }

    #[test]
    fn the_crc_is_pngs() {
        // The IEND chunk every PNG ends with, and the check value of CRC-32.
        assert_eq!(crc32(b"IEND".iter()), 0xAE42_6082);
        assert_eq!(crc32(b"123456789".iter()), 0xCBF4_3926);
    }

    #[test]
    fn a_page_drawn_states_its_resolution_and_keeps_its_pixels() {
        let a4 = crate::sample_pdf(&[(595.0, 842.0)], true);
        let png = first_page_png(a4.clone()).unwrap();
        assert_eq!(stated(&png).as_deref(), Some("300"));
        let kinds: Vec<[u8; 4]> = chunks(&png).into_iter().map(|(k, _)| k).collect();
        assert_eq!(&kinds[..3], [*b"IHDR", *b"pHYs", *b"tEXt"]);
        let (_, physical) = chunks(&png)
            .into_iter()
            .find(|(k, _)| k == b"pHYs")
            .unwrap();
        // 300 dpi is 11,811 pixels per metre, both ways.
        assert_eq!(physical, [0, 0, 0x2E, 0x23, 0, 0, 0x2E, 0x23, 1]);
        // The same pixels as the page drawn without them.
        let plain = draw_first_page(a4, |_, _| (DPI / 72.0, DPI / 72.0)).unwrap();
        let drawn = image::load_from_memory(&png).unwrap();
        assert_eq!(drawn, image::load_from_memory(&plain).unwrap());
        assert_eq!((drawn.width(), drawn.height()), (2479, 3508));
    }

    #[test]
    fn a_poster_is_drawn_smaller_and_says_so() {
        // 2,000 by 1,000 points: 8,333 pixels wide at 300 dpi, drawn 7,000 wide at 252 dpi.
        let poster = crate::sample_pdf(&[(2000.0, 1000.0)], false);
        let png = first_page_png(poster).unwrap();
        assert_eq!(stated(&png).as_deref(), Some("252"));
        let drawn = image::load_from_memory(&png).unwrap();
        assert_eq!(drawn.width(), 7000);
    }

    #[test]
    fn resolutions_are_written_without_trailing_zeros() {
        assert_eq!(written(300.0), "300");
        assert_eq!(written(241.316), "241.32");
        assert_eq!(written(250.5), "250.5");
    }

    #[test]
    fn a_thumbnail_carries_no_resolution() {
        let a4 = crate::sample_pdf(&[(595.0, 842.0)], true);
        let (_, png) = thumbnail(&a4, "application/pdf", 100).unwrap();
        assert_eq!(stated(&png), None);
    }

    fn size(png: &[u8]) -> (u32, u32) {
        image::ImageReader::new(std::io::Cursor::new(png))
            .with_guessed_format()
            .unwrap()
            .into_dimensions()
            .unwrap()
    }

    /// A page drawn for a model that reads smaller pictures is the size the page drawn in full
    /// then made to fit is, whatever the page's shape; one that fits is the page drawn in full,
    /// byte for byte.
    #[test]
    fn a_page_drawn_to_fit_is_the_size_of_the_page_made_to_fit() {
        for points in [
            (595.0, 842.0),
            (842.0, 595.0),
            (612.0, 792.0),
            (419.53, 595.28),
            (1190.55, 841.89),
            (2000.0, 1000.0),
            (333.3, 777.7),
            (100.0, 3000.0),
        ] {
            let pdf = crate::sample_pdf(&[points], true);
            let full = first_page_png(pdf.clone()).unwrap();
            for side in [512, 1024, 1536, 1540, 2048, 2479, 3508, 4000] {
                let made_to_fit = crate::within_side(
                    kalamu_core::PreparedInput {
                        piece: kalamu_core::PieceRef::page(1),
                        file_name: "p.png".into(),
                        mime: "image/png".into(),
                        bytes: full.clone().into(),
                    },
                    side,
                )
                .unwrap();
                let drawn = first_page_png_within(pdf.clone(), side).unwrap();
                assert_eq!(
                    size(&drawn),
                    size(&made_to_fit.bytes),
                    "{points:?} within {side}"
                );
                if size(&full).0.max(size(&full).1) <= side {
                    assert_eq!(drawn, full, "{points:?} fits {side}: drawn in full");
                } else {
                    assert_eq!(stated(&drawn), None, "{points:?} within {side}");
                    assert_eq!(stated(&made_to_fit.bytes), None);
                }
            }
        }
    }

    /// The page drawn to fit shows what the page made to fit shows: the same page, placed the
    /// same way, within what two ways of making a picture smaller differ by.
    #[test]
    fn a_page_drawn_to_fit_shows_the_page_made_to_fit() {
        let pdf = crate::sample_pdf(&[(595.0, 842.0)], true);
        let full = image::load_from_memory(&first_page_png(pdf.clone()).unwrap()).unwrap();
        let made_to_fit = full
            .resize(1024, 1024, image::imageops::FilterType::Triangle)
            .to_luma8();
        let drawn = image::load_from_memory(&first_page_png_within(pdf, 1024).unwrap())
            .unwrap()
            .to_luma8();
        assert_eq!(drawn.dimensions(), made_to_fit.dimensions());
        let differing: u64 = drawn
            .pixels()
            .zip(made_to_fit.pixels())
            .map(|(a, b)| u64::from(a.0[0].abs_diff(b.0[0])))
            .sum();
        let mean = differing as f64 / f64::from(drawn.width() * drawn.height());
        assert!(mean < 2.0, "mean difference of {mean} grey levels of 255");
    }
}
