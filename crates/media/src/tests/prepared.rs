//! A photograph's preparation (#53): turned, cropped and split where the researcher said, the
//! file only read, and every place on what is read found again on the photograph.

use std::io::Cursor;

use image::{DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage};
use kalamu_core::prepared::onto_photograph;
use kalamu_core::{PageHalf, PageSample, PieceRef, Preparation, PreparedPage};

use super::oriented_png;
use crate::image_source::fold_at;
use crate::{ImageSource, MediaError, OpenSource};

const RED: Rgb<u8> = Rgb([255, 0, 0]);

fn png_of(img: RgbImage) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut out), ImageFormat::Png);
    out
}

/// A white picture `w` × `h` with a red square of `side` pixels from `(x, y)`.
fn marked(w: u32, h: u32, (x, y): (u32, u32), side: u32) -> RgbImage {
    let mut img = RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));
    for dx in 0..side {
        for dy in 0..side {
            img.put_pixel(x + dx, y + dy, RED);
        }
    }
    img
}

/// The middle of the red pixels of a picture, in fractions of it; `None` without any.
fn red_middle(img: &DynamicImage) -> Option<(f32, f32)> {
    let rgb = img.to_rgb8();
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for (x, y, p) in rgb.enumerate_pixels() {
        if p[0] > 200 && p[1] < 60 && p[2] < 60 {
            sx += x as f32 + 0.5;
            sy += y as f32 + 0.5;
            n += 1.0;
        }
    }
    (n > 0.0).then(|| (sx / n / rgb.width() as f32, sy / n / rgb.height() as f32))
}

fn decoded(bytes: &[u8]) -> DynamicImage {
    image::load_from_memory(bytes).unwrap_or_else(|e| panic!("{e}"))
}

fn one(prep: Preparation) -> Vec<PreparedPage> {
    vec![PreparedPage {
        sha256: "photo".into(),
        frame: 1,
        preparation: prep,
    }]
}

#[test]
fn a_turned_cropped_and_split_page_is_found_again_on_the_photograph() -> Result<(), MediaError> {
    // Stored on its side with EXIF orientation 6, as a phone writes a photograph held
    // sideways: 400 × 300 stored, 300 × 400 upright, of an odd width once cropped.
    let stored = marked(400, 300, (250, 60), 12);
    let photo = ImageSource::from_bytes(oriented_png(&png_of(stored), 6), "png")?;
    let upright = photo.photographed(1)?;
    assert_eq!(upright.dimensions(), (300, 400));
    let expected = red_middle(&upright).unwrap_or_else(|| panic!("no mark"));

    for turns in 0..4 {
        let prep = Preparation {
            turns,
            crop: Some([700, 900, 9_350, 9_100]),
            fold: Some(4_300),
            keep_whole: false,
        }
        .checked()
        .unwrap_or_else(|e| panic!("{e}"));
        let img = ImageSource::from_bytes(
            oriented_png(&png_of(marked(400, 300, (250, 60), 12)), 6),
            "png",
        )?
        .prepared_by(&one(prep), "photo");
        assert!(
            img.splits(1, false),
            "its fold splits it, whatever the file's choice"
        );
        let mut found = 0;
        for half in [PageHalf::Left, PageHalf::Right] {
            let (_, bytes) = img.prepare(1, Some(half), &["image/png"])?;
            let read = decoded(&bytes);
            let Some((x, y)) = red_middle(&read) else {
                continue;
            };
            found += 1;
            let [px, py, _, _] = onto_photograph(Some(&prep), Some(half), [x, y, 0.0, 0.0]);
            assert!(
                (px - expected.0).abs() < 0.01 && (py - expected.1).abs() < 0.01,
                "turns {turns}, {half:?}: ({px}, {py}) for {expected:?}"
            );
        }
        assert_eq!(found, 1, "turns {turns}: the mark is on one half");
    }
    Ok(())
}

#[test]
fn a_page_without_a_preparation_is_split_in_the_middle_as_before() -> Result<(), MediaError> {
    // An odd width: the left half was always the narrower.
    let img = ImageSource::from_bytes(png_of(marked(301, 200, (0, 0), 1)), "png")?;
    assert!(img.splits(1, true) && !img.splits(1, false));
    let (_, left) = img.prepare(1, Some(PageHalf::Left), &["image/png"])?;
    let (_, right) = img.prepare(1, Some(PageHalf::Right), &["image/png"])?;
    assert_eq!(decoded(&left).width(), 150);
    assert_eq!(decoded(&right).width(), 151);
    Ok(())
}

#[test]
fn a_preparation_decides_the_split_and_is_never_the_file_sent_as_it_is() -> Result<(), MediaError> {
    let bytes = png_of(marked(300, 200, (10, 10), 4));
    // As photographed, a page that fits is sent as its own file.
    let plain = ImageSource::from_bytes(bytes.clone(), "png")?;
    assert_eq!(plain.prepare(1, None, &["image/png"])?.1, bytes);

    // A spread kept whole: its preparation has no fold, so ticking the file's split does not
    // split it.
    let whole = Preparation {
        crop: Some([0, 0, 9_000, 10_000]),
        ..Preparation::default()
    };
    let kept = OpenSource::Image(
        ImageSource::from_bytes(bytes.clone(), "png")?.prepared_by(&one(whole), "photo"),
    );
    assert_eq!(
        kept.pieces(true, PageSample::All, 0),
        vec![PieceRef::page(1)]
    );
    let sent = kept.prepare(&PieceRef::page(1), &["image/png"], "p")?;
    assert_ne!(sent.bytes, bytes, "the crop is sent, not the file");
    assert_eq!(decoded(&sent.bytes).dimensions(), (270, 200));

    // A spread explicitly kept whole without turning or cropping also overrides split_spreads.
    let unsplit = Preparation {
        keep_whole: true,
        ..Preparation::default()
    };
    let unsplit_src = OpenSource::Image(
        ImageSource::from_bytes(bytes.clone(), "png")?.prepared_by(&one(unsplit), "photo"),
    );
    assert_eq!(
        unsplit_src.pieces(true, PageSample::All, 0),
        vec![PieceRef::page(1)]
    );

    // A preparation for another file changes nothing here.
    let other = ImageSource::from_bytes(bytes.clone(), "png")?.prepared_by(&one(whole), "other");
    assert_eq!(other.prepare(1, None, &["image/png"])?.1, bytes);
    assert!(OpenSource::Image(other).splits_as_photographed(1, true));
    Ok(())
}

#[test]
fn the_photograph_is_shown_upright_and_smaller_with_its_own_size() -> Result<(), MediaError> {
    let stored = marked(400, 300, (0, 0), 2);
    let photo = OpenSource::Image(
        ImageSource::from_bytes(oriented_png(&png_of(stored), 6), "png")?.prepared_by(
            &one(Preparation {
                turns: 2,
                ..Preparation::default()
            }),
            "photo",
        ),
    );
    let shown = photo.photographed(1, 100)?;
    assert_eq!(
        (shown.width, shown.height),
        (300, 400),
        "the photograph's own size"
    );
    assert_eq!(shown.mime, "image/jpeg");
    let small = decoded(&shown.bytes);
    assert_eq!(small.dimensions(), (75, 100), "upright, never prepared");
    Ok(())
}

#[test]
fn a_fold_leaves_a_pixel_at_least_on_each_side() {
    assert_eq!(fold_at(101, 0.5), 51);
    assert_eq!(fold_at(10, 0.01), 1);
    assert_eq!(fold_at(10, 0.99), 9);
    assert_eq!(fold_at(1, 0.5), 0);
}
