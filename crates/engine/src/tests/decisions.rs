//! Quick decisions (#494): a job asks its questions of each page, keeps the probabilities the
//! stand-in gives with each result, resumes without asking a finished page again, asks again
//! when the questions change, and fails a page whose answer does not fit its questions.

use std::collections::BTreeMap;

use kalamu_core::decision::ChoiceOption;
use kalamu_core::{
    Decision, PieceRef, Probabilities, Question, QuestionKind, QuestionSet, SetupOptions,
};

use super::*;

/// Three questions about an archive page: a yes or no, a choice and a scale.
pub(super) fn page_questions() -> QuestionSet {
    let question = |instructions: &str, kind| Question {
        key: String::new(),
        instructions: instructions.into(),
        kind,
    };
    QuestionSet {
        questions: vec![
            question(
                "Is this page handwritten?",
                QuestionKind::YesNo {
                    yes: None,
                    no: None,
                },
            ),
            question(
                "What kind of document is it?",
                QuestionKind::Choice {
                    options: ["letter", "register", "report"]
                        .map(|id| ChoiceOption {
                            id: id.into(),
                            description: String::new(),
                        })
                        .to_vec(),
                },
            ),
            question(
                "How legible is it?",
                QuestionKind::Scale {
                    levels: ["Barely", "In part", "Fully"].map(String::from).to_vec(),
                },
            ),
        ],
    }
}

/// The stand-in's answers to `questions` for a page: yes more likely on even pages, the first
/// option, the top level. `misfit` gives a scale one level too few.
pub(super) fn answers(questions: &QuestionSet, page: u32, misfit: bool) -> Vec<Decision> {
    questions
        .questions
        .iter()
        .map(|q| Decision {
            key: q.key.clone(),
            answer: match &q.kind {
                QuestionKind::YesNo { .. } => Probabilities::YesNo {
                    yes: if page.is_multiple_of(2) { 0.9 } else { 0.2 },
                },
                QuestionKind::Choice { options } => Probabilities::Choice {
                    options: options
                        .iter()
                        .enumerate()
                        .map(|(i, o)| (o.id.clone(), if i == 0 { 0.7 } else { 0.15 }))
                        .collect::<BTreeMap<_, _>>(),
                },
                QuestionKind::Scale { levels } => {
                    let n = if misfit {
                        levels.len() - 1
                    } else {
                        levels.len()
                    };
                    let mut p = vec![0.0; n];
                    if let Some(last) = p.last_mut() {
                        *last = 1.0;
                    }
                    Probabilities::Scale { levels: p }
                }
            },
        })
        .collect()
}

pub(super) fn decision_job(sources: Vec<SourceFile>, questions: QuestionSet) -> NewJob {
    NewJob {
        name: "Pages".into(),
        task: Task::QuickDecision,
        sources,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: None,
            label: None,
            options: SetupOptions {
                questions: Some(questions),
                ..Default::default()
            },
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings {
            formats: vec![ExportFormat::Csv, ExportFormat::Json],
            ..Default::default()
        },
    }
}

fn create(f: &Fixture, sources: Vec<SourceFile>, questions: QuestionSet) -> Job {
    f.engine
        .create_job(decision_job(sources, questions))
        .unwrap_or_else(|e| panic!("create job: {e}"))
}

#[tokio::test]
async fn a_quick_decision_asks_each_page_keeps_its_probabilities_and_resumes() {
    let f = fixture();
    let (bundle, single) = (f.pdf("bundle.pdf", 2), f.pdf("single.pdf", 1));
    f.fake.fail(2, vec![ProviderError::Interrupted]);
    let job = create(&f, vec![bundle.clone(), single], page_questions());

    // Frozen in the set-up: each question keyed from its text, and no prompt sent.
    let setup = &job.setups[0];
    let keys: Vec<&str> = setup
        .options
        .questions
        .as_ref()
        .map(|q| q.questions.iter().map(|q| q.key.as_str()).collect())
        .unwrap_or_default();
    assert_eq!(
        keys,
        [
            "is_this_page_handwritten",
            "what_kind_of_document_is_it",
            "how_legible_is_it"
        ]
    );
    assert!(setup.prompt.text.is_empty() && setup.prompt.user_prompt.is_empty());

    // Stopped part way: the stopped page waits, the others are kept.
    assert_eq!(f.run(job.id).await, JobStatus::Paused);
    assert_eq!(f.fake.calls(), 3);
    let before = f.fake.calls();
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        f.fake.calls(),
        before + 1,
        "only the stopped page is asked again"
    );

    // Each page's probabilities kept with its result, as the stand-in gave them.
    let doc = f
        .engine
        .export_document(&job, setup.id, bundle.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(doc.parts.len(), 2);
    let yes = |part: usize| match doc.parts[part].decisions.first().map(|d| &d.answer) {
        Some(Probabilities::YesNo { yes }) => *yes,
        other => panic!("not a yes or no: {other:?}"),
    };
    assert_eq!((yes(0), yes(1)), (0.2, 0.9));
    assert!(doc.parts.iter().all(|p| p.decisions.len() == 3));

    // The table: one row for the file, the yes taken from its likeliest page.
    let csv = std::fs::read_to_string(f.dir.path().join("bundle.decision.csv"))
        .unwrap_or_else(|e| panic!("{e}"));
    // After the byte-order mark spreadsheets look for.
    let mut lines = csv.trim_start_matches('\u{feff}').lines();
    let headings = lines.next().unwrap_or_default();
    assert!(
        headings.starts_with(
            "file,is_this_page_handwritten,is_this_page_handwritten.yes,is_this_page_handwritten.piece"
        ),
        "{headings}"
    );
    let row = lines.next().unwrap_or_default();
    assert!(row.starts_with("bundle.pdf,yes,0.9000,"), "{row}");
}

#[tokio::test]
async fn changed_questions_are_asked_again_and_the_same_ones_come_from_the_cache() {
    let f = fixture();
    let issue = f.pdf("issue.pdf", 2);
    let first = create(&f, vec![issue.clone()], page_questions());
    assert_eq!(f.run(first.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2);

    // The same questions: read from the cache.
    let again = create(&f, vec![issue.clone()], page_questions());
    assert_eq!(f.run(again.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2, "the same questions are not asked twice");

    // One question's wording changed: every page is asked again.
    let mut changed = page_questions();
    changed.questions[0].instructions = "Is this page written by hand?".into();
    changed.questions[0].key = "is_this_page_handwritten".into();
    let other = create(&f, vec![issue], changed);
    assert_eq!(f.run(other.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 4, "changed questions miss the cache");
}

#[tokio::test]
async fn an_answer_that_does_not_fit_its_questions_fails_the_page() {
    let f = fixture();
    f.fake.misfit.store(true, Ordering::SeqCst);
    let job = create(&f, vec![f.pdf("page.pdf", 1)], page_questions());
    f.run(job.id).await;
    let pieces = f.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Failed), 1);
    let error = pieces[0].error.clone().unwrap_or_default();
    assert!(
        error.contains("\"how_legible_is_it\" gives 2 levels; the question has 3"),
        "{error}"
    );
    // Nothing that does not fit is kept: no result for the page.
    assert!(
        f.store
            .finished_result(&pieces[0])
            .unwrap_or_default()
            .is_none()
    );
}

#[tokio::test]
async fn questions_that_cannot_be_asked_refuse_the_job() {
    let f = fixture();
    let mut set = page_questions();
    set.questions[2].kind = QuestionKind::Scale {
        levels: vec!["Only one".into()],
    };
    match f
        .engine
        .create_job(decision_job(vec![f.pdf("page.pdf", 1)], set))
    {
        Err(e @ EngineError::Questions(_)) => {
            assert_eq!(e.code(), "questions.invalid");
            assert!(e.to_string().contains("a scale needs 2 to 10"), "{e}");
        }
        other => panic!("not refused for its questions: {other:?}"),
    }
    // A quick decision without questions is refused too.
    assert!(matches!(
        f.engine.create_job(decision_job(
            vec![f.pdf("other.pdf", 1)],
            QuestionSet::default()
        )),
        Err(EngineError::Questions(_))
    ));
    assert!(f.store.list_jobs().unwrap_or_default().is_empty());
}

/// Questions are a quick decision's alone: another task's set-up drops them, so its requests
/// and cache keys stay as they were.
#[tokio::test]
async fn another_task_drops_the_questions() {
    let f = fixture();
    let mut new = decision_job(vec![f.pdf("page.pdf", 1)], page_questions());
    new.task = Task::TextExtraction;
    new.output.formats = vec![ExportFormat::Txt];
    let job = f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
    assert!(job.setups[0].options.questions.is_none());
}

/// A decision model's resolution is settled when the job is made: the one chosen when the
/// model offers it, its default otherwise; sent as the request's detail, and none for another
/// task.
#[tokio::test]
async fn the_resolution_is_settled_when_the_job_is_made_and_sent() {
    let f = fixture();
    // Another task's set-up has none.
    let mut new = decision_job(vec![f.pdf("text.pdf", 1)], page_questions());
    new.task = Task::TextExtraction;
    new.output.formats = vec![ExportFormat::Txt];
    new.setups[0].options.resolution = Some("low".into());
    let job = f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
    assert!(job.setups[0].options.resolution.is_none());

    // The bundled Gemini Decision 2, as the stand-in's model.
    let mut catalog = kalamu_catalog::Catalog::bundled();
    let mut model = catalog.decision_models()[0].clone();
    model.0.provider = ProviderId::new("fake");
    model.0.id = "fake-model".into();
    catalog.decision_models.push(model);
    f.engine.set_catalog(catalog);
    for (asked, settled) in [
        (Some("low"), Some("low")),
        (Some("ultra_high"), Some("medium")),
        (None, Some("medium")),
    ] {
        let mut new = decision_job(vec![f.pdf("page.pdf", 1)], page_questions());
        new.setups[0].options.resolution = asked.map(String::from);
        let job = f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            job.setups[0].options.resolution.as_deref(),
            settled,
            "{asked:?}"
        );
    }
    let mut new = decision_job(vec![f.pdf("low.pdf", 1)], page_questions());
    new.setups[0].options.resolution = Some("low".into());
    let job = f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let sent: Vec<Option<String>> = f
        .fake
        .tunings
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .iter()
        .map(|t| t.image_detail.clone())
        .collect();
    assert_eq!(sent, [Some("low".to_string())]);
}

/// Quick decisions on recordings, video files and YouTube links: audio runs as segments, video
/// files run whole (never extracted to audio), YouTube links run whole, and estimates price
/// audio/video minutes without counting them as picture pages.
#[tokio::test]
async fn quick_decision_runs_on_audio_video_and_youtube_and_prices_them() {
    let f = fixture();
    let mp4_path = f.dir.path().join("clip.mp4");
    std::fs::write(&mp4_path, b"ftypisomfakevideo").unwrap_or_else(|e| panic!("{e}"));
    let mut video = kalamu_media::inspect(&mp4_path, None).unwrap_or_else(|e| panic!("{e}"));
    video.duration_ms = Some(120_000); // 2 minutes

    let wav_path = f.dir.path().join("talk.wav");
    // Minimal valid 1-second silent 16kHz mono WAV so inspect/AudioSource work without FFmpeg.
    let mut wav_bytes = Vec::new();
    let data_len: u32 = 32_000;
    wav_bytes.extend_from_slice(b"RIFF");
    wav_bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav_bytes.extend_from_slice(b"WAVEfmt ");
    wav_bytes.extend_from_slice(&16u32.to_le_bytes());
    wav_bytes.extend_from_slice(&1u16.to_le_bytes());
    wav_bytes.extend_from_slice(&1u16.to_le_bytes());
    wav_bytes.extend_from_slice(&16_000u32.to_le_bytes());
    wav_bytes.extend_from_slice(&32_000u32.to_le_bytes());
    wav_bytes.extend_from_slice(&2u16.to_le_bytes());
    wav_bytes.extend_from_slice(&16u16.to_le_bytes());
    wav_bytes.extend_from_slice(b"data");
    wav_bytes.extend_from_slice(&data_len.to_le_bytes());
    wav_bytes.resize(44 + data_len as usize, 0);
    std::fs::write(&wav_path, &wav_bytes).unwrap_or_else(|e| panic!("{e}"));
    let audio = kalamu_media::inspect(&wav_path, None).unwrap_or_else(|e| panic!("{e}"));

    let Some(youtube) =
        kalamu_core::SourceFile::youtube("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
    else {
        panic!("valid youtube link");
    };

    let mut new = decision_job(
        vec![audio.clone(), video.clone(), youtube.clone()],
        page_questions(),
    );
    new.output.destination =
        kalamu_core::OutputDestination::Folder(f.dir.path().display().to_string());
    let job = f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let table = f
        .engine
        .decision_table(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(table.setups.len(), 1);
    assert_eq!(table.setups[0].sources.len(), 3);
    assert_eq!(
        table.setups[0].sources[0].read.pieces[0].piece,
        PieceRef::Segment {
            index: 0,
            start_ms: 0,
            end_ms: 1_000
        }
    );
    assert_eq!(
        table.setups[0].sources[1].read.pieces[0].piece,
        PieceRef::Whole
    );
    assert_eq!(
        table.setups[0].sources[2].read.pieces[0].piece,
        PieceRef::Whole
    );

    // Local video files in quick decisions are whole-source pieces and can still be played back
    // in DecisionReview through piece_audio.
    let video_playback = f
        .engine
        .piece_audio(job.id, job.setups[0].id, video.id, 0, false)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(video_playback.path, video.path);
    assert_eq!(video_playback.start_ms, 0);
    assert_eq!(video_playback.end_ms, 0);
    assert!(video_playback.original);

    // Estimates: 2-minute video on Gemini Decision 2 is priced higher at high than medium,
    // and recording_pieces ignores video files in quick decisions.
    let req = |resolution: &str, sources: Vec<SourceFile>| EstimateRequest {
        task: Task::QuickDecision,
        sources,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("gemini"),
            model: "gemini-decision-2".into(),
            preset_id: None,
            label: None,
            options: SetupOptions {
                questions: Some(page_questions()),
                resolution: Some(resolution.into()),
                ..Default::default()
            },
            merge: None,
        }],
        sample_pages: None,
        sample_spread: false,
    };
    let med = f.engine.estimate(&req("medium", vec![video.clone()]));
    let high = f.engine.estimate(&req("high", vec![video.clone()]));
    assert!(
        med.recording_pieces.is_empty(),
        "videos are not split in quick decisions"
    );
    assert!(
        high.total_usd.unwrap_or(0.0) > med.total_usd.unwrap_or(0.0),
        "high video resolution costs more than medium: {high:?} vs {med:?}"
    );
    // Audio recordings get recording_pieces populated, and YouTube returns unknown total_usd.
    let audio_est = f.engine.estimate(&req("medium", vec![audio]));
    assert_eq!(audio_est.recording_pieces.len(), 1);
    assert!(audio_est.total_usd.is_some_and(|c| c > 0.0));
    let yt_est = f.engine.estimate(&req("medium", vec![youtube]));
    assert!(yt_est.total_usd.is_none());
}
