//! A photograph's preparation (#53): turned, cropped and split where the researcher said, the
//! file only read, and every place on what is read found again on the photograph.

use std::io::Cursor;

use image::{DynamicImage, GenericImageView, ImageFormat, Rgb, RgbImage};
use kalamu_core::prepared::onto_photograph;
use kalamu_core::{
    PageFile, PageHalf, PageSample, PieceRef, Preparation, PreparedPage, WarningKind,
};

use super::oriented_png;
use crate::image_source::fold_at;
use crate::{ImageSource, MediaError, OpenSource, inspect, sample_tiff, turns_by_file};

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
        by_file: false,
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

/// Whether the black square of a page of [`sample_tiff`] is in its top-left corner: only there.
fn stands_upright(img: &DynamicImage) -> bool {
    let grey = img.to_luma8();
    let (w, h) = grey.dimensions();
    let dark = |x: u32, y: u32| grey.get_pixel(x, y).0[0] < 64;
    dark(2, 2) && !dark(w - 3, 2) && !dark(2, h - 3) && !dark(w - 3, h - 3)
}

/// The turns the pages of `file` ask for, as a job keeps them.
fn asked_by(file: &PageFile) -> Vec<PreparedPage> {
    let turns = turns_by_file(file).unwrap_or_else(|e| panic!("{e}"));
    (1..)
        .zip(turns)
        .filter(|(_, turns)| *turns != 0)
        .map(|(frame, turns)| PreparedPage {
            sha256: file.sha256.clone(),
            frame,
            preparation: Preparation {
                turns,
                ..Preparation::default()
            },
            by_file: true,
        })
        .collect()
}

/// A scanner stores a page as it lay on the glass and marks how to turn it. Each page of a TIFF
/// has a mark of its own; one that is no turn, or says nothing, is left as it is stored.
#[test]
fn a_tiff_s_pages_are_turned_as_its_scanner_marked_them_when_the_job_says_so()
-> Result<(), MediaError> {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("scan.tif");
    // As stored: upright, on its left side, upside down, on its right side, mirrored, unknown.
    let marks = [1, 6, 3, 8, 2, 99];
    let pages: Vec<(u32, u32, u16)> = marks.iter().map(|&mark| (90, 120, mark)).collect();
    std::fs::write(&path, sample_tiff(&pages)).unwrap_or_else(|e| panic!("{e}"));
    let source = inspect(&path, None)?;
    let file = PageFile::of(&source).unwrap_or_else(|| panic!("an image"));
    assert_eq!(turns_by_file(&file)?, [0, 1, 2, 3, 0, 0]);

    // A job made before Kalamu looked at the marks goes on reading the pages as stored.
    let stored = ImageSource::open(&path)?;
    assert_eq!(stored.display_size(2), Some((120, 90)));
    assert!(!stands_upright(&stored.upright(2, None)?));

    let turned = ImageSource::open(&path)?.prepared_by(&asked_by(&file), &source.sha256);
    for page in 1..=6 {
        assert_eq!(turned.display_size(page), Some((90, 120)), "page {page}");
        assert_eq!(
            turned.read_sizes(page),
            Some(vec![(90, 120)]),
            "page {page}"
        );
        for img in [turned.upright(page, None)?, turned.photographed(page)?] {
            assert_eq!(img.dimensions(), (90, 120), "page {page}");
            assert!(stands_upright(&img), "page {page}");
        }
    }

    // A file that is not what was added says nothing of the one that was.
    std::fs::write(&path, sample_tiff(&pages[..1])).unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        turns_by_file(&file),
        Err(MediaError::PageChanged(_))
    ));
    Ok(())
}

/// An open book scanned on its side: turned upright, it is one wide picture of two pages, warned
/// about and split in the middle as any other, where a page the researcher prepared is split
/// only where they said.
#[test]
fn a_spread_turned_by_its_file_is_split_as_any_other() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("book.tif");
    // The first an open book, the second a single page, both stored on a side.
    std::fs::write(&path, sample_tiff(&[(300, 200, 6), (200, 300, 6)]))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut source = inspect(&path, None)?;
    let file = PageFile::of(&source).unwrap_or_else(|| panic!("an image"));
    let split = |source: &kalamu_core::SourceFile| -> Result<_, MediaError> {
        let open = OpenSource::open(source, None)?;
        let spreads = open
            .warnings(source.id)
            .into_iter()
            .find_map(|w| match w.kind {
                WarningKind::DoublePageSpread { pages } => Some(pages),
                _ => None,
            });
        Ok((spreads, open.pieces(true, PageSample::All, 1)))
    };
    let half = |number, half| PieceRef::Page {
        number,
        half: Some(half),
    };

    // As stored, the single page is the wide one.
    let (left, right) = (PageHalf::Left, PageHalf::Right);
    let (spreads, pieces) = split(&source)?;
    assert_eq!(spreads, Some(vec![2]));
    assert_eq!(pieces, [PieceRef::page(1), half(2, left), half(2, right)]);

    source.prepared = asked_by(&file);
    let (spreads, pieces) = split(&source)?;
    assert_eq!(spreads, Some(vec![1]));
    assert_eq!(pieces, [half(1, left), half(1, right), PieceRef::page(2)]);
    let image = ImageSource::open(&path)?.prepared_by(&source.prepared, &source.sha256);
    let halves = [
        image.upright(1, Some(left))?,
        image.upright(1, Some(right))?,
    ];
    assert_eq!(halves[0].dimensions(), (150, 200));
    assert_eq!(halves[1].dimensions(), (150, 200));
    assert!(stands_upright(&halves[0]), "the book's own top left");

    // The same turn asked by the researcher: read as one page unless they say where it folds.
    source.prepared[0].by_file = false;
    assert_eq!(split(&source)?.1, [PieceRef::page(1), PieceRef::page(2)]);
    Ok(())
}

/// Whether a page would be a double one is asked of it as it would be turned and cropped, not as
/// it is (#607).
#[test]
fn a_page_is_asked_whether_it_would_be_a_double_one() -> Result<(), MediaError> {
    let prep = |turns, crop| Preparation {
        turns,
        crop,
        ..Preparation::default()
    };
    let sideways = png_of(marked(200, 300, (0, 0), 1));
    let photo = ImageSource::from_bytes(sideways, "png")?;
    let photo = OpenSource::Image(photo.prepared_by(&one(prep(2, None)), "photo"));
    let half = Some([0, 0, 5_000, 10_000]);
    for (asked, double) in [
        (prep(0, None), false),
        (prep(1, None), true),
        (prep(1, half), false),
        (prep(0, Some([0, 0, 10_000, 5_000])), true),
    ] {
        assert_eq!(photo.is_spread_once(1, &asked), Some(double), "{asked:?}");
    }
    assert_eq!(
        photo.is_spread_once(2, &prep(1, None)),
        None,
        "no such page"
    );
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("spread.pdf");
    let _ = std::fs::write(&path, crate::sample_pdf(&[(1_190.0, 842.0)], false));
    let pdf = OpenSource::open(&inspect(&path, None)?, None)?;
    assert_eq!(
        pdf.is_spread_once(1, &prep(0, None)),
        None,
        "nothing turns it"
    );
    Ok(())
}
