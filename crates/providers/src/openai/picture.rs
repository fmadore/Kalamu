//! The detail a page sent as a picture is read at: `high` unless the catalogue asks for another
//! (`original` on a model OpenAI documents it for, which keeps the picture's own size and suits
//! OCR), and `high` again for a picture `original` would make OpenAI refuse.
//!
//! At `original` the API keeps the picture's size and refuses one that needs more than 30,000
//! patches of 32 × 32 pixels (images-vision guide, *Image input requirements*); it shrinks it to
//! fit only at `high`. A photograph of 50 megapixels, or a broadsheet page drawn at 300 dpi,
//! passes that limit: it is sent at `high` rather than refused. Its size is read from the file's
//! header; a picture whose size cannot be read is sent at `high` too.

use kalamu_core::{PreparedInput, Tuning};

/// What OpenAI calls its usual detail for a page, and the one sent when no other is asked.
pub(super) const HIGH: &str = "high";
/// The most patches a picture may need at `original` detail.
const MAX_PATCHES: u64 = 30_000;
/// A patch's side, in pixels.
const PATCH: u64 = 32;

/// The detail `input` is sent at, for a model tuned as `tuning`.
pub(super) fn detail<'a>(tuning: &'a Tuning, input: &PreparedInput) -> &'a str {
    match tuning.image_detail.as_deref() {
        None => HIGH,
        Some("original") => match size(&input.mime, &input.bytes) {
            Some((w, h)) if patches(w, h) <= MAX_PATCHES => "original",
            _ => HIGH,
        },
        Some(other) => other,
    }
}

fn patches(width: u32, height: u32) -> u64 {
    u64::from(width).div_ceil(PATCH) * u64::from(height).div_ceil(PATCH)
}

/// A picture's width and height from its header: PNG, JPEG or WebP, the formats sent.
pub(super) fn size(mime: &str, bytes: &[u8]) -> Option<(u32, u32)> {
    match mime {
        "image/png" => png(bytes),
        "image/jpeg" => jpeg(bytes),
        "image/webp" => webp(bytes),
        _ => None,
    }
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn be16(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes(
        b.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn le16(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_le_bytes(
        b.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn le24(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at + 3)?;
    Some(u32::from(s[0]) | u32::from(s[1]) << 8 | u32::from(s[2]) << 16)
}

/// The header chunk, first after the signature.
fn png(b: &[u8]) -> Option<(u32, u32)> {
    if !b.starts_with(b"\x89PNG\r\n\x1a\n") || b.get(12..16)? != b"IHDR" {
        return None;
    }
    Some((be32(b, 16)?, be32(b, 20)?))
}

/// The first start-of-frame segment; the EXIF turn is not applied, as patches are counted the
/// same either way.
fn jpeg(b: &[u8]) -> Option<(u32, u32)> {
    if !b.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut at = 2;
    loop {
        // Fill bytes may come before a marker.
        while *b.get(at)? == 0xff && *b.get(at + 1)? == 0xff {
            at += 1;
        }
        if *b.get(at)? != 0xff {
            return None;
        }
        let marker = *b.get(at + 1)?;
        match marker {
            // Markers without a length.
            0x01 | 0xd0..=0xd7 => at += 2,
            // Start of frame, except the DHT, JPG and DAC markers in the same range.
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                return Some((be16(b, at + 7)?, be16(b, at + 5)?));
            }
            0xd9 | 0xda => return None,
            _ => at += 2 + usize::try_from(be16(b, at + 2)?).ok()?,
        }
    }
}

/// The first chunk: lossy (`VP8 `), lossless (`VP8L`) or extended (`VP8X`).
fn webp(b: &[u8]) -> Option<(u32, u32)> {
    if b.get(0..4)? != b"RIFF" || b.get(8..12)? != b"WEBP" {
        return None;
    }
    match b.get(12..16)? {
        b"VP8 " => Some((le16(b, 26)? & 0x3fff, le16(b, 28)? & 0x3fff)),
        b"VP8L" => {
            let bits = u32::from_le_bytes(b.get(21..25)?.try_into().ok()?);
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8X" => Some((le24(b, 24)? + 1, le24(b, 27)? + 1)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kalamu_core::PieceRef;

    fn png_of(w: u32, h: u32) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        b.extend(w.to_be_bytes());
        b.extend(h.to_be_bytes());
        b.extend([8, 2, 0, 0, 0]);
        b
    }

    fn jpeg_of(w: u16, h: u16) -> Vec<u8> {
        let mut b = vec![0xff, 0xd8];
        // An APP0 segment before the frame, as most files have.
        b.extend([0xff, 0xe0, 0, 4, 0, 0]);
        b.extend([0xff, 0xc0, 0, 11, 8]);
        b.extend(h.to_be_bytes());
        b.extend(w.to_be_bytes());
        b.extend([1, 1, 0x11, 0]);
        b
    }

    fn picture(mime: &str, bytes: Vec<u8>) -> PreparedInput {
        PreparedInput {
            piece: PieceRef::page(1),
            mime: mime.into(),
            bytes: bytes.into(),
            file_name: "p1".into(),
        }
    }

    #[test]
    fn sizes_are_read_from_each_format_header() {
        assert_eq!(size("image/png", &png_of(2480, 3508)), Some((2480, 3508)));
        assert_eq!(size("image/jpeg", &jpeg_of(4032, 3024)), Some((4032, 3024)));
        let mut lossless = b"RIFF\0\0\0\0WEBPVP8L\0\0\0\0\x2f".to_vec();
        // 400 × 300: each side less one, in 14 bits.
        let bits: u32 = 399 | (299 << 14);
        lossless.extend(bits.to_le_bytes());
        assert_eq!(size("image/webp", &lossless), Some((400, 300)));
        assert_eq!(size("image/jpeg", &[0xff, 0xd8, 0xff]), None);
        assert_eq!(size("application/pdf", b"%PDF"), None);
    }

    #[test]
    fn original_detail_is_asked_only_where_openai_would_take_it() {
        let original = Tuning {
            image_detail: Some("original".into()),
            ..Tuning::default()
        };
        // A page drawn at 300 dpi: 78 × 110 patches.
        let page = picture("image/png", png_of(2480, 3508));
        assert_eq!(detail(&original, &page), "original");
        // A broadsheet drawn at 300 dpi needs more than 30,000 patches: refused at `original`.
        let broadsheet = picture("image/png", png_of(7000, 5174));
        assert_eq!(detail(&original, &broadsheet), HIGH);
        // A size that cannot be read is not risked.
        let unread = picture("image/jpeg", vec![0xff, 0xd8, 0xff]);
        assert_eq!(detail(&original, &unread), HIGH);
        // A model the catalogue asks nothing of is sent the usual detail.
        assert_eq!(detail(&Tuning::default(), &page), HIGH);
    }
}
