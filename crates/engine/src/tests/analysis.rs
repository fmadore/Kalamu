//! An analysis: each document read once, corrections replacing its answers, and an answer
//! left empty asked again with more thinking.

use super::*;

#[tokio::test]
async fn an_analysis_reads_each_document_once_and_corrections_replace_its_answers() {
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 3);
    let job = f
        .engine
        .create_job(NewJob {
            name: "Places".into(),
            task: Task::Analysis,
            sources: vec![source.clone()],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: Some("analysis.entities".into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt, ExportFormat::Csv],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        job.setups[0].prompt.schema.is_some(),
        "the fields are frozen into the job"
    );
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 1, "one call for the whole document");
    let txt =
        std::fs::read_to_string(f.dir.path().join("bulletin.analysis.txt")).unwrap_or_default();
    assert!(txt.contains("Places: Bamako"), "{txt}");

    let mut answers = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default()[0]
        .ai_fields
        .clone();
    let places = answers.iter_mut().find(|a| a.key == "places");
    if let Some(places) = places {
        places.value = FieldValue::List(vec!["Bamako".into(), "Ségou".into()]);
    }
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: source.id,
            index: 0,
            text: None,
            fields: Some(answers),
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.engine.write_outdated().ok(), Some(0));
    let csv =
        std::fs::read_to_string(f.dir.path().join("bulletin.analysis.csv")).unwrap_or_default();
    assert!(csv.contains("Bamako; Ségou"), "{csv}");
    let view = &f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default()[0];
    assert!(
        view.ai_fields
            .iter()
            .any(|a| a.value == FieldValue::List(vec!["Bamako".into()])),
        "the model's answers are kept under the correction"
    );
    assert!(view.corrected_fields.is_some());
}

/// An analysis whose every field comes back empty for a long text is not kept as a success:
/// asked again as any broken answer is, billed, and the piece fails with a reason the
/// researcher can read. A short text may rightly name nobody, and its empty answer is kept.
#[tokio::test]
async fn every_field_empty_for_a_long_text_fails_the_piece_and_a_short_text_passes() {
    let f = fixture();
    f.fake.empty_lists.store(true, Ordering::SeqCst);
    let analyse = |name: &str, words: usize| {
        let path = f.dir.path().join(name);
        std::fs::write(&path, "word ".repeat(words)).unwrap_or_else(|_| panic!("write"));
        let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
        f.engine
            .create_job(NewJob {
                name: "Names".into(),
                task: Task::Analysis,
                sources: vec![source],
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("fake"),
                    model: "fake-model".into(),
                    preset_id: Some("analysis.entities".into()),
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

    let long = analyse("issue.txt", 4_800);
    assert_eq!(f.run(long.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(f.fake.calls(), 3, "asked again up to the attempts allowed");
    let pieces = f.store.pieces(long.id).unwrap_or_default();
    let error = pieces[0].error.clone().unwrap_or_default();
    assert!(error.contains("left every field empty"), "{error}");
    assert!(error.contains("4800 words"), "{error}");
    // Every refused answer was billed and is charged to the piece.
    assert_eq!(f.store.charges(long.id).unwrap_or_default().len(), 3);

    let short = analyse("notice.txt", 200);
    assert_eq!(f.run(short.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 4);
}

/// The fake model as the catalogue would list a reasoning model: `low`, `medium`, `high` and
/// `xhigh`.
fn thinking_fake(f: &Fixture) {
    let mut catalog = kalamu_catalog::Catalog::bundled();
    let mut fake = catalog
        .models
        .iter()
        .find(|m| m.id == "gpt-6.2-sol")
        .cloned()
        .unwrap_or_else(|| panic!("model"));
    fake.provider = ProviderId::new("fake");
    fake.id = "fake-model".into();
    fake.reasoning = Some(kalamu_catalog::Reasoning {
        levels: vec!["low".into(), "medium".into(), "high".into(), "xhigh".into()],
        default: None,
        lowest_first: false,
    });
    fake.inputs = vec!["application/pdf".into(), "text/plain".into()];
    fake.tasks = vec![Task::Analysis];
    catalog.models.push(fake);
    f.engine.set_catalog(catalog);
}

/// An analysis of a long text, on the fake model at the level suggested (`low`).
fn names_of_issue(f: &Fixture, words: usize) -> Job {
    let path = f.dir.path().join("issue.txt");
    std::fs::write(&path, "word ".repeat(words)).unwrap_or_else(|_| panic!("write"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
    f.engine
        .create_job(NewJob {
            name: "Names".into(),
            task: Task::Analysis,
            sources: vec![source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: Some("analysis.entities".into()),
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
}

fn levels_sent(f: &Fixture) -> Vec<Option<String>> {
    f.fake
        .tunings
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .iter()
        .map(|t| t.reasoning.clone())
        .collect()
}

/// An answer left empty at `low` is asked again at `medium`, not the same request again: the
/// answer kept is the one sent at `medium`, and its record says so (GPT-6.2 Sol and the 10 May
/// issue of 5,557 words, 1.10.0-rc2). The set-up keeps the level chosen.
#[tokio::test]
async fn an_answer_left_empty_is_asked_again_with_more_thinking_and_kept_with_its_level() {
    let f = fixture();
    thinking_fake(&f);
    f.fake.empty_at_low.store(true, Ordering::SeqCst);
    let job = names_of_issue(&f, 5_557);
    assert_eq!(job.setups[0].options.reasoning.as_deref(), Some("low"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        levels_sent(&f),
        [Some("low".to_string()), Some("medium".to_string())]
    );
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(pieces[0].status, PieceStatus::Done);
    let key = CacheKey(pieces[0].cache_key.clone().unwrap_or_default());
    let kept = f
        .store
        .cached_result(&key)
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("no result"));
    assert_eq!(
        kept.request,
        [kalamu_core::RequestSetting::new(
            "reasoning.effort",
            "medium"
        )]
    );
    assert!(kept.output.text.contains("Bamako"), "{}", kept.output.text);
    // The empty answer was billed and is charged to the piece, as any refused answer.
    assert_eq!(f.store.charges(job.id).unwrap_or_default().len(), 1);
    // The job keeps the level the researcher chose.
    let stored = f.engine.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(stored.setups[0].options.reasoning.as_deref(), Some("low"));
}

/// Left empty at every level: asked at `medium`, then `high`, never past it, and the failure
/// names the levels tried and suggests another model, not the same again.
#[tokio::test]
async fn an_answer_left_empty_at_every_level_fails_saying_which_were_tried() {
    let f = fixture();
    thinking_fake(&f);
    f.fake.empty_lists.store(true, Ordering::SeqCst);
    let job = names_of_issue(&f, 5_557);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(
        levels_sent(&f),
        [
            Some("low".to_string()),
            Some("medium".to_string()),
            Some("high".to_string())
        ]
    );
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        pieces[0].error.as_deref(),
        Some(
            "The answer did not fit the analysis: the model left every field empty, though the \
             text runs to about 5557 words, even when asked again with more thinking (medium, \
             then high): it may not have read it. Choose another model"
        )
    );
    assert_eq!(f.store.charges(job.id).unwrap_or_default().len(), 3);
}
