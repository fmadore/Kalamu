//! The job page's *Latest result* reads the piece as the researcher left it (#386): the model's
//! text until a correction is saved, then the correction, speakers renamed, as the review and
//! the exports show it; the model's answer itself is kept.

use std::collections::BTreeMap;

use kalamu_core::SpeakerNames;

use super::*;

#[tokio::test]
async fn the_latest_result_shows_the_correction_once_it_is_saved() {
    let f = fixture();
    let source = f.pdf("dodington.pdf", 2);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let setup = job.setups[0].id;
    let latest = || {
        f.engine
            .piece_as_left(job.id, setup, source.id, 1)
            .unwrap_or_else(|e| panic!("{e}"))
    };

    // Before any correction: the model's own text, said to be so.
    assert_eq!(
        latest(),
        Some(PieceAsLeft {
            text: "fake-model page 2".into(),
            corrected: false
        })
    );

    // Corrected in the review, its speaker then named: the page shows the researcher's text.
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: setup,
            source_id: source.id,
            index: 1,
            text: Some("Speaker 1: latitude".into()),
            fields: None,
            reviewed: false,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    f.engine
        .save_speaker_names(
            job.id,
            SpeakerNames {
                setup_id: setup,
                source_id: source.id,
                names: BTreeMap::from([("Speaker 1".into(), "Dodington".into())]),
                roles: Default::default(),
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        latest(),
        Some(PieceAsLeft {
            text: "Dodington: latitude".into(),
            corrected: true
        })
    );

    // A piece only marked as reviewed keeps the model's text.
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: setup,
            source_id: source.id,
            index: 0,
            text: None,
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        f.engine
            .piece_as_left(job.id, setup, source.id, 0)
            .unwrap_or_else(|e| panic!("{e}")),
        Some(PieceAsLeft {
            text: "fake-model page 1".into(),
            corrected: false
        })
    );

    // A piece the job does not have reads as nothing; a set-up it does not have is refused.
    assert_eq!(
        f.engine
            .piece_as_left(job.id, setup, source.id, 7)
            .unwrap_or_else(|e| panic!("{e}")),
        None
    );
    assert!(
        f.engine
            .piece_as_left(job.id, SetupId::new(), source.id, 1)
            .is_err()
    );
}

/// What a saved correction says it changed of its piece is what the source read whole again
/// shows of it: the review puts the one in place of the other.
#[tokio::test]
async fn a_saved_correction_says_what_the_review_shows_of_it() {
    let f = fixture();
    let source = f.pdf("dodington.pdf", 2);
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let setup = job.setups[0].id;
    f.engine
        .save_speaker_names(
            job.id,
            SpeakerNames {
                setup_id: setup,
                source_id: source.id,
                names: BTreeMap::from([("Speaker 1".into(), "Dodington".into())]),
                roles: Default::default(),
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    for (index, text, reviewed) in [
        (1, Some("Speaker 1: latitude"), false),
        (0, None, true),
        (1, None, false),
    ] {
        let shown = f
            .engine
            .save_correction_shown(Correction {
                job_id: job.id,
                setup_id: setup,
                source_id: source.id,
                index,
                text: text.map(str::to_string),
                fields: None,
                reviewed,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
        // The speaker's name is in it, as in the view.
        assert_eq!(
            shown.corrected_text.as_deref(),
            text.map(|_| "Dodington: latitude")
        );
        let views = f
            .engine
            .source_pieces(job.id, source.id)
            .unwrap_or_else(|e| panic!("{e}"));
        let view = views
            .iter()
            .find(|v| v.index == index && v.setup_id == setup)
            .unwrap_or_else(|| panic!("the piece is not shown"));
        assert_eq!(
            shown,
            PieceCorrected {
                setup_id: setup,
                source_id: source.id,
                index,
                corrected_text: view.corrected_text.clone(),
                corrected_fields: view.corrected_fields.clone(),
                reviewed: view.reviewed,
                other_letters: view.other_letters.clone(),
                translation_doubts: view.translation_doubts.clone(),
                wordless: view.wordless.clone(),
                segments: None,
                times_lost: None,
            }
        );
    }
}
