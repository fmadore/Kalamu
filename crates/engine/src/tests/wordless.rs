//! A transcript that says nothing for minutes (#687): told in the review, in the queue and by
//! `kalamu-cli`, whatever the model, since the recording may not be silent there.

use kalamu_core::timed::Wordless;
use kalamu_core::{
    Correction, CutReason, DocumentId, ResultWarning, ReviewQueue, ReviewScope, ReviewTarget,
    Signal,
};

use super::corrected_lines::{Line, correction, part_read, segments};
use super::subtitles::{Subtitles, subtitles};
use super::*;
use crate::Warned;

const MIN: u64 = 60_000;

/// Its second line is followed by three minutes of nothing, and its last by most of a minute.
const PART: [Line<'_>; 4] = [
    (1_000, 4_000, "Speaker 1", "Et votre père, que faisait-il ?"),
    (4_500, 4 * MIN, "Speaker 2", "Il était tailleur."),
    (7 * MIN, 7 * MIN + 3_000, "Speaker 1", "Au marché ?"),
    (
        9 * MIN + 10_000,
        9 * MIN + 12_000,
        "Speaker 2",
        "Au marché.",
    ),
];

fn answer(lines: &[Line<'_>]) -> ProcessOutput {
    let text: Vec<&str> = lines.iter().map(|line| line.3).collect();
    ProcessOutput {
        text: text.join("\n"),
        segments: segments(lines),
        ..ProcessOutput::default()
    }
}

fn shown(t: &Subtitles, job: &Job, index: usize) -> Vec<Wordless> {
    let views = t.engine.source_pieces(job.id, job.sources[0].id);
    let views = views.unwrap_or_else(|e| panic!("{e}"));
    views[index].wordless.clone()
}

fn queue(t: &Subtitles, job: &Job) -> ReviewQueue {
    let target = ReviewTarget {
        document_id: DocumentId::new(),
        document: "Video".into(),
        job_id: job.id,
        source_id: job.sources[0].id,
        setup_id: job.setups[0].id,
        preferred: false,
    };
    let scope = ReviewScope {
        documents: 1,
        targets: vec![target],
        ..Default::default()
    };
    let queue = t.engine.review_queue(&scope);
    queue.unwrap_or_else(|e| panic!("{e}"))
}

fn keep(t: &Subtitles, kept: Correction) -> Vec<Wordless> {
    let kept = t.engine.save_correction_shown(kept);
    kept.unwrap_or_else(|e| panic!("{e}")).wordless
}

#[tokio::test]
async fn minutes_without_a_word_are_told_until_the_part_is_reviewed() {
    let t = subtitles();
    let job = t.transcript().await;
    part_read(&t, &job, 0, answer(&PART[..1]));
    part_read(&t, &job, 1, answer(&PART));

    // A line closed where the next begins has said its three words long before.
    let stretches = shown(&t, &job, 1);
    assert_eq!(stretches.len(), 2, "{stretches:?}");
    assert!(stretches[0].from_ms < 10_000 && stretches[0].to_ms == 7 * MIN);
    assert_eq!(stretches[1].to_ms, 9 * MIN + 10_000);
    // The end of a part whose length is known, too.
    let first = shown(&t, &job, 0);
    assert_eq!((first.len(), first[0].to_ms), (1, 10 * MIN));

    let warned = || -> Vec<(u32, Warned)> {
        let warnings = t.engine.job_warnings(job.id).unwrap_or_default();
        warnings.into_iter().map(|w| (w.index, w.warning)).collect()
    };
    assert_eq!(
        warned(),
        [
            (0, Warned::Wordless(first)),
            (1, Warned::Wordless(stretches.clone())),
        ]
    );

    // The queue says how many and where the longest begins in the recording.
    let listed = queue(&t, &job);
    assert_eq!(listed.counts.reasons.wordless, 2);
    let signal = Signal::Wordless {
        stretches: 2,
        longest_ms: stretches[0].lasts_ms(),
        from_ms: 10 * MIN + stretches[0].from_ms,
    };
    assert_eq!(listed.items[1].signals[0], signal);

    // Corrected, it still says nothing there; reviewed, nobody has to listen again.
    let text = "Et votre père, que faisait-il ?\nIl était tailleur.\nAu marché ?\nOui, au marché.";
    let mut kept = correction(&job, 1, text);
    kept.reviewed = false;
    assert_eq!(keep(&t, kept.clone()), stretches);
    kept.reviewed = true;
    assert!(keep(&t, kept).is_empty() && shown(&t, &job, 1).is_empty());
    assert_eq!(warned().len(), 1);
    let listed = queue(&t, &job);
    assert!(!listed.items[1].open && listed.items[1].signals == [signal]);
}

#[tokio::test]
async fn odd_times_are_told_alone_and_an_answer_cut_off_says_why() {
    let t = subtitles();
    let job = t.transcript().await;
    part_read(
        &t,
        &job,
        0,
        ProcessOutput {
            warnings: vec![ResultWarning::BadTimestamps],
            truncated: true,
            cut_reason: CutReason::Filter,
            ..answer(&PART)
        },
    );
    assert!(shown(&t, &job, 0).is_empty());
    assert_eq!(queue(&t, &job).counts.reasons.wordless, 0);
    let warnings = t.engine.job_warnings(job.id).unwrap_or_default();
    let warnings: Vec<Warned> = warnings.into_iter().map(|w| w.warning).collect();
    assert_eq!(
        warnings,
        [
            Warned::CutOff(CutReason::Filter),
            Warned::Answer(ResultWarning::BadTimestamps),
        ]
    );
}
