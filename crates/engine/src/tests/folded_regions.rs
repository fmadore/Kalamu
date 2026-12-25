//! Regions on the halves of a page split at a fold of its own (*Two pages side by side* under
//! *Turn or crop…*): drawn, put back, exported and read again as on a spread's half, although its
//! file's spreads are not split.

use image::{DynamicImage, GrayImage, ImageFormat, Luma};
use kalamu_core::{
    PageHalf, PageRegions, Preparation, ProposalStatus, ReadingTarget, RegionAsk, RegionDraft,
};

use super::drawn_export::written;
use super::drawn_regions::{code, draft, ok};
use super::ordered::{Pages, pages};
use super::prepared::scan;
use super::*;

/// A photograph of an open book, 1,000 pixels by 500: its left page black and its right one
/// white, meeting at 40% of the width.
fn open_book(p: &Pages, name: &str) -> SourceFile {
    let photo = GrayImage::from_fn(1_000, 500, |x, _| Luma([if x < 400 { 0 } else { 255 }]));
    let path = p.dir.path().join(name);
    DynamicImage::ImageLuma8(photo)
        .save_with_format(&path, ImageFormat::Png)
        .unwrap_or_else(|e| panic!("{e}"));
    kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
}

/// A document of two photographs that was read: page 1 as it is, page 2 an open book split where
/// its pages meet.
async fn read_book(p: &Pages) -> (Job, SourceFile) {
    let photos = [
        p.images(&["1-cover.png"]).remove(0),
        open_book(p, "2-book.png"),
    ];
    let document = ok(p.engine.image_document("Register", &photos)).source;
    assert!(!document.split_spreads);
    let fold = Preparation {
        fold: Some(4_000),
        ..Preparation::default()
    };
    ok(p.engine.save_preparation(&document, 2, fold));
    let job = p.job(document);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    let source = job.sources[0].clone();
    (job, source)
}

fn ids(regions: &PageRegions) -> Vec<&str> {
    regions.drawn.iter().map(|r| r.id.as_str()).collect()
}

#[tokio::test]
async fn a_region_is_drawn_put_back_and_exported_on_each_half() {
    let p = pages();
    let (job, source) = read_book(&p).await;
    let setup = job.setups[0].id;
    let on = |half| RegionDraft {
        half: Some(half),
        ..draft(&job, &source, 2, None)
    };
    let left = ok(p.engine.save_region(on(PageHalf::Left)));
    let right = ok(p.engine.save_region(on(PageHalf::Right)));

    // Each on its own half, in the review of a text and in one with no text piece.
    for (index, half, id) in [
        (1, PageHalf::Left, &left.id),
        (2, PageHalf::Right, &right.id),
    ] {
        let text = ok(p.engine.page_regions(job.id, source.id, setup, index));
        assert_eq!(ids(&text), [id.as_str()]);
        let other = ok(p.engine.drawn_regions(job.id, source.id, 2, Some(half)));
        assert_eq!(ids(&other), [id.as_str()]);
    }

    // Removed, and put back by Undo.
    let removed = ok(p.engine.remove_region(&right.id));
    assert_eq!(ok(p.engine.restore_region(removed)), right);

    // On the photograph, each lies on its own side of the fold.
    let doc = ok(p.engine.export_document(&job, setup, source.id));
    let alto = written(ExportFormat::Alto, &doc);
    for (id, at) in [
        (&left.id, r#"HPOS="240" VPOS="25" WIDTH="120" HEIGHT="50""#),
        (&right.id, r#"HPOS="760" VPOS="25" WIDTH="180" HEIGHT="50""#),
    ] {
        let block = alto
            .lines()
            .find(|l| l.contains(&format!("researcher_{id}")))
            .unwrap_or_else(|| panic!("no region {id} in {alto}"));
        assert!(block.contains(at), "{block}");
    }
}

#[tokio::test]
async fn a_region_is_read_again_from_its_own_half() {
    let p = pages();
    let (job, source) = read_book(&p).await;
    for (half, width, shade) in [(PageHalf::Left, 200, 0), (PageHalf::Right, 300, 255)] {
        // The middle of the half: a quarter of it.
        let drawn = ok(p.engine.save_region(RegionDraft {
            half: Some(half),
            x: 0.25,
            y: 0.25,
            width: 0.5,
            height: 0.5,
            ..draft(&job, &source, 2, None)
        }));
        let ask = RegionAsk {
            id: format!("read-{half:?}"),
            job_id: job.id,
            source_id: source.id,
            page: 2,
            half: Some(half),
            x: drawn.x,
            y: drawn.y,
            width: drawn.width,
            height: drawn.height,
            region_id: drawn.id,
            target: ReadingTarget::Region,
            provider: ProviderId::new("eye"),
            model: "eye-1".into(),
            preset_id: None,
        };
        ok(p.engine.region_reading_estimate(&ask).await);
        let reading = ok(p.engine.ask_region_reading(ask).await);
        assert_eq!(reading.status, ProposalStatus::Answered);
        let sent = p.eye.last.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let sent = image::load_from_memory(&sent)
            .unwrap_or_else(|e| panic!("{e}"))
            .into_luma8();
        assert_eq!(sent.dimensions(), (width, 250));
        assert!(sent.pixels().all(|pixel| pixel.0 == [shade]), "{half:?}");
    }
}

/// A half only where the page may be read as two: at its own fold, or, on a page the researcher
/// did not prepare, where its file's spreads are split.
#[tokio::test]
async fn a_half_is_refused_on_a_page_read_whole() {
    let p = pages();
    let on = |source: &SourceFile, page| {
        let job = p.job(source.clone());
        [None, Some(PageHalf::Left), Some(PageHalf::Right)].map(|half| {
            p.engine
                .save_region(RegionDraft {
                    half,
                    ..draft(&job, source, page, None)
                })
                .map(|region| assert_eq!(region.half, half))
        })
    };
    let read_whole = |source: &SourceFile, page| {
        let [whole, left, right] = on(source, page);
        ok(whole);
        assert_eq!([code(left), code(right)], ["region.no_page"; 2]);
    };
    let read_as_two = |source: &SourceFile, page| on(source, page).map(ok);

    // The other page of a document with one page split at its own fold.
    let (_, document) = read_book(&p).await;
    read_whole(&document, 1);
    read_as_two(&document, 2);

    // The same photograph in a file whose spreads are split: two pages as photographed, one page
    // once the researcher keeps it whole, or turns it without giving a fold.
    let mut spread = open_book(&p, "spread.png");
    spread.split_spreads = true;
    ok(p.engine
        .save_preparation(&spread, 1, Preparation::default()));
    read_as_two(&spread, 1);
    for one_page in [
        Preparation {
            keep_whole: true,
            ..Preparation::default()
        },
        Preparation {
            turns: 2,
            ..Preparation::default()
        },
    ] {
        ok(p.engine.save_preparation(&spread, 1, one_page));
        read_whole(&spread, 1);
    }

    // Turned upright by its file's own mark alone, a page is still split as its file's are.
    let mut marked = scan(&p, "marked.tif", &[(300, 200, 6)]);
    assert!(marked.prepared[0].by_file);
    marked.split_spreads = true;
    read_as_two(&marked, 1);
}
