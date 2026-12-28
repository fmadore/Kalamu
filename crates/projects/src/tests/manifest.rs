//! The selection manifest (#671): every document of a selection handed on, whichever way it
//! went, as the golden files a colleague's scripts would read.

use kalamu_core::decision::Said;
use kalamu_core::{
    AskedOf, CannotReadWhy, DecidedBy, Handoff, HandoffDocument, HandoffInput, HandoffPipeline,
    HandoffQuestion, HandoffReads, HandoffSetup, HandoffSort, InputFrom, Outcome, TagDecision,
};

use super::queue::{fixed, golden};
use super::*;
use crate::SelectionManifest;

fn reading(job: u8, source: u8) -> InputFrom {
    InputFrom::Reading {
        job_id: fixed(job),
        setup_id: fixed(41),
        source_id: fixed(source),
        job_name: "Bulletins read".into(),
        task: Task::TextExtraction,
        model: "gemini-flash".into(),
    }
}

fn input(from: InputFrom, missing: &[u32]) -> HandoffInput {
    HandoffInput {
        from,
        file_name: "bulletin.txt".into(),
        sha256: "5e1f".into(),
        missing: missing.to_vec(),
        prepared: None,
    }
}

/// One document of each outcome, decided and answered in each way.
fn handed() -> Handoff {
    let yes = |yes: f64| {
        Some(AskedOf::Decision {
            job_id: fixed(20),
            said: Said::YesNo {
                answer: yes >= 0.5,
                yes,
                sure: yes.max(1.0 - yes),
            },
        })
    };
    let sorted = Some(DecidedBy::Sort { memo_id: fixed(30) });
    let hand = Some(DecidedBy::Hand);
    let row = |n: u8, title: &str| HandoffDocument {
        document_id: fixed(n),
        title: title.into(),
        file_name: format!("{title}.pdf"),
        sha256: format!("a{n}"),
        decision: Some(TagDecision::Keep),
        decided_by: sorted,
        asked: yes(0.93),
        changed: false,
        outcome: Outcome::Undecided,
    };
    let documents = vec![
        HandoffDocument {
            outcome: Outcome::Reads {
                source_id: fixed(51),
                input: input(reading(40, 61), &[3, 4]),
            },
            ..row(1, "Bulletin, May 1957")
        },
        // Kept by hand against the model's answer, and its text corrected since.
        HandoffDocument {
            decided_by: hand,
            asked: yes(0.12),
            changed: true,
            outcome: Outcome::Reads {
                source_id: fixed(52),
                input: input(InputFrom::File, &[]),
            },
            ..row(2, "Minutes; annex, \"B\"")
        },
        HandoffDocument {
            outcome: Outcome::ReadBefore {
                job_id: fixed(9),
                source_id: fixed(53),
                input: input(reading(40, 63), &[]),
                waiting: false,
            },
            ..row(3, "Letter")
        },
        HandoffDocument {
            outcome: Outcome::NoReadingChosen {
                readings: vec![reading(40, 64), reading(42, 65)],
            },
            ..row(4, "Register")
        },
        HandoffDocument {
            outcome: Outcome::CannotRead {
                why: CannotReadWhy::NoText,
            },
            ..row(5, "Map")
        },
        HandoffDocument {
            decision: Some(TagDecision::SetAside),
            asked: yes(0.04),
            outcome: Outcome::SetAside,
            ..row(6, "Receipt")
        },
        HandoffDocument {
            decision: None,
            decided_by: None,
            asked: yes(0.55),
            ..row(7, "Telegram")
        },
        HandoffDocument {
            decision: Some(TagDecision::Both),
            decided_by: None,
            asked: Some(AskedOf::Failed { job_id: fixed(20) }),
            ..row(8, "Notebook")
        },
        HandoffDocument {
            decision: None,
            decided_by: None,
            asked: None,
            ..row(9, "=Folio")
        },
    ];
    Handoff {
        id: fixed(70),
        project_id: fixed(80),
        approved_at: Timestamp(1_778_100_000_000),
        job_id: fixed(50),
        job_name: "Themes of the bulletins".into(),
        collection: None,
        reads: HandoffReads::Texts,
        question: Some(HandoffQuestion {
            job_id: fixed(20),
            setup_id: fixed(21),
            key: "strike".into(),
            job_name: "Do they speak of a strike?".into(),
            task: Task::QuickDecision,
            text: "Does this page speak of a strike?".into(),
            provider: ProviderId::new("gemini"),
            model: "gemini-decision-2".into(),
            version: "77aa".into(),
            first_asked: Timestamp(1_778_000_000_000),
            field: None,
            preset_id: None,
        }),
        sorts: vec![HandoffSort {
            memo_id: fixed(30),
            job_id: fixed(20),
            applied_at: Timestamp(1_778_050_000_000),
            title: "Quick decision: Does this page speak of a strike?".into(),
            text: "Kept: probability of yes at least 0.80.".into(),
        }],
        pipeline: HandoffPipeline {
            id: "p1".into(),
            name: "Themes of the bulletins".into(),
            task: Task::Analysis,
            saved_at: Timestamp(1_777_000_000_000),
            version: "88bb".into(),
            setups: vec![HandoffSetup {
                provider: ProviderId::new("gemini"),
                model: "gemini-flash".into(),
                prompt_name: "Themes".into(),
                prompt: "99cc".into(),
                leaves: true,
                combines: false,
            }],
        },
        earlier: Some(fixed(69)),
        named: false,
        documents,
    }
}

#[test]
fn the_selection_manifest_matches_its_golden_files() {
    let manifest =
        SelectionManifest::new(handed(), "Bulletins".into(), Timestamp(1_778_200_000_000));
    let table = manifest.table();
    let columns = table.headings.len();
    assert!(table.rows.iter().all(|r| r.len() == columns));
    // Every document is in it once, and the counts add up to them.
    let c = manifest.counts;
    assert_eq!(c.documents as usize, table.rows.len());
    assert_eq!(
        c.reads + c.read_before + c.not_chosen + c.cannot_read,
        c.kept
    );
    assert_eq!(c.kept + c.set_aside + c.undecided, c.documents);
    golden("selection-manifest.csv", &csv_body(table));
    golden("selection-manifest.json", &manifest.json().unwrap());
}
