//! A photograph's preparation (#53): kept for the next job, frozen into each job, and in the
//! cache key of the prepared page alone: an unchanged preparation costs nothing, a changed one
//! reads only its page again.

use kalamu_core::{PieceRef, Preparation, PreparedPage, Setup, StopSignal, WarningKind};

use crate::PageChange;

use super::ordered::pages;
use super::*;

/// The model's answers in a job's pieces, by index, as stored.
fn answers(p: &super::ordered::Pages, job: JobId) -> Vec<String> {
    let mut pieces = p.store.pieces(job).unwrap_or_default();
    pieces.sort_by_key(|s| s.index);
    pieces
        .iter()
        .map(|s| {
            p.store
                .finished_result(s)
                .ok()
                .flatten()
                .map(|r| r.output.text)
                .unwrap_or_default()
        })
        .collect()
}

fn calls(p: &super::ordered::Pages) -> usize {
    p.eye.calls.load(Ordering::SeqCst)
}

#[tokio::test]
async fn an_unchanged_preparation_costs_nothing_and_a_changed_one_reads_only_its_page() {
    let p = pages();
    let files = p.images(&["f1.png", "f2.png", "f3.png"]);
    let made = p
        .engine
        .image_document("Register", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(made.source.prepared.is_empty(), "nothing prepared yet");

    let first = p.job(made.source.clone());
    assert_eq!(p.run(first.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 3);
    let photographed = answers(&p, first.id);

    // Page 2 turned a quarter and cropped: kept for the next job, by its file.
    let turned = Preparation {
        turns: 1,
        crop: Some([0, 500, 10_000, 9_500]),
        fold: None,
        keep_whole: false,
    };
    let kept = p
        .engine
        .save_preparation(&made.source, 2, turned)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        kept,
        vec![PreparedPage {
            sha256: files[1].sha256.clone(),
            frame: 1,
            preparation: turned,
            by_file: false,
        }]
    );
    // The interface's copy is not trusted: the job reads the database.
    let mut sent = made.source.clone();
    sent.prepared.clear();
    let second = p.job(sent);
    assert_eq!(second.sources[0].prepared, kept, "frozen into the job");
    assert_eq!(p.run(second.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4, "only the prepared page is read again");
    let prepared = answers(&p, second.id);
    assert_eq!(prepared[0], photographed[0]);
    assert_ne!(prepared[1], photographed[1], "another picture was sent");
    assert_eq!(prepared[2], photographed[2]);

    // provenance.json says what was done to which page, and from which file.
    let base = format!("Register.{}", second.setups[0].label);
    let provenance: serde_json::Value =
        serde_json::from_str(&p.read(&format!("{base}.provenance.json")))
            .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(provenance["prepared"][0]["page"], 2);
    assert_eq!(provenance["prepared"][0]["file_name"], "f2.png");
    assert_eq!(provenance["prepared"][0]["preparation"]["turns"], 1);
    assert!(
        provenance["preprocessing"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == "prepared_pages")),
        "{provenance}"
    );

    // The same preparation again, in another job and another document: nothing is sent.
    let again = p.job(made.source.clone());
    assert_eq!(p.run(again.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4, "an unchanged preparation costs nothing");
    let alone = p.job(files[1].clone());
    assert_eq!(alone.sources[0].prepared, kept, "the photograph read alone");
    assert_eq!(p.run(alone.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4);

    // A fold of its own: the page becomes two, both new; the others are not read.
    let split = Preparation {
        fold: Some(4_000),
        ..turned
    };
    p.engine
        .save_preparation(&made.source, 2, split)
        .unwrap_or_else(|e| panic!("{e}"));
    let folded = p.job(made.source.clone());
    assert_eq!(p.run(folded.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 6, "the two halves of page 2");
    let pieces: Vec<PieceRef> = {
        let mut s = p.store.pieces(folded.id).unwrap_or_default();
        s.sort_by_key(|s| s.index);
        s.into_iter().map(|s| s.piece).collect()
    };
    assert_eq!(pieces.len(), 4);
    assert_eq!(
        pieces[1],
        PieceRef::Page {
            number: 2,
            half: Some(kalamu_core::PageHalf::Left)
        }
    );

    // The earlier job keeps the preparation it was made with.
    let stored = p.store.job(second.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(stored.sources[0].prepared[0].preparation, turned);

    // As photographed: forgotten, and the page's first answer found again in the cache.
    let none = p
        .engine
        .save_preparation(&made.source, 2, Preparation::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(none.is_empty());
    let back = p.job(made.source.clone());
    assert!(back.sources[0].prepared.is_empty());
    assert_eq!(p.run(back.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 6, "read as photographed before");
    assert_eq!(answers(&p, back.id), photographed);
}

#[tokio::test]
async fn a_page_is_shown_as_photographed_and_a_preparation_it_cannot_have_is_refused() {
    let p = pages();
    let files = p.images(&["g1.png"]);
    let view = p
        .engine
        .page_to_prepare(&files[0], 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((view.page.page, view.page.pages), (1, 1));
    assert_eq!(view.page.width, 700);
    assert_eq!(view.page.preparation, None);
    assert!(!view.page.split_as_photographed, "not split unless asked");
    assert_eq!(view.mime, "image/jpeg");

    let refused = p.engine.save_preparation(
        &files[0],
        1,
        Preparation {
            fold: Some(100),
            ..Preparation::default()
        },
    );
    assert!(
        matches!(refused, Err(EngineError::Preparation(_))),
        "{refused:?}"
    );
    assert!(p.engine.page_to_prepare(&files[0], 2).is_err(), "no page 2");

    let turned = Preparation {
        turns: 3,
        ..Preparation::default()
    };
    p.engine
        .save_preparation(&files[0], 1, turned)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = p
        .engine
        .page_to_prepare(&files[0], 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(view.page.preparation, Some(turned));
    // Inspected again, the photograph says it is prepared.
    let path = p.dir.path().join("g1.png");
    let inspected = p.engine.inspect(&[path]);
    let (source, _) = inspected[0].as_ref().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(source.prepared.len(), 1);
}

/// The 1.13.0-rc2 test pass (I4): an open book split at its fold, read beside a sideways page;
/// the sideways page's crop widened, then the job made again. Only that page is sent, whether
/// or not the book's spreads are marked split, which its own fold makes no matter.
#[tokio::test]
async fn a_photograph_left_alone_beside_one_changed_is_not_read_again() {
    let p = pages();
    let files = p.images(&["book.png", "side.png"]);
    let fold = Preparation {
        turns: 0,
        crop: None,
        fold: Some(4_800),
        keep_whole: false,
    };
    let crop = Preparation {
        turns: 1,
        crop: Some([1075, 1175, 9500, 9500]),
        fold: None,
        keep_whole: false,
    };
    for (file, prep) in [(&files[0], fold), (&files[1], crop)] {
        p.engine
            .save_preparation(file, 1, prep)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let job = |sources: Vec<SourceFile>| {
        p.engine
            .create_job(NewJob {
                name: "Two".into(),
                task: Task::TextExtraction,
                sources,
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("eye"),
                    model: "eye-1".into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let first = job(files.clone());
    assert_eq!(p.run(first.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 3, "the book's two halves and the sideways page");

    let wider = Preparation {
        crop: Some([159, 540, 9500, 9500]),
        ..crop
    };
    p.engine
        .save_preparation(&files[1], 1, wider)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut again = files.clone();
    again[0].split_spreads = true;
    let second = job(again);
    assert_eq!(p.run(second.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4, "only the page whose crop changed");
}

/// *Do the same for pages … to …* (#53): one preparation kept for a range of a document's pages
/// at once, the job then reading only those pages again, and what they had before given back
/// so *Undo* puts each page back as it was, its own preparation included.
#[tokio::test]
async fn a_range_of_pages_is_prepared_at_once_and_put_back_as_each_was() {
    let p = pages();
    let files = p.images(&["r1.png", "r2.png", "r3.png", "r4.png"]);
    let made = p
        .engine
        .image_document("Register", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let first = p.job(made.source.clone());
    assert_eq!(p.run(first.id).await, JobStatus::Completed);
    assert_eq!(calls(&p), 4);

    // Page 3 already had a preparation of its own.
    let own = Preparation {
        turns: 2,
        ..Preparation::default()
    };
    p.engine
        .save_preparation(&made.source, 3, own)
        .unwrap_or_else(|e| panic!("{e}"));

    let cropped = Preparation {
        turns: 1,
        crop: Some([500, 500, 9_500, 9_500]),
        fold: None,
        keep_whole: false,
    };
    let changes: Vec<PageChange> = (2..=4)
        .map(|page| PageChange {
            page,
            preparation: cropped,
        })
        .collect();
    let saved = p
        .engine
        .save_preparations(&made.source, &changes)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(saved.prepared.len(), 3, "pages 2 to 4");
    assert!(saved.prepared.iter().all(|k| k.preparation == cropped));
    assert_eq!(
        saved.before,
        vec![
            PageChange {
                page: 2,
                preparation: Preparation::default()
            },
            PageChange {
                page: 3,
                preparation: own
            },
            PageChange {
                page: 4,
                preparation: Preparation::default()
            },
        ]
    );

    let mut source = made.source.clone();
    source.prepared = saved.prepared.clone();
    let second = p.job(source);
    assert_eq!(p.run(second.id).await, JobStatus::Completed);
    assert_eq!(
        calls(&p),
        7,
        "pages 2 to 4 read again, page 1 from the cache"
    );

    // Undo: each page back as it was, page 3 with its own turn.
    let back = p
        .engine
        .save_preparations(&made.source, &saved.before)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        back.prepared,
        vec![PreparedPage {
            sha256: files[2].sha256.clone(),
            frame: 1,
            preparation: own,
            by_file: false,
        }]
    );
}

/// A change that cannot be kept refuses them all: no page is half prepared.
#[tokio::test]
async fn one_refused_change_keeps_none() {
    let p = pages();
    let files = p.images(&["s1.png", "s2.png"]);
    let made = p
        .engine
        .image_document("Two", &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let turned = Preparation {
        turns: 1,
        ..Preparation::default()
    };
    let refused = p.engine.save_preparations(
        &made.source,
        &[
            PageChange {
                page: 1,
                preparation: turned,
            },
            PageChange {
                page: 3,
                preparation: turned,
            },
        ],
    );
    assert!(refused.is_err(), "there is no page 3");
    let view = p
        .engine
        .page_to_prepare(&made.source, 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(view.page.preparation, None, "page 1 not kept either");
}

/// New job's checks follow the preparation (#53): a spread split at its fold is no longer
/// warned as a spread once kept, and the warning comes back when the page is put back as
/// photographed. The preparations are the database's, whatever the source sent says.
#[tokio::test]
async fn the_input_checks_follow_the_preparation_kept() {
    let p = pages();
    let path = p.dir.path().join("spread.png");
    image::DynamicImage::ImageRgb8(image::RgbImage::new(4800, 3200))
        .save(&path)
        .unwrap_or_else(|e| panic!("{e}"));
    let inspected = p.engine.inspect(&[&path]);
    let (source, warnings) = inspected[0].as_ref().unwrap_or_else(|e| panic!("{e}"));
    let spread = |w: &[kalamu_core::InputWarning]| {
        w.iter()
            .any(|w| matches!(w.kind, kalamu_core::WarningKind::DoublePageSpread { .. }))
    };
    assert!(spread(warnings), "{warnings:?}");

    let split = Preparation {
        fold: Some(5_000),
        ..Preparation::default()
    };
    p.engine
        .save_preparation(source, 1, split)
        .unwrap_or_else(|e| panic!("{e}"));
    let now = p
        .engine
        .source_warnings(source.clone())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!spread(&now), "{now:?}");

    p.engine
        .save_preparation(source, 1, Preparation::default())
        .unwrap_or_else(|e| panic!("{e}"));
    let back = p
        .engine
        .source_warnings(source.clone())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(spread(&back), "{back:?}");
}

/// A TIFF of `pages` in the folder, inspected as New job does: each page's size once upright and
/// how its scanner marked it.
pub(super) fn scan(p: &super::ordered::Pages, name: &str, pages: &[(u32, u32, u16)]) -> SourceFile {
    let path = p.dir.path().join(name);
    std::fs::write(&path, kalamu_media::sample_tiff(pages)).unwrap_or_else(|e| panic!("{e}"));
    let inspected = p.engine.inspect(&[path]).remove(0);
    inspected.unwrap_or_else(|e| panic!("{e}")).0
}

/// `job` as a version that did not look at the marks made it.
fn as_before(p: &super::ordered::Pages, job: &Job) -> Job {
    let mut sources = job.sources.clone();
    for source in &mut sources {
        source.prepared.clear();
    }
    let setups = job
        .setups
        .iter()
        .map(|s| Setup {
            id: SetupId::new(),
            ..s.clone()
        })
        .collect();
    p.engine
        .insert_job(
            "Before".into(),
            job.task,
            sources,
            setups,
            job.settings.clone(),
            job.output.clone(),
        )
        .unwrap_or_else(|e| panic!("{e}"))
}

/// A page its scanner marked as lying on a side is read upright without being asked, on its own
/// or in a document, and provenance says that the file asked for it.
#[tokio::test]
async fn a_tiff_marked_as_lying_on_a_side_is_read_upright() {
    let p = pages();
    let upright = scan(&p, "upright.tif", &[(90, 120, 1), (80, 120, 1)]);
    assert!(upright.prepared.is_empty());
    let first = p.job(upright);
    assert_eq!(p.run(first.id).await, JobStatus::Completed);
    let expected = answers(&p, first.id);
    assert_eq!(calls(&p), 2);

    // The same pages, the second stored on its side and marked so.
    let lying = scan(&p, "lying.tif", &[(90, 120, 1), (80, 120, 6)]);
    let turned = lying.prepared.clone();
    assert_eq!(turned.len(), 1);
    assert_eq!((turned[0].frame, turned[0].by_file), (2, true));
    assert_eq!(turned[0].preparation.turns, 1);
    // The interface's copy is not trusted: the job looks for itself.
    let mut sent = lying.clone();
    sent.prepared.clear();
    let second = p.job(sent);
    assert_eq!(second.sources[0].prepared, turned, "frozen into the job");
    assert_eq!(p.run(second.id).await, JobStatus::Completed);
    assert_eq!(answers(&p, second.id), expected, "the same pictures");

    let provenance: serde_json::Value =
        serde_json::from_str(&p.read("lying.provenance.json")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(provenance["prepared"][0]["page"], 2);
    assert_eq!(provenance["prepared"][0]["preparation"]["turns"], 1);
    assert_eq!(provenance["prepared"][0]["by_file"], true);
    assert_eq!(provenance["prepared"][1], serde_json::Value::Null);

    // As a page of a document of images, it is the same page: read upright, and not again.
    let read = calls(&p);
    let made = p
        .engine
        .image_document("Box 4", &[lying])
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(made.source.prepared, turned);
    let third = p.job(made.source);
    assert_eq!(p.run(third.id).await, JobStatus::Completed);
    assert_eq!(answers(&p, third.id), expected);
    assert_eq!(calls(&p), read, "nothing is paid again");
}

/// A job made before Kalamu looked at the marks keeps its pages as it read them, whatever is
/// left to read; made again, it reads the marked page upright and the others from the cache.
#[tokio::test]
async fn an_older_job_goes_on_reading_a_marked_page_as_it_is_stored() {
    let p = pages();
    let source = scan(&p, "old.tif", &[(90, 120, 1), (90, 120, 8)]);
    let made = p.job(source);
    let old = as_before(&p, &made);
    assert_eq!(p.run(old.id).await, JobStatus::Completed);
    let as_stored = answers(&p, old.id);
    assert_eq!(calls(&p), 2);
    assert_ne!(as_stored[0], as_stored[1], "the second is on its side");

    assert_eq!(p.run(made.id).await, JobStatus::Completed);
    let upright = answers(&p, made.id);
    assert_eq!(calls(&p), 3, "only the marked page is read again");
    assert_eq!(upright[0], as_stored[0]);
    assert_eq!(upright[1], upright[0], "both pages are the same, upright");
    assert_eq!(answers(&p, old.id), as_stored);
}

/// A marked page turned by hand before Kalamu looked at the marks was prepared as it is stored:
/// it is not turned twice, nor read again, and is shown as it is read.
#[tokio::test]
async fn a_marked_page_already_turned_by_hand_is_not_turned_twice() {
    let p = pages();
    let source = scan(&p, "hand.tif", &[(90, 120, 6)]);
    let by_hand = PreparedPage {
        sha256: source.sha256.clone(),
        frame: 1,
        preparation: Preparation {
            turns: 1,
            crop: Some([1_000, 1_000, 9_000, 9_000]),
            ..Preparation::default()
        },
        by_file: false,
    };
    p.store
        .put_page_preparation(&by_hand)
        .unwrap_or_else(|e| panic!("{e}"));
    let job = p.job(source.clone());
    assert_eq!(job.sources[0].prepared, vec![by_hand.clone()]);
    let view = p
        .engine
        .page_to_prepare(&source, 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((view.page.width, view.page.height), (90, 120), "upright");
    assert_eq!(
        view.page.preparation,
        Some(Preparation {
            turns: 0,
            ..by_hand.preparation
        }),
        "only the crop is left of what was done by hand"
    );
}

/// The researcher prepares a marked page as they see it, upright. What they do is kept, put back
/// by *Undo*, and forgotten by *As photographed*; and a mark that is wrong is turned back.
#[tokio::test]
async fn a_marked_page_is_prepared_as_it_is_seen() {
    let p = pages();
    let source = scan(&p, "seen.tif", &[(90, 120, 6)]);
    let seen = || {
        p.engine
            .page_to_prepare(&source, 1)
            .unwrap_or_else(|e| panic!("{e}"))
            .page
    };
    let keep = |preparation| {
        p.engine
            .save_preparations(
                &source,
                &[PageChange {
                    page: 1,
                    preparation,
                }],
            )
            .unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!((seen().width, seen().height), (90, 120));
    assert_eq!(seen().preparation, None, "nothing was done to it");

    let crop = Preparation {
        crop: Some([500, 0, 9_500, 10_000]),
        ..Preparation::default()
    };
    let cropped = keep(crop);
    assert_eq!(seen().preparation, Some(crop));
    assert_eq!(
        cropped.prepared[0].preparation.turns, 1,
        "turned, then cropped"
    );
    assert!(!cropped.prepared[0].by_file);
    // Undone: the file's own turn alone.
    let undone = p
        .engine
        .save_preparations(&source, &cropped.before)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(undone.prepared, source.prepared);
    assert_eq!(undone.before[0].preparation, crop);
    assert_eq!(seen().preparation, None);

    // The scanner's mark is wrong: turned back to how the page is stored, which is kept.
    let back = Preparation {
        turns: 3,
        ..Preparation::default()
    };
    let wrong = keep(back);
    assert_eq!(seen().preparation.map(|p| p.turns), Some(3));
    assert_eq!(wrong.prepared[0].preparation.turns, 0);
    let job = p.job(source.clone());
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    let before = as_before(&p, &job);
    assert_eq!(p.run(before.id).await, JobStatus::Completed);
    assert_eq!(answers(&p, job.id), answers(&p, before.id), "as stored");

    // *As photographed*: upright again, as the file says.
    let reset = keep(Preparation::default());
    assert_eq!(reset.prepared, source.prepared);
    assert_eq!(seen().preparation, None);
}

/// An open book scanned on its side, in a file whose double pages are split: shown wide with its
/// fold in the middle, counted as two pages by the estimate, and read as two.
#[tokio::test]
async fn a_marked_spread_is_split_and_counted_as_one() {
    let p = pages();
    let mut source = scan(&p, "book.tif", &[(300, 200, 6), (200, 300, 6)]);
    source.split_spreads = true;
    let view = |page| {
        p.engine
            .page_to_prepare(&source, page)
            .unwrap_or_else(|e| panic!("{e}"))
            .page
    };
    assert!(view(1).split_as_photographed && !view(2).split_as_photographed);
    let job = p.job(source.clone());
    let pieces: Vec<PieceRef> = {
        assert_eq!(p.run(job.id).await, JobStatus::Completed);
        let mut s = p.store.pieces(job.id).unwrap_or_default();
        s.sort_by_key(|s| s.index);
        s.into_iter().map(|s| s.piece).collect()
    };
    let half = |half| PieceRef::Page {
        number: 1,
        half: Some(half),
    };
    assert_eq!(
        pieces,
        [
            half(kalamu_core::PageHalf::Left),
            half(kalamu_core::PageHalf::Right),
            PieceRef::page(2)
        ]
    );
    // Its proportions, for the lines guessed in a block placed whole: those of what is read.
    let aspect = |piece: &PieceRef| p.engine.page_aspect(&job.sources[0], piece);
    assert_eq!(aspect(&pieces[0]), Some(200.0 / 150.0));
    assert_eq!(aspect(&pieces[2]), Some(300.0 / 200.0));
}

/// The same page photographed, then scanned on its side and marked so, is one page twice: the
/// photo check lays them over each other as their files say they lie, whatever the researcher
/// did to one of them since.
#[tokio::test]
async fn the_photo_check_sees_a_marked_page_upright() {
    let p = pages();
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/bulletin-page.jpg");
    let page = image::open(sample)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_luma8();
    let (width, height) = page.dimensions();
    assert!(width < height);
    let (photo, scan) = (
        p.dir.path().join("photo.png"),
        p.dir.path().join("scan.tif"),
    );
    page.save(&photo).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(&scan, kalamu_media::scanned_tiff(page, 6)).unwrap_or_else(|e| panic!("{e}"));
    let sources: Vec<SourceFile> = p
        .engine
        .inspect(&[photo, scan])
        .into_iter()
        .map(|read| read.unwrap_or_else(|e| panic!("{e}")).0)
        .collect();

    let same_page = |sources: &[SourceFile]| {
        let mut report = p
            .engine
            .check_photos(sources, &StopSignal::default())
            .unwrap_or_else(|e| panic!("{e}"));
        let same = report.warnings.remove(0);
        assert_eq!(same.source_id, sources[1].id);
        assert!(matches!(
            same.kind,
            WarningKind::SamePage { other, .. } if other == sources[0].id
        ));
        // Both are shown upright.
        assert_eq!(report.views.len(), 2);
        for view in report.views {
            let shown = image::load_from_memory(&view.page).unwrap_or_else(|e| panic!("{e}"));
            assert!(shown.width() < shown.height());
        }
        report.warnings
    };
    assert_eq!(same_page(&sources), []);

    let on_its_side = Preparation {
        turns: 1,
        ..Preparation::default()
    };
    let mut turned = sources.clone();
    turned[1].prepared = p
        .engine
        .save_preparation(&sources[1], 1, on_its_side)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(turned[1].prepared[0].preparation.turns, 2);
    // Turned on its side by hand, it is said to lie so.
    let lying = same_page(&turned);
    assert_eq!(lying.len(), 1);
    assert_eq!(lying[0].source_id, sources[1].id);
    assert!(matches!(lying[0].kind, WarningKind::Sideways { .. }));
}
