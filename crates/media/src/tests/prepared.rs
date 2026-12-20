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
    assert_ne!(*sent.bytes, *bytes, "the crop is sent, not the file");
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

/// The input checks of a photograph with this preparation, or none.
fn checked(w: u32, h: u32, prep: Option<Preparation>) -> Vec<kalamu_core::WarningKind> {
    let img = ImageSource::from_bytes(png_of(RgbImage::new(w, h)), "png")
        .unwrap_or_else(|e| panic!("{e}"))
        .prepared_by(&prep.map(one).unwrap_or_default(), "photo");
    OpenSource::Image(img)
        .warnings(kalamu_core::SourceId::new())
        .into_iter()
        .map(|w| w.kind)
        .collect()
}

fn spread(warnings: &[kalamu_core::WarningKind]) -> bool {
    warnings
        .iter()
        .any(|w| matches!(w, kalamu_core::WarningKind::DoublePageSpread { .. }))
}

fn low(warnings: &[kalamu_core::WarningKind]) -> Option<u32> {
    warnings.iter().find_map(|w| match w {
        kalamu_core::WarningKind::LowResolution { dpi, .. } => Some(*dpi),
        _ => None,
    })
}

/// The checks look at the page as it will be read (#53): a spread split at its fold is no
/// longer warned as a spread, nor one kept whole on purpose, while a page cropped or turned
/// into a wide one is.
#[test]
fn a_prepared_page_is_checked_as_it_will_be_read() {
    let as_photographed = checked(4800, 3200, None);
    assert!(spread(&as_photographed), "{as_photographed:?}");

    let split = Preparation {
        fold: Some(5_200),
        ..Preparation::default()
    };
    let checks = checked(4800, 3200, Some(split));
    assert!(!spread(&checks), "split at its fold: {checks:?}");
    // Each half is a page of 2496 or 2304 by 3200 pixels: 273 dpi, enough.
    assert_eq!(low(&checks), None, "{checks:?}");

    let whole = Preparation {
        keep_whole: true,
        ..Preparation::default()
    };
    assert!(!spread(&checked(4800, 3200, Some(whole))));

    // A tall photograph turned a quarter is read wide.
    let turned = Preparation {
        turns: 1,
        ..Preparation::default()
    };
    assert!(spread(&checked(3200, 4800, Some(turned))));
    // A book photographed open on a wide table: the crop keeps the spread alone, which the
    // photograph as it is, nearly square, did not show.
    let cropped = Preparation {
        crop: Some([1_000, 2_000, 9_000, 8_000]),
        ..Preparation::default()
    };
    assert!(!spread(&checked(4000, 3600, None)));
    assert!(spread(&checked(4000, 3600, Some(cropped))));
}

/// A crop that keeps too few pixels is warned as the resolution it leaves; the photograph whole
/// had enough.
#[test]
fn a_crop_too_small_is_warned_as_low_resolution() {
    assert_eq!(low(&checked(3000, 4000, None)), None);
    let tight = Preparation {
        crop: Some([3_000, 3_000, 6_000, 6_000]),
        ..Preparation::default()
    };
    // 900 by 1200 pixels kept: about 102 dpi for a page.
    assert_eq!(low(&checked(3000, 4000, Some(tight))), Some(102));
}
