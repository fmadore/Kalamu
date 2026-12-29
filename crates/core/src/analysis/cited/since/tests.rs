use super::super::tests::{doc, transcript};
use super::*;
use crate::Task;
use crate::analysis::cited::evidence_at;
use crate::snapshot::{Built, PartText, TimedPart, build_with_turns};

fn pages(texts: &[&str]) -> Built {
    let pieces: Vec<PieceRef> = (1..=texts.len() as u32).map(PieceRef::page).collect();
    let parts: Vec<TimedPart<'_>> = pieces
        .iter()
        .zip(texts)
        .map(|(piece, text)| TimedPart {
            text: PartText {
                piece,
                text,
                reviewed: true,
                corrected: true,
                failed: false,
            },
            segments: &[],
        })
        .collect();
    build_with_turns(Task::TextExtraction, &parts)
}

fn passage(built: &Built, words: &str) -> Evidence {
    let at = built
        .text
        .find(words)
        .unwrap_or_else(|| panic!("{words} not in the text"));
    let start = built.text[..at].chars().count() as u32;
    let end = start + words.chars().count() as u32;
    evidence_at(doc(built), start, end).unwrap_or_else(|| panic!("{words} not found"))
}

#[test]
fn a_correction_reaches_only_the_passages_whose_words_it_changed() {
    let read = pages(&[
        "Le p0rt de Dakar s’agrandit.",
        "Les dockers sont en\ngrève depuis lundi.\n\nIls étaient deux cents.",
    ]);
    let port = passage(&read, "Le p0rt de Dakar");
    let strike = passage(&read, "Les dockers sont en\ngrève");
    let men = passage(&read, "Ils étaient deux cents.");
    let as_read = Since::new(doc(&read));
    assert!([&port, &strike, &men].iter().all(|e| as_read.holds(e)));

    // A misread letter put right, a line joined, a line added above.
    let corrected = pages(&[
        "Le port de Dakar s’agrandit.",
        "Page 12\n\nLes dockers sont en grève depuis lundi.\n\nIls étaient deux cents.",
    ]);
    let now = Since::new(doc(&corrected));
    assert!(!now.holds(&port), "its words are no longer the text's");
    assert!(now.holds(&strike), "a line joined is no correction");
    assert!(now.holds(&men));

    // Moved to another page, the page it is cited by is wrong.
    let moved = pages(&[
        "Le p0rt de Dakar s’agrandit.\n\nIls étaient deux cents.",
        "Les dockers sont en grève depuis lundi.",
    ]);
    let now = Since::new(doc(&moved));
    assert!(now.holds(&port) && now.holds(&strike));
    assert!(!now.holds(&men));
}

#[test]
fn words_given_to_another_speaker_no_longer_stand() {
    let read = transcript();
    let said = passage(&read, "J’ai commencé en 1998.");
    assert_eq!(said.speaker.as_deref(), Some("Awa"));
    assert!(Since::new(doc(&read)).holds(&said));

    let mut turned = transcript();
    for turn in &mut turned.turns {
        if turn.speaker.as_deref() == Some("Awa") {
            turn.speaker = Some("Fatou".into());
        }
    }
    assert!(!Since::new(doc(&turned)).holds(&said));
}
