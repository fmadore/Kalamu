//! Pages that lie on their side (#607): said of photographs, of a document of images and of a
//! PDF, by their numbers, until the researcher turns them; and how many pages are looked at.

use image::GrayImage;
use image::imageops::{rotate90, rotate270};
use kalamu_core::{DerivedFrom, InputWarning, Preparation, StopSignal, WarningKind};
use kalamu_media::Lines;

use super::ordered::{Pages, pages};
use super::*;
use crate::PageChange;
use crate::sides::spread;

/// A part of the sample page, large enough to hold its lines of print.
fn print() -> GrayImage {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/bulletin-page.jpg");
    let page = image::open(sample)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_luma8();
    image::imageops::crop_imm(&page, 150, 300, 800, 900).to_image()
}

/// The pages said to lie on their side, and how many were looked at when not all were.
fn sideways(warnings: &[InputWarning], source: &SourceFile) -> Option<(Vec<u32>, Option<u32>)> {
    warnings.iter().find_map(|warning| match &warning.kind {
        WarningKind::Sideways { pages, looked_at } if warning.source_id == source.id => {
            Some((pages.clone(), *looked_at))
        }
        _ => None,
    })
}

fn turned(turns: u8) -> Preparation {
    Preparation {
        turns,
        ..Preparation::default()
    }
}

impl Pages {
    fn added(&self, name: &str, bytes: &[u8]) -> SourceFile {
        let path = self.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
        let inspected = self.engine.inspect(&[path]).remove(0);
        inspected.unwrap_or_else(|e| panic!("{e}")).0
    }

    fn picture(&self, name: &str, page: &GrayImage) -> SourceFile {
        let mut out = std::io::Cursor::new(Vec::new());
        page.write_to(&mut out, image::ImageFormat::Png)
            .unwrap_or_else(|e| panic!("{e}"));
        self.added(name, out.get_ref())
    }

    fn on_its_side(&self, source: &SourceFile) -> Option<(Vec<u32>, Option<u32>)> {
        let found = self
            .engine
            .check_sides(std::slice::from_ref(source), &StopSignal::default())
            .unwrap_or_else(|e| panic!("{e}"));
        sideways(&found, source)
    }

    /// What is said of `source` once its pages are prepared so.
    fn prepared(&self, source: &SourceFile, changes: &[(u32, Preparation)]) -> Vec<InputWarning> {
        let changes: Vec<PageChange> = changes
            .iter()
            .map(|&(page, preparation)| PageChange { page, preparation })
            .collect();
        self.engine
            .save_preparations(source, &changes)
            .and_then(|_| self.engine.source_warnings(source.clone()))
            .unwrap_or_else(|e| panic!("{e}"))
    }
}

#[tokio::test]
async fn a_photograph_on_its_side_is_said_so_until_it_is_turned() {
    let p = pages();
    let page = print();
    let stands = p.picture("IMG_1.png", &page);
    let lies = p.picture("IMG_2.png", &rotate90(&page));
    let report = p
        .engine
        .check_photos(&[stands.clone(), lies.clone()], &StopSignal::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(sideways(&report.warnings, &stands), None);
    assert_eq!(sideways(&report.warnings, &lies), Some((vec![1], None)));

    // Turned a quarter, either way, its lines run across; half a turn leaves it on its side.
    for (turns, still) in [(1, false), (3, false), (2, true), (0, true)] {
        let now = p.prepared(&lies, &[(1, turned(turns))]);
        assert_eq!(sideways(&now, &lies).is_some(), still, "{turns}");
    }
    // The page that stands, turned by mistake.
    assert_eq!(
        sideways(&p.prepared(&stands, &[(1, turned(1))]), &stands),
        Some((vec![1], None))
    );
}

#[tokio::test]
async fn the_pages_of_a_document_and_of_a_pdf_are_said_by_their_numbers() {
    let p = pages();
    let page = print();
    let pictures = [
        p.picture("f. 1.png", &page),
        p.picture("f. 2.png", &rotate90(&page)),
        p.picture("f. 3.png", &rotate270(&page)),
    ];
    let book = p
        .engine
        .image_document("Boîte 12", &pictures)
        .unwrap_or_else(|e| panic!("{e}"))
        .source;
    assert_eq!(p.on_its_side(&book), Some((vec![2, 3], None)));
    let now = p.prepared(&book, &[(2, turned(3)), (1, turned(1))]);
    assert_eq!(sideways(&now, &book), Some((vec![1, 3], None)));

    let pdf = kalamu_media::scanned_pdf(&[(page.clone(), 0), (rotate90(&page), 0)]);
    let pdf = p.added("volume.pdf", &pdf);
    assert_eq!(p.on_its_side(&pdf), Some((vec![2], None)));
    // Asked again, its pages are not drawn again: the file is no longer there to be read.
    std::fs::remove_file(&pdf.path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p.on_its_side(&pdf), Some((vec![2], None)));

    // An item's pages were seen in the volume it comes from.
    let item = SourceFile {
        derived_from: Some(DerivedFrom {
            snapshot_id: "s".into(),
            job_id: JobId::new(),
            setup_id: SetupId::new(),
            source_id: pdf.id,
            original_path: pdf.path.clone(),
            unit: None,
            timed: false,
            pseudonymised: false,
            made_with: None,
            upstream_sha256: None,
            made_from: None,
            placed: false,
            has_pages: false,
        }),
        ..pdf
    };
    assert_eq!(p.on_its_side(&item), None);
}

#[tokio::test]
async fn what_was_looked_at_is_said_when_it_was_not_every_page() {
    let p = pages();
    let pdf = p.added(
        "long.pdf",
        &kalamu_media::sample_pdf(&[(595.0, 842.0); 9], false),
    );
    let seen = [(2, Lines::Across), (5, Lines::Down), (8, Lines::Unsure)];
    p.engine.facts.keep_lines(
        seen.into_iter()
            .map(|(number, lines)| ((pdf.sha256.clone(), number), lines)),
    );
    let found = p.engine.sideways(&pdf).map(|warning| vec![warning]);
    assert_eq!(
        found.and_then(|found| sideways(&found, &pdf)),
        Some((vec![5], Some(3)))
    );
}

#[test]
fn every_page_is_looked_at_or_some_spread_through_each_file() {
    let looked_at = |counts: &[u32], most| -> Vec<usize> {
        let pages = spread(counts, most);
        for (pages, &count) in pages.iter().zip(counts) {
            assert!(pages.iter().all(|page| (1..=count).contains(page)));
        }
        pages.iter().map(Vec::len).collect()
    };
    assert_eq!(spread(&[3, 1], 600), [vec![1, 2, 3], vec![1]]);
    assert_eq!(looked_at(&[], 600), [0; 0]);
    assert_eq!(looked_at(&[600], 600), [600]);
    // A thick volume among letters: what the letters leave.
    assert_eq!(looked_at(&[2, 2, 1_000], 100), [2, 2, 96]);
    assert_eq!(looked_at(&[300, 300, 300], 600), [200, 200, 200]);
    // Spread through the volume, its cover left out.
    assert_eq!(spread(&[100], 4), [[14, 39, 63, 88]]);
    // More files than pages to look at: one page of some files, all through the list.
    let many = looked_at(&[7; 10], 4);
    assert_eq!(many, [0, 0, 1, 0, 1, 0, 0, 1, 0, 1]);
}
