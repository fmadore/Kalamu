//! Which way a page's lines run: on the two sample pages, upright and turned every way, on
//! pages drawn here that could be taken for one on its side, and through the files that hold
//! them, a photograph, a TIFF and a PDF. What the threshold was settled on, 980 pages from
//! public collections, is told in the decision of 28 December 2026.

use image::imageops::{rotate90, rotate180, rotate270};
use image::{GrayImage, Luma};
use kalamu_core::PageFile;

use super::super::lines::{direction, lines};
use super::*;

fn seen(page: &GrayImage) -> Lines {
    lines(&to_grey(page))
}

#[test]
fn a_page_on_its_side_is_told_from_one_that_stands() {
    for page in [printed(), handwritten()].map(to_image) {
        assert_eq!(seen(&page), Lines::Across);
        assert_eq!(seen(&rotate90(&page)), Lines::Down);
        assert_eq!(seen(&rotate270(&page)), Lines::Down);
        // Upside down, its lines run across all the same: that is not told.
        assert_eq!(seen(&rotate180(&page)), Lines::Across);
    }
}

/// About: a page turned is cut into squares at other places.
#[test]
fn a_quarter_turn_changes_little_but_the_sign() {
    let page = to_image(printed());
    let (stands, lies) = (
        direction(&to_grey(&page)),
        direction(&to_grey(&rotate90(&page))),
    );
    assert!((stands + lies).abs() < 0.2, "{stands} then {lies}");
}

/// A page `w` × `h` with what `ink` says is written.
fn drawn(w: u32, h: u32, ink: impl Fn(u32, u32) -> bool) -> GrayImage {
    GrayImage::from_fn(w, h, |x, y| Luma([if ink(x, y) { 40 } else { 225 }]))
}

/// The digits of a table of figures: columns 90 pixels apart, each a number of four digits set
/// one under the other every 24 pixels, some cells empty. Its columns stand out as much as its
/// lines do.
fn figures(ruled: bool) -> GrayImage {
    drawn(700, 900, |x, y| {
        let (column, line) = (x / 90, y / 24);
        let (across, down) = (x % 90, y % 24);
        let written = (column * 7 + line * 5) % 6 != 0
            && (20..68).contains(&across)
            && across % 12 < 7
            && (4..18).contains(&down)
            && (x / 12 + y / 5 + column * line) % 3 != 0;
        written || (ruled && (across == 0 || down == 0))
    })
}

#[test]
fn a_table_of_figures_that_stands_is_not_taken_for_one_on_its_side() {
    for page in [figures(false), figures(true)] {
        assert_ne!(seen(&page), Lines::Down, "{}", direction(&to_grey(&page)));
        assert_ne!(seen(&rotate90(&page)), Lines::Across);
    }
}

#[test]
fn what_holds_no_lines_of_writing_is_left_unsaid() {
    let blank = drawn(700, 900, |_, _| false);
    let black = drawn(700, 900, |_, _| true);
    // Ruled paper with nothing written on it, and a page too small to judge.
    let ruled = drawn(700, 900, |_, y| y % 30 < 2);
    let small = drawn(200, 240, |_, y| y % 20 < 8);
    for page in [blank, black, ruled, small] {
        assert_eq!(seen(&page), Lines::Unsure);
        assert_eq!(seen(&rotate90(&page)), Lines::Unsure);
    }
    assert_eq!(lines(&almost_empty()), Lines::Unsure);
}

#[test]
fn lines_turn_with_the_page() {
    use Lines::{Across, Down, Unsure};
    for (turns, across) in [(0, Across), (1, Down), (2, Across), (3, Down)] {
        assert_eq!(Across.turned(turns), across);
        assert_eq!(Unsure.turned(turns), Unsure);
    }
    assert_eq!(Down.turned(3), Across);
}

fn write(dir: &Path, name: &str, bytes: Vec<u8>) -> SourceFile {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    crate::inspect(&path, None).unwrap()
}

fn png(page: &GrayImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    page.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn the_pages_asked_of_each_file_are_looked_at_as_the_file_shows_them() {
    use Lines::{Across, Down, Unsure};
    let dir = tempfile::tempdir().unwrap();
    let page = to_image(printed());
    let blank = drawn(600, 800, |_, _| false);
    let pdf = crate::scanned_pdf(&[
        (page.clone(), 0),
        (rotate90(&page), 0),
        // Lying on the glass, and said so in the file: shown upright.
        (rotate90(&page), 270),
        (blank, 0),
    ]);
    let scan = crate::scanned_tiff(page.clone(), 6);
    let mut marked = write(dir.path(), "scan.tif", scan.clone());
    let as_stored = marked.clone();
    // The engine hands a page its file marks with the turn the mark asks for.
    let turns = crate::turns_by_file(&PageFile::of(&marked).unwrap()).unwrap();
    marked.prepared = vec![kalamu_core::PreparedPage {
        sha256: marked.sha256.clone(),
        frame: 1,
        preparation: kalamu_core::Preparation {
            turns: turns[0],
            ..Default::default()
        },
        by_file: true,
    }];
    let photo = write(dir.path(), "photo.png", png(&rotate270(&page)));
    let book = SourceFile::image_document(
        "Boîte 12",
        vec![
            PageFile::of(&photo).unwrap(),
            PageFile::of(&as_stored).unwrap(),
        ],
    );
    let text = write(dir.path(), "notes.txt", b"Dakar".to_vec());
    let gone = SourceFile {
        path: dir.path().join("gone.pdf").display().to_string(),
        ..write(
            dir.path(),
            "gone.pdf",
            crate::sample_pdf(&[(595.0, 842.0)], true),
        )
    };
    std::fs::remove_file(&gone.path).unwrap();
    let asked = [
        (write(dir.path(), "volume.pdf", pdf), vec![4, 3, 2, 1]),
        (marked, vec![1]),
        (as_stored, vec![1]),
        (photo, vec![]),
        (book, vec![1, 2]),
        (text, vec![1]),
        (gone, vec![1]),
    ];
    let seen = check_lines(&asked, &StopSignal::default()).unwrap();
    assert_eq!(
        seen,
        [
            vec![Unsure, Across, Down, Across],
            vec![Across],
            vec![Down],
            vec![],
            vec![Down, Down],
            vec![Unsure],
            vec![Unsure],
        ]
    );

    let stop = StopSignal::default();
    stop.stop();
    assert!(matches!(
        check_lines(&asked, &stop),
        Err(MediaError::Stopped)
    ));
}
