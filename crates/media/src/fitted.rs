//! A picture made to fit a model's largest side before it is sent (the catalogue's
//! `image_max_side`, set for the models of a server of the researcher's own): a page drawn at
//! 300 dpi is several thousand pixels a side, several megabytes in the request and, for a model
//! that reads a picture at its own size, thousands of tokens of its context. Kept in its own
//! format, PNG staying PNG; a picture that already fits is sent as it was prepared, its bytes
//! untouched. Anything that is not a picture is left alone. A page made smaller no longer
//! states the resolution it was drawn at: only an engine that measures its words on the page
//! (Tesseract, for ALTO) reads that, and none has a largest side.

use std::io::Cursor;

use image::{
    ExtendedColorType, ImageFormat, ImageReader, codecs::jpeg::JpegEncoder, imageops::FilterType,
};
use kalamu_core::PreparedInput;

use crate::MediaError;

/// Quality used when re-encoding a resized JPEG page: preserves handwriting and small print
/// without inflating file size unnecessarily.
const JPEG_QUALITY: u8 = 92;

/// `input`, no larger than `max_side` pixels on its longest side.
pub fn within_side(input: PreparedInput, max_side: u32) -> Result<PreparedInput, MediaError> {
    let format = match input.mime.as_str() {
        "image/png" => ImageFormat::Png,
        "image/jpeg" => ImageFormat::Jpeg,
        _ => return Ok(input),
    };
    let max_side = max_side.max(1);
    let (width, height) = ImageReader::with_format(Cursor::new(&input.bytes), format)
        .into_dimensions()
        .map_err(|e| MediaError::Image(e.to_string()))?;
    if width.max(height) <= max_side {
        return Ok(input);
    }
    let picture = image::load_from_memory_with_format(&input.bytes, format)
        .map_err(|e| MediaError::Image(e.to_string()))?;
    // Triangle, as a photograph shown is made smaller: a page is rarely made much smaller (a
    // 300 dpi A4 page, 2,480 by 3,508 pixels, to 2,048), and Lanczos takes several times longer.
    let fitted = picture.resize(max_side, max_side, FilterType::Triangle);
    let mut bytes = Vec::new();
    let written = match format {
        // JPEG holds no transparency: written from its colours alone at high quality.
        ImageFormat::Jpeg => {
            let rgb = fitted.to_rgb8();
            JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY).encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )
        }
        _ => fitted.write_to(&mut Cursor::new(&mut bytes), format),
    };
    written.map_err(|e| MediaError::Image(e.to_string()))?;
    Ok(PreparedInput {
        bytes: bytes.into(),
        ..input
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use image::{DynamicImage, GenericImageView, RgbImage};
    use kalamu_core::PieceRef;

    fn picture(width: u32, height: u32, format: ImageFormat, mime: &str) -> PreparedInput {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::new(width, height))
            .write_to(&mut Cursor::new(&mut bytes), format)
            .unwrap();
        PreparedInput {
            piece: PieceRef::page(1),
            mime: mime.into(),
            bytes: bytes.into(),
            file_name: "page-p1.png".into(),
        }
    }

    fn sides(input: &PreparedInput) -> (u32, u32) {
        image::load_from_memory(&input.bytes).unwrap().dimensions()
    }

    #[test]
    fn a_page_larger_than_the_side_is_made_to_fit_in_its_own_format() {
        let page = picture(2_480, 3_508, ImageFormat::Png, "image/png");
        let fitted = within_side(page, 2_048).unwrap();
        assert_eq!(fitted.mime, "image/png");
        assert_eq!(
            image::guess_format(&fitted.bytes).unwrap(),
            ImageFormat::Png
        );
        let (w, h) = sides(&fitted);
        assert_eq!(h, 2_048);
        assert!((1_447..=1_449).contains(&w), "{w}");

        let photo = picture(4_000, 3_000, ImageFormat::Jpeg, "image/jpeg");
        let fitted = within_side(photo, 1_000).unwrap();
        assert_eq!(
            image::guess_format(&fitted.bytes).unwrap(),
            ImageFormat::Jpeg
        );
        assert_eq!(sides(&fitted), (1_000, 750));
    }

    #[test]
    fn a_picture_that_fits_and_a_text_are_sent_as_they_are() {
        let small = picture(800, 1_000, ImageFormat::Png, "image/png");
        assert_eq!(
            within_side(small.clone(), 2_048).unwrap().bytes,
            small.bytes
        );
        let text = PreparedInput {
            piece: PieceRef::Whole,
            mime: "text/plain".into(),
            bytes: b"Bamako, 1957".to_vec().into(),
            file_name: "letter.txt".into(),
        };
        let kept = within_side(text.clone(), 10).unwrap();
        assert_eq!((kept.mime, kept.bytes), (text.mime, text.bytes));
    }

    #[test]
    fn a_picture_that_cannot_be_read_is_said_so() {
        let broken = PreparedInput {
            bytes: b"\x89PNG not really".to_vec().into(),
            ..picture(10, 10, ImageFormat::Png, "image/png")
        };
        assert!(matches!(
            within_side(broken, 100),
            Err(MediaError::Image(_))
        ));
    }
}
