//! A recording that a comparison's set-ups cut at different lengths (#642): the same minutes are
//! compared with the same minutes, whole transcripts with whole transcripts where all of it was
//! read and reviewed, and nothing else.

use kalamu_core::{
    Correction, DocumentId, PieceRef, PieceState, ReviewScope, ReviewTarget, Signal, StoredResult,
};

use super::*;
use crate::{ComparisonReport, SetupScore};

const MINUTE: u64 = 60_000;

/// A stretch of the recording, in minutes, and what the set-up read there (`None`: it failed).
type Read<'a> = (u64, u64, Option<&'a str>);

/// A recording of `minutes`, transcribed by one set-up for each list of parts, stored without
/// running anything.
fn transcribed(f: &Fixture, minutes: u64, reads: &[&[Read<'_>]]) -> (Job, SourceId) {
    let path = f.dir.path().join("entretien.ogg");
    std::fs::write(&path, b"OggS-fake-audio-bytes").unwrap_or_else(|e| panic!("{e}"));
    let mut source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    source.duration_ms = Some(minutes * MINUTE);
    f.fake.takes_audio.store(true, Ordering::SeqCst);
    let models: Vec<String> = (0..reads.len()).map(|i| format!("model-{i}")).collect();
    let models: Vec<&str> = models.iter().map(String::as_str).collect();
    let job = f.new_job_for(Task::AudioTranscription, vec![source.clone()], &models);
    for (setup, parts) in reads.iter().enumerate() {
        store_parts(f, &job, setup, source.id, parts);
    }
    (job, source.id)
}

fn store_parts(f: &Fixture, job: &Job, setup: usize, source: SourceId, parts: &[Read<'_>]) {
    let setup = &job.setups[setup];
    for (index, (start, end, text)) in parts.iter().enumerate() {
        let key = format!("{}-{}-{start}-{end}", job.id, setup.model);
        if let Some(text) = text {
            f.store
                .put_result(&StoredResult {
                    cache_key: key.clone(),
                    provider: setup.provider.clone(),
                    model: setup.model.clone(),
                    read_on: None,
                    output: ProcessOutput {
                        text: (*text).into(),
                        ..ProcessOutput::default()
                    },
                    cost_usd: None,
                    created_at: Timestamp::now(),
                    request: Vec::new(),
                    duration_ms: 0,
                })
                .unwrap_or_else(|e| panic!("{e}"));
        }
        f.store
            .upsert_piece(&PieceState {
                job_id: job.id,
                setup_id: setup.id,
                source_id: source,
                index: index as u32,
                piece: PieceRef::Segment {
                    index: index as u32,
                    start_ms: start * MINUTE,
                    end_ms: end * MINUTE,
                },
                status: match text {
                    Some(_) => PieceStatus::Done,
                    None => PieceStatus::Failed,
                },
                cache_key: text.is_some().then_some(key),
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
                alone: false,
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

/// Corrects a part to `text`, or marks it reviewed as it stands.
fn review(f: &Fixture, job: &Job, source: SourceId, setup: usize, index: u32, text: Option<&str>) {
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: job.setups[setup].id,
            source_id: source,
            index,
            text: text.map(Into::into),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
}

fn compared(f: &Fixture, job: &Job, source: SourceId) -> ComparisonReport {
    let report = f
        .engine
        .compare(job.id, source)
        .unwrap_or_else(|e| panic!("{e}"));
    // One recording: the job's page says what the review does.
    let scores = f
        .engine
        .job_scores(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(scores.total, report.scores);
    report
}

/// A score's two rates and the parts they were counted on.
fn rates(score: &SetupScore) -> (Option<f64>, Option<f64>, u32) {
    (score.cer, score.wer, score.scored_pages)
}

/// One part of 24 minutes, and the same words in two of 12.
const ONE: &[Read<'_>] = &[(0, 24, Some("alpha beta"))];
const TWO: &[Read<'_>] = &[(0, 12, Some("alpha")), (12, 24, Some("beta"))];

#[test]
fn a_transcript_cut_otherwise_is_scored_over_the_whole_recording() {
    let f = fixture();
    let (job, source) = transcribed(&f, 24, &[ONE, TWO]);
    let before = compared(&f, &job, source);
    assert!(before.scores.iter().all(|s| rates(s) == (None, None, 0)));

    // The one part of the first set-up reviewed as it stands: the second read the same words.
    review(&f, &job, source, 0, 0, None);
    let report = compared(&f, &job, source);
    assert_eq!(rates(&report.scores[0]), (Some(0.0), Some(0.0), 1));
    assert_eq!(rates(&report.scores[1]), (Some(0.0), Some(0.0), 1));
    assert_eq!(report.scores[0].whole_documents, None);
    assert_eq!(report.scores[1].whole_documents, Some(1));

    // A word the researcher corrected is an error of both, by two of its letters.
    review(&f, &job, source, 0, 0, Some("alpha delta"));
    let report = compared(&f, &job, source);
    for score in &report.scores {
        assert_eq!(rates(score), (Some(2.0 / 11.0), Some(0.5), 1));
    }
}

/// A turn's time and its speaker are no words said: a model that writes neither, or that heard
/// the turn begin a second later, misread nothing, whoever the researcher said was speaking.
#[test]
fn a_transcript_is_scored_on_the_words_said() {
    let f = fixture();
    let turns: &[Read<'_>] = &[(
        0,
        24,
        Some("[00:00:01] Speaker 1: Et l'école ?\n\n[00:00:04] Speaker 2: En 1962."),
    )];
    let later: &[Read<'_>] = &[(
        0,
        24,
        Some("[00:00:02] Speaker 1: Et l'école ?\n\n[00:00:05] Speaker 2: En 1963."),
    )];
    let plain: &[Read<'_>] = &[(0, 24, Some("Et l'école ? En 1962."))];
    let (job, source) = transcribed(&f, 24, &[turns, later, plain]);
    f.engine
        .save_speaker_names(
            job.id,
            kalamu_core::SpeakerNames {
                setup_id: job.setups[0].id,
                source_id: source,
                names: [("Speaker 2".to_string(), "Imam Traoré".to_string())].into(),
                roles: Default::default(),
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    review(&f, &job, source, 0, 0, None);
    let report = compared(&f, &job, source);
    let expected = [(0.0, 0.0), (1.0 / 21.0, 1.0 / 5.0), (0.0, 0.0)];
    for (score, (cer, wer)) in report.scores.iter().zip(expected) {
        assert_eq!(rates(score), (Some(cer), Some(wer), 1), "{}", score.label);
    }
    let agreement: Vec<f64> = report.pages[0].agreement.iter().map(|a| a.2).collect();
    assert_eq!(agreement, [1.0 / 21.0, 0.0, 1.0 / 21.0]);
}

#[test]
fn a_transcript_cut_otherwise_is_not_scored_on_other_minutes() {
    let f = fixture();
    let (job, source) = transcribed(&f, 24, &[ONE, TWO]);
    // Half of the recording reviewed in the second set-up: the first read it all in one part.
    review(&f, &job, source, 1, 0, None);
    let report = compared(&f, &job, source);
    assert_eq!(rates(&report.scores[0]), (None, None, 0));
    assert_eq!(report.scores[0].unscored_pages, Some(1));
    assert_eq!(rates(&report.scores[1]), (Some(0.0), Some(0.0), 1));
    assert_eq!(report.scores[1].unscored_pages, None);

    // The other half too: the first is scored on the whole, counted once.
    review(&f, &job, source, 1, 1, Some("gamma"));
    let report = compared(&f, &job, source);
    let whole = &report.scores[0];
    assert_eq!(whole.unscored_pages, None);
    assert_eq!((whole.scored_pages, whole.whole_documents), (2, Some(1)));
    assert_eq!(whole.wer, Some(0.5));

    // A set-up that did not read all of the recording has no whole text to compare.
    let failed: &[Read<'_>] = &[(0, 8, Some("alpha")), (8, 24, None)];
    let f = fixture();
    let (job, source) = transcribed(&f, 24, &[ONE, failed]);
    review(&f, &job, source, 0, 0, None);
    let report = compared(&f, &job, source);
    assert_eq!(rates(&report.scores[1]), (None, None, 0));
    assert_eq!(report.scores[1].unscored_pages, Some(1));
    assert!(report.whole.is_empty());
}

#[test]
fn a_part_reviewed_in_another_cut_is_left_out_only_when_some_of_its_minutes_are() {
    let f = fixture();
    let (job, source) = transcribed(&f, 24, &[ONE, TWO]);
    // The researcher went through both transcripts: each is scored on its own parts, and has no
    // minute left that it could not be scored on.
    review(&f, &job, source, 0, 0, None);
    review(&f, &job, source, 1, 0, None);
    let report = compared(&f, &job, source);
    assert_eq!(rates(&report.scores[0]), (Some(0.0), Some(0.0), 1));
    assert_eq!(report.scores[0].unscored_pages, None);
    review(&f, &job, source, 1, 1, None);
    let report = compared(&f, &job, source);
    for (score, parts) in report.scores.iter().zip([1, 2]) {
        assert_eq!(rates(score), (Some(0.0), Some(0.0), parts));
        assert_eq!((score.unscored_pages, score.whole_documents), (None, None));
    }

    // Two cuts that cross: from 24 to 36 minutes, the first has nothing reviewed.
    let early: &[Read<'_>] = &[(0, 24, Some("alpha beta")), (24, 36, Some("gamma"))];
    let late: &[Read<'_>] = &[(0, 12, Some("alpha")), (12, 36, Some("beta gamma"))];
    let f = fixture();
    let (job, source) = transcribed(&f, 36, &[early, late]);
    review(&f, &job, source, 0, 0, None);
    review(&f, &job, source, 1, 1, None);
    let report = compared(&f, &job, source);
    for score in &report.scores {
        assert_eq!((score.scored_pages, score.unscored_pages), (1, Some(1)));
    }
}

#[test]
fn two_transcripts_cut_otherwise_agree_when_they_say_the_same() {
    let f = fixture();
    let (job, source) = transcribed(&f, 24, &[ONE, TWO]);
    let report = compared(&f, &job, source);
    let parts: Vec<(u64, u64, usize)> = report
        .pages
        .iter()
        .map(|p| match p.piece {
            PieceRef::Segment {
                start_ms, end_ms, ..
            } => (start_ms / MINUTE, end_ms / MINUTE, p.agreement.len()),
            ref other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(parts, [(0, 12, 0), (0, 24, 0), (12, 24, 0)]);
    assert_eq!(report.whole, [(job.setups[0].id, job.setups[1].id, 0.0)]);
}

#[test]
fn two_transcripts_cut_alike_are_compared_part_by_part() {
    let f = fixture();
    let other: &[Read<'_>] = &[(0, 12, Some("alpha")), (12, 24, Some("bxyz"))];
    let (job, source) = transcribed(&f, 24, &[TWO, other]);
    review(&f, &job, source, 0, 1, None);
    let report = compared(&f, &job, source);
    assert_eq!(rates(&report.scores[0]), (Some(0.0), Some(0.0), 1));
    assert_eq!(rates(&report.scores[1]), (Some(0.75), Some(1.0), 1));
    for score in &report.scores {
        assert_eq!((score.unscored_pages, score.whole_documents), (None, None));
    }
    let pairs: Vec<(u32, SetupId, SetupId, f64)> = report
        .pages
        .iter()
        .flat_map(|p| {
            p.agreement
                .iter()
                .map(|(a, b, rate)| (p.index, *a, *b, *rate))
        })
        .collect();
    let (a, b) = (job.setups[0].id, job.setups[1].id);
    assert_eq!(pairs, [(0, a, b, 0.0), (1, a, b, 0.75)]);
    assert!(report.whole.is_empty());
}

/// Two parts of eighteen minutes, and three that end at the same places.
const HALVES: &[Read<'_>] = &[(0, 18, Some("alpha beta")), (18, 36, Some("gamma"))];
const THREE: &[Read<'_>] = &[
    (0, 9, Some("alpha")),
    (9, 18, Some("beta")),
    (18, 36, Some("gamma")),
];

#[test]
fn the_same_minutes_are_compared_whatever_their_number() {
    let f = fixture();
    let (job, source) = transcribed(&f, 36, &[HALVES, THREE]);
    review(&f, &job, source, 0, 1, Some("gamma delta"));
    let report = compared(&f, &job, source);
    // The second part of one is the third of the other.
    for score in &report.scores {
        assert_eq!((score.wer, score.scored_pages), (Some(0.5), 1));
        assert_eq!(score.unscored_pages, None);
    }
    let shared: Vec<&crate::PageComparison> = report
        .pages
        .iter()
        .filter(|p| !p.agreement.is_empty())
        .collect();
    assert_eq!(shared.len(), 1);
    assert_eq!((shared[0].index, shared[0].agreement[0].2), (1, 0.0));
    assert_eq!(report.whole.len(), 1);
}

/// A comparison of `job` with `model`, its reference frozen, before anything is read.
fn compared_with(f: &Fixture, job: &Job, model: &str) -> Job {
    f.engine
        .compare_job(crate::CompareRequest {
            job: job.id,
            provider: ProviderId::new("fake"),
            model: model.into(),
            preset_id: None,
            options: None,
            sources: None,
            name: "Encore un".into(),
        })
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The minutes a job's frozen reference holds, with their texts.
fn frozen(f: &Fixture, job: &Job) -> Vec<(u64, u64, String)> {
    let references = f.store.references(job.id).unwrap_or_default();
    let mut held: Vec<(u64, u64, String)> = references
        .iter()
        .flat_map(|r| r.pieces())
        .map(|(piece, text)| match piece {
            PieceRef::Segment {
                start_ms, end_ms, ..
            } => (start_ms / MINUTE, end_ms / MINUTE, text.to_string()),
            other => panic!("{other:?}"),
        })
        .collect();
    held.sort();
    held
}

#[test]
fn a_reference_never_holds_the_same_minutes_twice() {
    let f = fixture();
    let (job, source) = transcribed(&f, 36, &[&[(0, 36, Some("all of it"))], HALVES]);
    // One part of each cut, at the numbers 0 and 1: eighteen minutes in common.
    review(&f, &job, source, 0, 0, Some("all of it, corrected"));
    review(&f, &job, source, 1, 1, Some("gamma, corrected"));
    let reviewed = f
        .engine
        .reviewed_sources(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let counts: Vec<(u32, u32, u32)> = reviewed
        .iter()
        .map(|s| (s.pages, s.corrected_pages, s.of_pages))
        .collect();
    assert_eq!(counts, [(1, 1, 1)], "the cut reviewed from end to end");
    let again = compared_with(&f, &job, "third");
    assert_eq!(frozen(&f, &again), [(0, 36, "all of it, corrected".into())]);
}

#[test]
fn a_reference_carried_on_gains_the_parts_of_its_own_cut_only() {
    let f = fixture();
    let (job, source) = transcribed(&f, 36, &[HALVES]);
    review(&f, &job, source, 0, 0, Some("alpha, corrected"));
    // A comparison whose new model cut the recording otherwise.
    let first = compared_with(&f, &job, "second");
    assert_eq!(frozen(&f, &first), [(0, 18, "alpha, corrected".into())]);
    store_parts(&f, &first, 0, source, HALVES);
    let thirds: &[Read<'_>] = &[
        (0, 12, Some("alpha, corr")),
        (12, 24, Some("ected")),
        (24, 36, Some("gamma")),
    ];
    store_parts(&f, &first, 1, source, thirds);
    assert_eq!(
        f.engine
            .compare(first.id, source)
            .map(|r| r.scores[1].unscored_pages)
            .ok(),
        Some(Some(1))
    );

    // Its second part is not the reference's second: marked reviewed, it is no part of it.
    review(&f, &first, source, 1, 1, None);
    let second = compared_with(&f, &first, "third");
    assert_eq!(frozen(&f, &second), [(0, 18, "alpha, corrected".into())]);

    // The rest of the recording as the earlier job cut it: the reference is whole, and the new
    // model scored over all of it, against what was corrected first.
    review(&f, &first, source, 0, 1, Some("gamma, corrected"));
    let third = compared_with(&f, &first, "fourth");
    let all = [
        (0, 18, "alpha, corrected".to_string()),
        (18, 36, "gamma, corrected".to_string()),
    ];
    assert_eq!(frozen(&f, &third), all);
    let scores = compared(&f, &first, source).scores;
    assert_eq!(
        (scores[0].scored_pages, scores[0].whole_documents),
        (2, Some(0))
    );
    assert_eq!(
        (scores[1].scored_pages, scores[1].whole_documents),
        (2, Some(1))
    );
    assert_eq!(scores[1].unscored_pages, Some(0));
}

#[test]
fn a_frozen_reference_is_never_replaced_by_a_part_that_holds_its_minutes() {
    let f = fixture();
    let (job, source) = transcribed(&f, 36, &[HALVES]);
    review(&f, &job, source, 0, 0, Some("alpha, corrected"));
    let first = compared_with(&f, &job, "second");
    store_parts(&f, &first, 0, source, HALVES);
    store_parts(&f, &first, 1, source, &[(0, 36, Some("alpha gamma"))]);
    // The new model's text marked reviewed in the comparison: half of it was corrected before.
    review(&f, &first, source, 1, 0, None);
    let scores = compared(&f, &first, source).scores;
    assert_eq!((scores[1].cer, scores[1].scored_pages), (None, 0));
    assert_eq!(scores[1].unscored_pages, Some(1));
    assert_eq!(scores[0].scored_pages, 1, "the earlier model's own part");
}

/// The parts the list of what to check says two set-ups read otherwise, as their set-up's place
/// in the job and their number.
fn disagreeing(f: &Fixture, job: &Job, source: SourceId) -> Vec<(usize, Option<u32>)> {
    let targets = job.setups.iter().map(|setup| ReviewTarget {
        document_id: DocumentId::new(),
        document: "Entretien".into(),
        job_id: job.id,
        source_id: source,
        setup_id: setup.id,
        preferred: false,
    });
    let queue = f
        .engine
        .review_queue(&ReviewScope {
            documents: 1,
            targets: targets.collect(),
            ..ReviewScope::default()
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let at = |id| job.setups.iter().position(|s| s.id == id);
    queue
        .items
        .iter()
        .filter(|item| {
            let read_otherwise = |s: &Signal| matches!(s, Signal::Disagrees { .. });
            item.signals.iter().any(read_otherwise)
        })
        .map(|item| (at(item.setup_id).unwrap_or(usize::MAX), item.index))
        .collect()
}

#[test]
fn what_to_check_sets_side_by_side_the_same_minutes_only() {
    let f = fixture();
    // The same words from end to end: no part of one is a part of the other.
    let (job, source) = transcribed(&f, 24, &[ONE, TWO]);
    assert_eq!(disagreeing(&f, &job, source), []);

    // The last twelve minutes are one part of both, the third of one and the second of the
    // other: they were read otherwise there, and nowhere else.
    let f = fixture();
    let thirds: &[Read<'_>] = &[
        (0, 12, Some("alpha")),
        (12, 24, Some("beta")),
        (24, 36, Some("gamma")),
    ];
    let halves: &[Read<'_>] = &[(0, 24, Some("alpha beta")), (24, 36, Some("delta"))];
    let (job, source) = transcribed(&f, 36, &[thirds, halves]);
    assert_eq!(disagreeing(&f, &job, source), [(0, Some(2)), (1, Some(1))]);
}
