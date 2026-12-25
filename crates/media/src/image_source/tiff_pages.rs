//! The pages of a TIFF, decoded with `tiff` directly: `image` reads only the first, and refuses
//! several kinds that archives scan.

use std::io::{Cursor, Read, Seek};

use image::DynamicImage;
use tiff::decoder::DecodingResult;

use super::DECODED_BYTES;
use crate::MediaError;

fn tiff_err(e: tiff::TiffError) -> MediaError {
    MediaError::Image(e.to_string())
}

/// A TIFF decoder that takes the pages archives scan. The crate's defaults refuse a page that
/// decodes to more than 256 MiB, which a colour A3 page at 600 dpi in 16 bits per channel
/// (7,016 × 9,921 pixels, 418 MB) passes; a gigabyte takes an A2 page so scanned, and a strip
/// read at once up to half that.
pub(super) fn tiff_decoder<R: Read + Seek>(
    reader: R,
) -> Result<tiff::decoder::Decoder<R>, MediaError> {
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

/// The pages of a TIFF as their directories say, in order.
#[derive(Default)]
pub(super) struct TiffPages {
    /// The width and height of each as it is stored.
    pub(super) sizes: Vec<(u32, u32)>,
    /// How each lies ([`turns`]).
    pub(super) turns: Vec<u8>,
}

/// The pages of a TIFF, read from their directories alone.
pub(super) fn tiff_pages<R: Read + Seek>(reader: R) -> Result<TiffPages, MediaError> {
    let mut decoder = tiff_decoder(reader)?;
    let mut pages = TiffPages::default();
    loop {
        pages.sizes.push(decoder.dimensions().map_err(tiff_err)?);
        pages.turns.push(turns(&mut decoder));
        if !decoder.more_images() {
            return Ok(pages);
        }
        decoder.next_image().map_err(tiff_err)?;
    }
}

/// The quarter turns clockwise that put the decoder's page upright, as its scanner marked it
/// (Orientation). None for a page it marked as a mirror's image, which no turn puts right, and
/// for a mark that says nothing.
fn turns<R: Read + Seek>(decoder: &mut tiff::decoder::Decoder<R>) -> u8 {
    let orientation = decoder.find_tag_unsigned::<u16>(tiff::tags::Tag::Orientation);
    match orientation {
        Ok(Some(6)) => 1,
        Ok(Some(3)) => 2,
        Ok(Some(8)) => 3,
        _ => 0,
    }
}

/// One page of a TIFF; `image` reads only the first, so pages are decoded with `tiff` directly.
/// Every bit depth of grey up to 16 bits, palette colour, CMYK and the YCbCr of a JPEG are
/// converted, the channels stored together or one after the other: a microfilm's or a library's
/// black-and-white scan is 1-bit, usually compressed as CCITT Group 4, and a colour scan is
/// often a JPEG within the TIFF.
pub(super) fn tiff_page(bytes: &[u8], number: u32) -> Result<DynamicImage, MediaError> {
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
    let mut data = DecodingResult::U8(Vec::new());
    let layout = decoder.read_image_to_buffer(&mut data).map_err(tiff_err)?;
    if layout.planes > 1 {
        // Only the first plane is read when all of them pass the decoder's limits.
        if data.as_buffer(0).as_bytes().len() < layout.complete_len {
            return Err(tiff_err(tiff::TiffError::LimitsExceeded));
        }
        data = interleaved(data, layout.planes);
    }
    to_image((w, h), color, data).ok_or_else(|| unsupported(format!("{color:?}")))
}

/// PhotometricInterpretation for colours looked up in the page's ColorMap.
const PALETTE: u16 = 3;

/// A page whose channels are stored one after the other (every red, then every green, then every
/// blue), its samples put back pixel by pixel. Samples of other sizes than 8 and 16 bits are
/// left as they are: no such page is converted.
fn interleaved(data: DecodingResult, planes: usize) -> DecodingResult {
    fn woven<T: Copy>(planar: &[T], planes: usize) -> Vec<T> {
        let pixels = planar.len() / planes;
        (0..pixels)
            .flat_map(|pixel| (0..planes).map(move |plane| planar[plane * pixels + pixel]))
            .collect()
    }
    match data {
        DecodingResult::U8(buf) => DecodingResult::U8(woven(&buf, planes)),
        DecodingResult::U16(buf) => DecodingResult::U16(woven(&buf, planes)),
        other => other,
    }
}

/// A page decoded by `tiff`, as an image to convert; `None` for a format it gives that is not
/// converted (floating point, Lab).
fn to_image(
    (w, h): (u32, u32),
    color: tiff::ColorType,
    data: DecodingResult,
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
        // Grey with a channel more, transparency most often, which is dropped.
        (
            ColorType::Multiband {
                bit_depth: 8,
                num_samples,
            },
            U8(buf),
        ) => {
            let grey = buf.into_iter().step_by(usize::from(num_samples)).collect();
            DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, grey)?)
        }
        (
            ColorType::Multiband {
                bit_depth: 16,
                num_samples,
            },
            U16(buf),
        ) => {
            let grey = buf.into_iter().step_by(usize::from(num_samples)).collect();
            DynamicImage::ImageLuma16(image::ImageBuffer::from_raw(w, h, grey)?)
        }
        // The light and the two colour differences of a JPEG, which `tiff` leaves as they are.
        (ColorType::YCbCr(8), U8(buf)) => {
            let rgb = buf
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|p| rgb_of([p[0], p[1], p[2]]))
                .collect();
            DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, rgb)?)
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

/// The colour of a JPEG's sample, by the weights JPEG files are written with (Rec. 601). A TIFF
/// may name others: its colours are then a shade off, which reading a page does not mind.
fn rgb_of([light, blue, red]: [u8; 3]) -> [u8; 3] {
    let (light, blue, red) = (
        f32::from(light),
        f32::from(blue) - 128.0,
        f32::from(red) - 128.0,
    );
    [
        light + 1.402 * red,
        light - 0.344_136 * blue - 0.714_136 * red,
        light + 1.772 * blue,
    ]
    .map(|c| c.round().clamp(0.0, 255.0) as u8)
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

/// A TIFF whose pages were scanned lying as its scanner says, for tests here and in other
/// crates: each a white page of the width and height given once it is upright, with a black
/// square in its top-left corner, and stored as the Orientation given says it lies.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_tiff(pages: &[(u32, u32, u16)]) -> Vec<u8> {
    let drawn: Vec<(image::GrayImage, u16)> = pages
        .iter()
        .map(|&(width, height, orientation)| {
            let side = width.min(height) / 4;
            let page = image::GrayImage::from_fn(width, height, |x, y| {
                image::Luma([if x.max(y) < side { 0 } else { 255 }])
            });
            (page, orientation)
        })
        .collect();
    written(&drawn).unwrap_or_default()
}

/// A TIFF of one page seen as `upright`, stored as `orientation` says it lies, for tests here and
/// in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn scanned_tiff(upright: image::GrayImage, orientation: u16) -> Vec<u8> {
    written(&[(upright, orientation)]).unwrap_or_default()
}

#[cfg(any(test, feature = "test-support"))]
fn written(pages: &[(image::GrayImage, u16)]) -> tiff::TiffResult<Vec<u8>> {
    use image::imageops::{rotate90, rotate180, rotate270};
    use tiff::encoder::{TiffEncoder, colortype::Gray8};
    let mut out = Cursor::new(Vec::new());
    let mut file = TiffEncoder::new(&mut out)?;
    for (upright, orientation) in pages {
        let stored = match orientation {
            3 => rotate180(upright),
            6 => rotate270(upright),
            8 => rotate90(upright),
            _ => upright.clone(),
        };
        let mut page = file.new_image::<Gray8>(stored.width(), stored.height())?;
        page.encoder()
            .write_tag(tiff::tags::Tag::Orientation, *orientation)?;
        page.write_data(stored.as_raw())?;
    }
    Ok(out.into_inner())
}
