//! A translation that is, word for word, the text it was made from is pointed out, in the review
//! and by `kalamu-cli`. It is kept: the page may be in the language asked for already.

use kalamu_core::ResultWarning;

use super::subtitles::{Subtitles, subtitles};
use super::*;
use crate::Warned;

/// What each finished page is warned of, in the review and then by `kalamu-cli`, which agree.
fn noticed(t: &Subtitles, job: &Job) -> Vec<Vec<ResultWarning>> {
    let views = job.sources.iter().flat_map(|source| {
        let views = t.engine.source_pieces(job.id, source.id);
        views.unwrap_or_else(|e| panic!("{e}"))
    });
    let shown: Vec<_> = views.map(|view| view.warnings).collect();
    let said = t.engine.job_warnings(job.id);
    let said = said.unwrap_or_else(|e| panic!("{e}")).into_iter();
    let said: Vec<_> = said.map(|w| w.warning).collect();
    let each: Vec<_> = shown
        .iter()
        .flatten()
        .copied()
        .map(Warned::Answer)
        .collect();
    assert_eq!(said, each);
    shown
}

#[tokio::test]
async fn a_text_that_a_translation_gives_back_is_pointed_out() {
    let t = subtitles();
    t.translator.gives_back.store(true, Ordering::SeqCst);
    let file = |name: &str, text: &str| {
        let path = t.dir.path().join(name);
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
    };
    let sources = vec![
        file("letter.txt", &"Reçu votre lettre\ndu 3 mai. ".repeat(10)),
        // The same in English.
        file("date.txt", "Kankan, 3 mai 1957"),
    ];
    let job = t.translation(sources.clone());
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        noticed(&t, &job),
        [vec![ResultWarning::Untranslated], vec![]]
    );

    // Nothing to correct is a good answer.
    let job = t.engine.create_job(NewJob {
        name: "Correction".into(),
        task: Task::TextCorrection,
        sources,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("translator"),
            model: "translator-1".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: job.output.clone(),
    });
    let job = job.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(noticed(&t, &job), [vec![], vec![]]);
}

#[tokio::test]
async fn so_is_a_transcript_given_back_line_by_line() {
    let t = subtitles();
    let transcript = t.transcript().await;
    let said = |start: &str, who: u8| {
        let words = "Nous sommes partis de Kankan avant la saison des pluies.";
        format!("[{start}] Speaker {who}: {words}\n")
    };
    t.correct(
        &transcript,
        0,
        &(said("00:00:05", 1) + &said("00:01:10", 2)),
    );
    let frozen = t.engine.snapshot(transcript.id, transcript.setups[0].id);
    let frozen = frozen.unwrap_or_else(|e| panic!("{e}"));

    let job = t.translation(frozen.clone());
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(noticed(&t, &job), [vec![]]);

    // Asked anew, with a glossary.
    t.translator.gives_back.store(true, Ordering::SeqCst);
    let job = t.translation_with(frozen, Some("Kankan = Kankan"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(noticed(&t, &job), [vec![ResultWarning::Untranslated]]);
}
