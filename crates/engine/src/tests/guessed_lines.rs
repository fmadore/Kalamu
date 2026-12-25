//! The lines guessed within a block placed whole (Mistral OCR), on a photograph turned, cropped or
//! split before it was read (#53): guessed on the page as it was read, where its text runs, and
//! the same in the review as in ALTO and PAGE XML, which write them on the photograph.

use image::{GrayImage, Luma};
use kalamu_core::{AdjustedRegion, PageHalf, PieceRef, Preparation, RegionDraft, TextRegion};

use super::drawn_export::written;
use super::drawn_regions::{draft, ok};
use super::ordered::{Pages, pages};
use super::prepared::scan;
use super::*;

/// The photograph as taken, in pixels: wide.
const PHOTO: (u32, u32) = (1_200, 800);

fn photograph(p: &Pages) -> SourceFile {
    let path = p.dir.path().join("photo.png");
    GrayImage::from_pixel(PHOTO.0, PHOTO.1, Luma([200]))
        .save(&path)
        .unwrap_or_else(|e| panic!("{e}"));
    kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
}

/// A paragraph of 128 words written on one line, placed as one block.
fn paragraph() -> TextRegion {
    let text = ["Le cercle de Kita a reçu les notables"; 16].join(" ");
    TextRegion::block(0.1, 0.1, 0.6, 0.5, text)
}

/// What each page or half of `source` was read as, in order.
fn read_as(p: &Pages, job: &Job) -> Vec<Option<PageHalf>> {
    let mut pieces = p.store.pieces(job.id).unwrap_or_default();
    pieces.sort_by_key(|s| s.index);
    pieces
        .into_iter()
        .map(|s| match s.piece {
            PieceRef::Page { half, .. } => half,
            other => panic!("not a page: {other:?}"),
        })
        .collect()
}

/// A box in pixels: left, top, width and height.
type Pixels = [f32; 4];

/// A box read on the page after `prep`, in pixels of the photograph.
fn on_photograph(prep: &Preparation, half: Option<PageHalf>, b: [f32; 4]) -> Pixels {
    let [x, y, w, h] = prep.onto_photograph(half, b);
    let (width, height) = (PHOTO.0 as f32, PHOTO.1 as f32);
    [x * width, y * height, w * width, h * height]
}

/// The number an attribute of `tag` holds.
fn number(tag: &str, name: &str) -> f32 {
    tag.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split_once('"'))
        .and_then(|(value, _)| value.parse().ok())
        .unwrap_or_else(|| panic!("no {name} in {tag}"))
}

/// The lines an ALTO file places, in its order.
fn alto_lines(alto: &str) -> Vec<Pixels> {
    alto.lines()
        .filter(|l| l.contains("<TextLine "))
        .map(|l| ["HPOS", "VPOS", "WIDTH", "HEIGHT"].map(|name| number(l, name)))
        .collect()
}

/// The lines a PAGE XML file places, in its order: each line's points are on the line below it.
fn page_xml_lines(xml: &str) -> Vec<Pixels> {
    let rows: Vec<&str> = xml.lines().collect();
    rows.windows(2)
        .filter(|two| two[0].contains("<TextLine "))
        .map(|two| {
            let points: Vec<f32> = two[1]
                .split(['"', ' ', ','])
                .filter_map(|n| n.parse().ok())
                .collect();
            let [x0, y0, _, _, x1, y1, ..] = points[..] else {
                panic!("no points in {}", two[1]);
            };
            [x0, y0, x1 - x0, y1 - y0]
        })
        .collect()
}

/// Whether two lists of boxes are the same to the pixel a format rounds each edge to.
fn same(a: &[Pixels], b: &[Pixels]) -> bool {
    let near = |(a, b): (&Pixels, &Pixels)| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 1.5);
    a.len() == b.len() && a.iter().zip(b).all(near)
}

/// Reads `source` and checks its guessed lines: on each page or half, those its block holds at
/// the size it was read (`sizes`, in pixels), in the review and, put back on the photograph, in
/// the files; and all but one still there once the researcher gives that one a box.
async fn lines_follow_the_page(p: &Pages, source: &SourceFile, sizes: &[(f32, f32)]) {
    let job = p.job(source.clone());
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    let setup = job.setups[0].id;
    let source = &job.sources[0];
    let prep = source.preparation(1).copied().unwrap_or_default();
    let halves = read_as(p, &job);
    assert_eq!(halves.len(), sizes.len());
    let sent = p.eye.last.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let sent = image::load_from_memory(&sent).unwrap_or_else(|e| panic!("{e}"));
    let sent = (sent.width() as f32, sent.height() as f32);
    assert!(sizes.contains(&sent), "sent at {sent:?}, not {sizes:?}");

    let mut on_photo: Vec<Pixels> = Vec::new();
    for (index, (half, (width, height))) in halves.iter().zip(sizes).enumerate() {
        let shown = ok(p
            .engine
            .page_regions(job.id, source.id, setup, index as u32));
        let expected = paragraph().estimated_lines(height / width);
        let texts: Vec<&str> = shown.lines.iter().map(|l| l.text.as_str()).collect();
        let expected: Vec<String> = expected.iter().map(|l| l.text()).collect();
        assert_eq!(texts, expected, "page {index}, read at {width} by {height}");
        on_photo.extend(
            shown
                .lines
                .iter()
                .map(|l| on_photograph(&prep, *half, [l.x, l.y, l.width, l.height])),
        );
    }
    let files = || {
        let doc = ok(p.engine.export_document(&job, setup, source.id));
        [
            alto_lines(&written(ExportFormat::Alto, &doc)),
            page_xml_lines(&written(ExportFormat::PageXml, &doc)),
        ]
    };
    for lines in files() {
        assert!(same(&lines, &on_photo), "{lines:?}\n{on_photo:?}");
    }

    // The first page's second line given a box: the others stay.
    let result = ok(p.engine.page_regions(job.id, source.id, setup, 0)).result;
    let adjusts = AdjustedRegion {
        result: result.unwrap_or_default(),
        region: "r1_l2".into(),
    };
    ok(p.engine.save_region(RegionDraft {
        half: halves[0],
        text: String::new(),
        ..draft(&job, source, 1, Some(adjusts))
    }));
    for mut lines in files() {
        let mut others = on_photo.clone();
        assert!(!same(&lines, &others), "the box is written");
        lines.remove(1);
        others.remove(1);
        assert!(same(&lines, &others), "{lines:?}\n{others:?}");
    }
}

#[tokio::test]
async fn a_block_s_lines_are_guessed_on_the_page_as_it_was_read() {
    let turned = |turns| Preparation {
        turns,
        ..Preparation::default()
    };
    let cases: [(Preparation, &[(f32, f32)]); 7] = [
        (Preparation::default(), &[(1_200.0, 800.0)]),
        (turned(1), &[(800.0, 1_200.0)]),
        (turned(2), &[(1_200.0, 800.0)]),
        (turned(3), &[(800.0, 1_200.0)]),
        // Its left half kept.
        (
            Preparation {
                crop: Some([0, 0, 5_000, 10_000]),
                ..Preparation::default()
            },
            &[(600.0, 800.0)],
        ),
        // Split at 30% of its width.
        (
            Preparation {
                fold: Some(3_000),
                ..Preparation::default()
            },
            &[(360.0, 800.0), (840.0, 800.0)],
        ),
        // All three: 800 by 1,200 once turned, its middle 640 kept, and split at 40% of that.
        (
            Preparation {
                turns: 3,
                crop: Some([1_000, 0, 9_000, 10_000]),
                fold: Some(4_000),
                keep_whole: false,
            },
            &[(256.0, 1_200.0), (384.0, 1_200.0)],
        ),
    ];
    for (preparation, sizes) in cases {
        let p = pages();
        *p.eye.block.lock().unwrap_or_else(|e| e.into_inner()) = Some(paragraph());
        let photo = photograph(&p);
        ok(p.engine.save_preparation(&photo, 1, preparation));
        lines_follow_the_page(&p, &photo, sizes).await;
        // The same photograph as the page of a document of images.
        let album = ok(p.engine.image_document("Album", &[photo])).source;
        assert!(album.is_page_set());
        lines_follow_the_page(&p, &album, sizes).await;
    }
}

/// The text of a region the researcher drew on a page read turned runs as the page's does, in
/// the files.
#[tokio::test]
async fn a_drawn_region_s_lines_run_as_its_text_does() {
    let p = pages();
    let photo = photograph(&p);
    let turned = Preparation {
        turns: 1,
        ..Preparation::default()
    };
    ok(p.engine.save_preparation(&photo, 1, turned));
    let job = p.job(photo);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    let source = &job.sources[0];
    let block = paragraph();
    ok(p.engine.save_region(RegionDraft {
        x: block.x,
        y: block.y,
        width: block.width,
        height: block.height,
        text: block.text.clone(),
        ..draft(&job, source, 1, None)
    }));
    let expected: Vec<Pixels> = block
        .estimated_lines(1_200.0 / 800.0)
        .iter()
        .map(|l| on_photograph(&turned, None, [l.x, l.y, l.width, l.height]))
        .collect();
    let doc = ok(p.engine.export_document(&job, job.setups[0].id, source.id));
    for lines in [
        alto_lines(&written(ExportFormat::Alto, &doc)),
        page_xml_lines(&written(ExportFormat::PageXml, &doc)),
    ] {
        assert!(same(&lines, &expected), "{lines:?}\n{expected:?}");
    }
}

/// A TIFF its scanner marked as lying on a side, stored wide: read upright, its lines written on
/// the page as its file stores it.
#[tokio::test]
async fn a_marked_scan_s_lines_run_as_its_text_does() {
    let p = pages();
    *p.eye.block.lock().unwrap_or_else(|e| e.into_inner()) = Some(paragraph());
    let marked = scan(&p, "marked.tif", &[(PHOTO.1, PHOTO.0, 6)]);
    assert!(marked.prepared[0].by_file);
    lines_follow_the_page(&p, &marked, &[(800.0, 1_200.0)]).await;
}

/// Two jobs may read one photograph prepared in two ways: each job's lines follow its own page,
/// whichever was shown before.
#[tokio::test]
async fn each_job_s_lines_follow_its_own_page() {
    let p = pages();
    *p.eye.block.lock().unwrap_or_else(|e| e.into_inner()) = Some(paragraph());
    let photo = photograph(&p);
    let as_taken = p.job(photo.clone());
    ok(p.engine.save_preparation(
        &photo,
        1,
        Preparation {
            turns: 1,
            ..Preparation::default()
        },
    ));
    let turned = p.job(photo.clone());
    assert_eq!(as_taken.sources[0].id, turned.sources[0].id);
    for job in [&as_taken, &turned] {
        assert_eq!(p.run(job.id).await, JobStatus::Completed);
    }
    let lines = |job: &Job| {
        ok(p.engine.page_regions(job.id, photo.id, job.setups[0].id, 0))
            .lines
            .len()
    };
    let expected = |aspect| paragraph().estimated_lines(aspect).len();
    let (wide, tall) = (expected(800.0 / 1_200.0), expected(1_200.0 / 800.0));
    assert!(wide < tall, "{wide} {tall}");
    for (job, count) in [(&as_taken, wide), (&turned, tall), (&as_taken, wide)] {
        assert_eq!(lines(job), count);
    }
}
