//! Every page of a source turned, and its double pages read as two, at once (#607): what the
//! command line asks of a job's files, and what the researcher did to a page stays.

use kalamu_core::{InputKind, Preparation, PreparationError, PreparedPage};
use kalamu_media::{MediaError, Unprepared};

use super::ordered::{Pages, pages};
use super::prepared::scan;
use super::*;
use crate::{EveryPage, PageChange};

/// A quarter clockwise.
const TURNED: EveryPage = EveryPage {
    turns: Some(1),
    split: false,
    fold: None,
};
const SPLIT: EveryPage = EveryPage {
    turns: None,
    split: true,
    fold: None,
};
const BOTH: EveryPage = EveryPage {
    turns: Some(1),
    ..SPLIT
};

fn prep(turns: u8, crop: Option<[u16; 4]>, fold: Option<u16>) -> Preparation {
    Preparation {
        turns,
        crop,
        fold,
        keep_whole: false,
    }
}

impl Pages {
    /// A blank photograph `w` × `h` in the folder, inspected as New job does.
    fn photo(&self, name: &str, (w, h): (u32, u32)) -> SourceFile {
        let path = self.dir.path().join(name);
        // Its size apart, each is a file of its own by a corner of its own colour.
        let mut img = image::RgbImage::new(w, h);
        let mark = name.bytes().fold(1u8, |a, b| a.wrapping_mul(31) ^ b);
        img.put_pixel(0, 0, image::Rgb([mark, 1, 2]));
        image::DynamicImage::ImageRgb8(img)
            .save(&path)
            .unwrap_or_else(|e| panic!("{e}"));
        let inspected = self.engine.inspect(&[path]).remove(0);
        inspected.unwrap_or_else(|e| panic!("{e}")).0
    }

    /// What `asked` does to `source`: the pages read as two, and what those changed had before.
    fn every(&self, source: &mut SourceFile, asked: EveryPage) -> (Vec<u32>, Vec<PageChange>) {
        let done = self
            .engine
            .prepare_every_page(source, &asked)
            .unwrap_or_else(|e| panic!("{e}"));
        (done.split, done.before)
    }

    /// What is kept of the pages of `source`, asked again of the database.
    fn kept(&self, source: &SourceFile) -> Vec<PreparedPage> {
        let mut again = source.clone();
        self.engine
            .attach_preparations(&mut again)
            .unwrap_or_else(|e| panic!("{e}"));
        again.prepared
    }

    fn save(&self, source: &SourceFile, preparation: Preparation) {
        self.engine
            .save_preparation(source, 1, preparation)
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

/// An open book scanned lying on its side, as a flatbed scanner gives it: turned, it is a double
/// page and read as two; a single page beside it is turned and read whole.
#[tokio::test]
async fn a_sideways_open_book_is_turned_and_read_as_two_pages() {
    let p = pages();
    let mut book = p.photo("book.png", (900, 1_300));
    let mut single = p.photo("single.png", (1_300, 900));
    assert_eq!(
        p.every(&mut book, BOTH),
        (vec![1], vec![page(Preparation::default())])
    );
    assert_eq!(p.every(&mut single, BOTH).0, Vec::<u32>::new());
    assert_eq!(book.preparation(1), Some(&prep(1, None, Some(5_000))));
    assert_eq!(single.preparation(1), Some(&prep(1, None, None)));
    assert!(!book.split_spreads && !single.split_spreads);

    // The job reads the book's two halves and the single page, whatever it was handed.
    let mut sent = book.clone();
    sent.prepared.clear();
    let job = p.job(sent);
    assert_eq!(job.sources[0].prepared, book.prepared);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 2);
    let job = p.job(single);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 3);

    // Asked again, nothing is left to do; asked for nothing, they are put back.
    assert_eq!(p.every(&mut book, BOTH), (vec![1], Vec::new()));
    p.engine
        .save_preparations(&book, &[page(Preparation::default())])
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(p.kept(&book).is_empty());
}

fn page(preparation: Preparation) -> PageChange {
    PageChange {
        page: 1,
        preparation,
    }
}

/// A double page nothing else is done to is split for this job only, as *Split double pages*
/// splits it: nothing is kept with the photograph. A page that is none stays one.
#[tokio::test]
async fn double_pages_alone_are_split_for_this_job_only() {
    let p = pages();
    let mut book = p.photo("book.png", (1_300, 900));
    let mut single = p.photo("single.png", (900, 1_300));
    assert_eq!(p.every(&mut book, SPLIT), (vec![1], Vec::new()));
    assert_eq!(p.every(&mut single, SPLIT), (Vec::new(), Vec::new()));
    assert!(book.split_spreads && !single.split_spreads);
    assert!(p.kept(&book).is_empty());
    let job = p.job(book);
    assert_eq!(p.run(job.id).await, JobStatus::Completed);
    assert_eq!(p.eye.calls.load(Ordering::SeqCst), 2);
}

/// What the researcher did to a page in *Turn or crop…* is not lost: its crop turns with it, its
/// fold and a double page kept whole stay unless the page lies on its side or another fold is
/// asked.
#[test]
fn what_was_done_to_a_page_by_hand_stays() {
    let p = pages();
    let cropped = prep(0, Some([1_000, 0, 10_000, 8_000]), None);
    let mut photo = p.photo("cropped.png", (900, 1_300));
    p.save(&photo, cropped);
    let (split, before) = p.every(&mut photo, BOTH);
    assert_eq!((split, before), (vec![1], vec![page(cropped)]));
    let turned = prep(1, Some([2_000, 1_000, 10_000, 10_000]), Some(5_000));
    assert_eq!(photo.preparation(1), Some(&turned));
    assert_eq!(p.kept(&photo)[0].preparation, turned);

    // A crop that keeps one page of the two leaves no double page to split.
    let one_of_two = prep(1, Some([0, 0, 5_000, 10_000]), None);
    let mut photo = p.photo("one.png", (900, 1_300));
    p.save(&photo, one_of_two);
    assert_eq!(p.every(&mut photo, BOTH), (Vec::new(), Vec::new()));
    assert_eq!(photo.preparation(1), Some(&one_of_two));

    let folded = prep(0, None, Some(4_700));
    let mut photo = p.photo("folded.png", (1_300, 900));
    p.save(&photo, folded);
    assert_eq!(p.every(&mut photo, SPLIT), (vec![1], Vec::new()));
    assert_eq!(photo.preparation(1), Some(&folded));
    let at = EveryPage {
        fold: Some(4_900),
        ..SPLIT
    };
    assert_eq!(p.every(&mut photo, at), (vec![1], vec![page(folded)]));
    assert_eq!(photo.preparation(1), Some(&prep(0, None, Some(4_900))));
    let over = EveryPage {
        turns: Some(2),
        ..EveryPage::default()
    };
    assert_eq!(p.every(&mut photo, over).0, [1]);
    assert_eq!(photo.preparation(1), Some(&prep(2, None, Some(5_100))));
    // On its side it is no double page: its fold goes.
    assert_eq!(p.every(&mut photo, TURNED).0, Vec::<u32>::new());
    assert_eq!(photo.preparation(1), Some(&prep(1, None, None)));

    let whole = Preparation {
        keep_whole: true,
        ..Preparation::default()
    };
    let mut photo = p.photo("whole.png", (1_300, 900));
    p.save(&photo, whole);
    assert_eq!(p.every(&mut photo, SPLIT), (Vec::new(), Vec::new()));
    assert_eq!(photo.preparation(1), Some(&whole));
}

/// Asked to stand as it was photographed, a page turned by mistake is as if nothing had been
/// done to it.
#[test]
fn a_page_turned_by_mistake_is_put_back() {
    let p = pages();
    let mut photo = p.photo("photo.png", (900, 1_300));
    p.every(&mut photo, TURNED);
    assert_eq!(p.kept(&photo).len(), 1);
    let back = EveryPage {
        turns: Some(0),
        ..EveryPage::default()
    };
    let turned = page(prep(1, None, None));
    assert_eq!(p.every(&mut photo, back), (Vec::new(), vec![turned]));
    assert!(photo.prepared.is_empty() && p.kept(&photo).is_empty());
}

/// The turn is from how a page shows, upright as its scanner marked it.
#[test]
fn a_marked_page_is_turned_from_how_it_shows() {
    let p = pages();
    // The second page is stored on its side and marked so: both show upright, the second a
    // double page.
    let mut tiff = scan(&p, "marked.tif", &[(90, 120, 1), (160, 120, 6)]);
    let by_file = tiff.prepared.clone();
    assert_eq!((by_file.len(), by_file[0].by_file), (1, true));
    assert_eq!(p.every(&mut tiff, SPLIT), (vec![2], Vec::new()));
    assert!(tiff.split_spreads);
    assert_eq!(tiff.prepared, by_file, "still its file's own turn");

    let over = EveryPage {
        turns: Some(2),
        ..SPLIT
    };
    let (split, before) = p.every(&mut tiff, over);
    assert_eq!((split, before.len()), (vec![2], 2));
    assert!(!tiff.split_spreads, "each page has its own now");
    let seen = p
        .engine
        .page_to_prepare(&tiff, 2)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        seen.page.preparation,
        Some(prep(2, None, Some(5_000))),
        "a half turn from how it shows"
    );
}

/// A document of photographs: each page as it is, the double ones alone split, and a page moved
/// in it keeps what was done to it.
#[test]
fn the_pages_of_a_document_are_each_done_as_they_are() {
    let p = pages();
    let files = [
        p.photo("p1.png", (900, 1_300)),
        p.photo("p2.png", (1_300, 900)),
        p.photo("p3.png", (1_300, 900)),
    ];
    let made = p.engine.image_document("Register", &files);
    let mut register = made.unwrap_or_else(|e| panic!("{e}")).source;
    assert_eq!(p.every(&mut register, SPLIT), (vec![2, 3], Vec::new()));
    assert!(register.split_spreads);

    p.save(&files[1], prep(0, Some([0, 0, 9_000, 10_000]), None));
    let (split, before) = p.every(&mut register, SPLIT);
    assert_eq!(split, [2, 3]);
    assert_eq!(before.len(), 1, "the one cropped by hand has its own fold");
    assert_eq!(
        register.preparation(2),
        Some(&prep(0, Some([0, 0, 9_000, 10_000]), Some(5_000)))
    );
    assert!(register.split_spreads, "the other is its file's");
    assert_eq!(p.kept(&files[1]).len(), 1);
    assert!(p.kept(&files[2]).is_empty());
}

/// A PDF's double pages are split in the middle, the only thing done to its pages; a photograph
/// that cannot be decoded here is not said to be turned.
#[test]
fn what_cannot_be_turned_is_refused_and_left_as_it_was() {
    let p = pages();
    let path = p.dir.path().join("book.pdf");
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0), (1_190.0, 842.0)], false);
    std::fs::write(&path, pdf).unwrap_or_else(|e| panic!("{e}"));
    let inspected = p.engine.inspect(&[path]).remove(0);
    let mut book = inspected.unwrap_or_else(|e| panic!("{e}")).0;
    let at = EveryPage {
        fold: Some(4_800),
        ..SPLIT
    };
    for asked in [TURNED, BOTH, at] {
        let refused = p.engine.prepare_every_page(&mut book, &asked);
        assert!(
            matches!(
                refused,
                Err(EngineError::Preparation(PreparationError::NotAnImage))
            ),
            "{refused:?}"
        );
        assert!(!book.split_spreads);
    }
    assert_eq!(p.every(&mut book, SPLIT), (vec![2], Vec::new()));
    assert!(book.split_spreads);

    let path = p.dir.path().join("phone.heic");
    std::fs::write(&path, "a photograph no decoder here reads").unwrap_or_else(|e| panic!("{e}"));
    let inspected = p.engine.inspect(&[path]).remove(0);
    let mut phone = inspected.unwrap_or_else(|e| panic!("{e}")).0;
    assert_eq!(phone.kind, InputKind::Image);
    let refused = p.engine.prepare_every_page(&mut phone, &TURNED);
    assert!(
        matches!(
            refused,
            Err(EngineError::Media(MediaError::NeedsConversion(
                Unprepared::PhotographFormat
            )))
        ),
        "{refused:?}"
    );
    assert!(p.kept(&phone).is_empty());
    assert_eq!(p.every(&mut phone, SPLIT), (Vec::new(), Vec::new()));
}
