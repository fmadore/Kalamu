use super::*;
use crate::ordered::PageFile;
use crate::{InputKind, SourceId};

fn close(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
}

#[test]
fn as_photographed_does_nothing_and_adds_nothing() {
    assert!(Preparation::default().is_as_photographed());
    let turned = Preparation {
        turns: 1,
        ..Preparation::default()
    };
    assert!(!turned.is_as_photographed());
    let keep_whole = Preparation {
        keep_whole: true,
        ..Preparation::default()
    };
    assert!(!keep_whole.is_as_photographed());
    assert_eq!(Preparation::default().fix(), "prepared:1:t0:c-:f-");
}

#[test]
fn the_same_preparation_gives_the_same_fix_and_any_change_another() {
    let base = Preparation {
        turns: 1,
        crop: Some([100, 200, 9_800, 9_900]),
        fold: Some(4_800),
        keep_whole: false,
    };
    assert_eq!(base.fix(), "prepared:1:t1:c100,200,9800,9900:f4800");
    assert_eq!(base.fix(), base.fix());
    let changes = [
        Preparation { turns: 3, ..base },
        Preparation {
            crop: Some([101, 200, 9_800, 9_900]),
            ..base
        },
        Preparation { crop: None, ..base },
        Preparation {
            fold: Some(4_801),
            ..base
        },
        Preparation { fold: None, ..base },
    ];
    for changed in changes {
        assert_ne!(changed.fix(), base.fix(), "{changed:?}");
    }
}

#[test]
fn what_cannot_be_a_preparation_is_refused_not_clamped() {
    let ok = Preparation {
        turns: 2,
        crop: Some([0, 0, 1_000, 10_000]),
        fold: Some(500),
        keep_whole: false,
    };
    assert_eq!(ok.checked(), Ok(ok));
    let refused = [
        (
            Preparation {
                turns: 4,
                ..Preparation::default()
            },
            PreparationError::Turns,
        ),
        (
            Preparation {
                crop: Some([0, 0, 999, 10_000]),
                ..Preparation::default()
            },
            PreparationError::Crop,
        ),
        (
            Preparation {
                crop: Some([5_000, 0, 4_000, 10_000]),
                ..Preparation::default()
            },
            PreparationError::Crop,
        ),
        (
            Preparation {
                crop: Some([0, 0, 10_001, 10_000]),
                ..Preparation::default()
            },
            PreparationError::Crop,
        ),
        (
            Preparation {
                fold: Some(499),
                ..Preparation::default()
            },
            PreparationError::Fold,
        ),
        (
            Preparation {
                fold: Some(9_501),
                ..Preparation::default()
            },
            PreparationError::Fold,
        ),
    ];
    for (prep, error) in refused {
        assert_eq!(prep.checked(), Err(error), "{prep:?}");
    }
}

#[test]
fn a_page_without_a_preparation_is_put_back_as_before() {
    let b = [0.2, 0.3, 0.4, 0.1];
    assert_eq!(onto_photograph(None, None, b), b);
    assert!(close(
        onto_photograph(None, Some(PageHalf::Left), b),
        [0.1, 0.3, 0.2, 0.1]
    ));
    assert!(close(
        onto_photograph(None, Some(PageHalf::Right), b),
        [0.6, 0.3, 0.2, 0.1]
    ));
}

#[test]
fn a_quarter_turn_puts_the_turned_pages_top_left_at_the_photographs_bottom_left() {
    // A small box in the turned page's top-left corner.
    let corner = [0.0, 0.0, 0.1, 0.2];
    let turned = |turns| Preparation {
        turns,
        ..Preparation::default()
    };
    // Turned a quarter clockwise, the photograph's left edge became the top: the box was at
    // its bottom-left, 0.2 wide (the turned page's height) and 0.1 tall.
    assert!(close(
        turned(1).onto_photograph(None, corner),
        [0.0, 0.9, 0.2, 0.1]
    ));
    assert!(close(
        turned(2).onto_photograph(None, corner),
        [0.9, 0.8, 0.1, 0.2]
    ));
    assert!(close(
        turned(3).onto_photograph(None, corner),
        [0.8, 0.0, 0.2, 0.1]
    ));
}

/// Where a point of the photograph lands on the piece read: the preparation applied forwards,
/// as `media` applies it to the pixels.
fn forward(prep: &Preparation, (x, y): (f32, f32)) -> (Option<PageHalf>, f32, f32) {
    let (x, y) = match prep.turns {
        1 => (1.0 - y, x),
        2 => (1.0 - x, 1.0 - y),
        3 => (y, 1.0 - x),
        _ => (x, y),
    };
    let [l, t, r, b] = prep.kept();
    let (x, y) = ((x - l) / (r - l), (y - t) / (b - t));
    match prep.fold_fraction() {
        None => (None, x, y),
        Some(f) if x < f => (Some(PageHalf::Left), x / f, y),
        Some(f) => (Some(PageHalf::Right), (x - f) / (1.0 - f), y),
    }
}

#[test]
fn every_turn_crop_and_fold_together_come_back_to_the_same_place() {
    let points = [(0.31, 0.47), (0.52, 0.12), (0.77, 0.88), (0.45, 0.6)];
    for turns in 0..4 {
        for crop in [None, Some([1_200, 800, 9_100, 9_600])] {
            for fold in [None, Some(3_700), Some(6_100)] {
                let prep = Preparation {
                    turns,
                    crop,
                    fold,
                    keep_whole: false,
                };
                for point in points {
                    let (half, x, y) = forward(&prep, point);
                    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
                        continue; // cropped away
                    }
                    let back = prep.onto_photograph(half, [x, y, 0.0, 0.0]);
                    assert!(
                        (back[0] - point.0).abs() < 1e-5 && (back[1] - point.1).abs() < 1e-5,
                        "{prep:?} {point:?} came back at {back:?}"
                    );
                }
            }
        }
    }
}

fn page(name: &str, sha: &str) -> PageFile {
    PageFile {
        id: String::new(),
        path: format!("/photos/{name}"),
        file_name: name.into(),
        sha256: sha.into(),
        size_bytes: 1,
        modified_ms: None,
        frames: 1,
        label: None,
        origin: None,
    }
}

#[test]
fn a_page_keeps_its_own_preparation_wherever_it_moves_in_a_document() {
    let turned = Preparation {
        turns: 1,
        ..Preparation::default()
    };
    let mut doc =
        SourceFile::image_document("Letter", vec![page("a.jpg", "aa"), page("b.jpg", "bb")]);
    doc.prepared = vec![
        PreparedPage {
            sha256: "bb".into(),
            frame: 1,
            preparation: turned,
            by_file: false,
        },
        // Saved as photographed: the same as none.
        PreparedPage {
            sha256: "aa".into(),
            frame: 1,
            preparation: Preparation::default(),
            by_file: false,
        },
    ];
    assert_eq!(doc.preparation(1), None);
    assert_eq!(doc.preparation(2), Some(&turned));
    assert_eq!(doc.prepared_piece(&PieceRef::page(1)), None);
    assert_eq!(
        doc.prepared_piece(&PieceRef::Page {
            number: 2,
            half: Some(PageHalf::Left)
        }),
        Some(&doc.prepared[0])
    );
    doc.pages.reverse();
    doc.settle_pages();
    assert_eq!(doc.preparation(1), Some(&turned), "page b moved first");
    assert_eq!(doc.preparation(2), None);
    assert_eq!(
        doc.page_identities(),
        vec![(1, "bb".to_string(), 1), (2, "aa".to_string(), 1)]
    );
}

#[test]
fn an_image_read_whole_is_its_first_page_and_other_sources_have_none() {
    let turned = Preparation {
        turns: 2,
        ..Preparation::default()
    };
    let mut photo = SourceFile {
        id: SourceId::new(),
        path: "/photos/p.jpg".into(),
        file_name: "p.jpg".into(),
        sha256: "pp".into(),
        size_bytes: 1,
        modified_ms: None,
        kind: InputKind::Image,
        page_count: Some(1),
        duration_ms: None,
        split_spreads: false,
        even_out_volume: false,
        dense_pages: None,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: vec![PreparedPage {
            sha256: "pp".into(),
            frame: 1,
            preparation: turned,
            by_file: false,
        }],
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        imported: None,
        imported_ocr: None,
        read_as: None,
    };
    assert_eq!(
        photo.prepared_piece(&PieceRef::Whole),
        Some(&photo.prepared[0])
    );
    assert_eq!(photo.page_identities(), vec![(1, "pp".to_string(), 1)]);
    photo.kind = InputKind::Pdf;
    assert_eq!(photo.prepared_piece(&PieceRef::Whole), None);
    assert!(photo.page_identities().is_empty());
}

#[test]
fn what_is_chosen_on_a_page_shown_upright_is_kept_of_the_page_as_stored() {
    // Nothing chosen on a page its file turns: nothing kept, and the file's turn stands.
    let nothing = Preparation::default();
    assert_eq!(nothing.as_stored(1), nothing);
    // Cropped as shown upright: the page is turned a quarter, then cropped the same.
    let cropped = Preparation {
        crop: Some([1_000, 500, 9_000, 9_500]),
        fold: Some(4_800),
        ..nothing
    };
    assert_eq!(
        cropped.as_stored(1),
        Preparation {
            turns: 1,
            ..cropped
        }
    );
    // Turned back to how the file stores it, its scanner's mark being wrong: a choice, kept.
    let back = Preparation {
        turns: 3,
        ..nothing
    };
    let kept = back.as_stored(1);
    assert_eq!(kept.turns, 0);
    assert!(!kept.is_as_photographed());
    // A page turned by hand before its file's mark was looked at is shown as it is read: upright.
    let by_hand = Preparation {
        turns: 1,
        ..nothing
    };
    assert_eq!(by_hand.as_shown(1).turns, 0);
    assert_eq!(by_hand.as_shown(1).as_stored(1).fix(), by_hand.fix());
}

#[test]
fn a_preparation_goes_from_the_page_as_shown_to_the_page_as_stored_and_back() {
    for file in 0..4 {
        for turns in 0..4 {
            for crop in [None, Some([1_200, 800, 9_100, 9_600])] {
                for fold in [None, Some(3_700)] {
                    let chosen = Preparation {
                        turns,
                        crop,
                        fold,
                        keep_whole: false,
                    };
                    let stored = chosen.as_stored(file);
                    let shown = stored.as_shown(file);
                    assert_eq!(
                        (shown.turns, shown.crop, shown.fold),
                        (turns, crop, fold),
                        "{chosen:?} on a page turned {file} times"
                    );
                    assert_eq!(stored.checked(), Ok(stored));
                    // What it does nothing to stays the file's; anything else is a choice.
                    assert_eq!(stored.is_as_photographed(), chosen.is_as_photographed());
                }
            }
        }
    }
}

/// Turned from any way it stood to any other, a page keeps the same part of the photograph; its
/// fold stays on the same line of it upside down, and goes when the page lies on its side.
#[test]
fn a_page_turned_keeps_the_same_part_of_the_photograph() {
    let whole = [0.0, 0.0, 1.0, 1.0];
    for from in 0..4 {
        let cropped = Preparation {
            turns: from,
            crop: Some([500, 1_000, 9_000, 7_500]),
            fold: Some(4_700),
            keep_whole: false,
        };
        for to in 0..4 {
            let turned = cropped.turned_to(to);
            assert_eq!(turned.turns, to);
            assert_eq!(turned.checked(), Ok(turned), "{from} to {to}");
            assert!(
                close(
                    turned.onto_photograph(None, whole),
                    cropped.onto_photograph(None, whole)
                ),
                "{from} to {to}: {turned:?}"
            );
            match (to + 4 - from) % 4 {
                0 => assert_eq!(turned, cropped),
                2 => assert!(
                    close(
                        turned.onto_photograph(Some(PageHalf::Left), whole),
                        cropped.onto_photograph(Some(PageHalf::Right), whole)
                    ),
                    "{from} to {to}: {turned:?}"
                ),
                _ => assert_eq!(turned.fold, None),
            }
            assert_eq!(turned.turned_to(to), turned);
        }
    }
}

/// A double page kept whole is one upside down too, and none on its side.
#[test]
fn a_double_page_kept_whole_stays_whole_upside_down() {
    let whole = Preparation {
        keep_whole: true,
        ..Preparation::default()
    };
    assert_eq!(whole.turned_to(0), whole);
    assert!(whole.turned_to(2).keep_whole);
    assert!(whole.turned_to(2).turned_to(0).keep_whole);
    for side in [1, 3] {
        assert!(!whole.turned_to(side).keep_whole);
        assert!(whole.turned_to(side).turned_to(0).is_as_photographed());
    }
}
