//! A YouTube video read for more than its words (#476): an analysis of it (a visual description,
//! a summary) is a job like any other analysis, its video sent as its link, never in a batch;
//! a prompt that cites the text is refused, a video having no words to find; and only a
//! transcription and an analysis read a link.

use kalamu_core::InputKind;

use crate::batched::{AtOnce, Reads, at_once};

use super::*;

const LINK: &str = "https://youtu.be/dQw4w9WgXcQ";

/// A job of `task` on the video, with `preset`, its results in the temporary folder.
fn video_job(f: &Fixture, task: Task, preset: &str) -> NewJob {
    NewJob {
        name: "Video".into(),
        task,
        sources: f
            .engine
            .inspect_links(&[LINK])
            .into_iter()
            .flatten()
            .collect(),
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: Some(preset.into()),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings {
            formats: vec![ExportFormat::Txt, ExportFormat::Json],
            destination: OutputDestination::Folder(f.dir.path().display().to_string()),
            ..Default::default()
        },
    }
}

#[tokio::test]
async fn a_video_is_summarised_as_an_analysis_from_its_link() {
    let f = fixture();
    let job = f
        .engine
        .create_job(video_job(&f, Task::Analysis, "analysis.video_summary"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(job.sources[0].kind, InputKind::YouTube);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    // One call, the video sent as its link and read whole.
    assert_eq!(f.fake.calls(), 1);
    let read = f
        .fake
        .read
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert_eq!(read, ["https://www.youtube.com/watch?v=dQw4w9WgXcQ"]);
    // Written as an analysis's files are, beside the transcripts the same video may have.
    let txt = std::fs::read_to_string(f.dir.path().join("youtube-dQw4w9WgXcQ.analysis.txt"))
        .unwrap_or_default();
    assert!(txt.contains("Main parts"), "{txt}");
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            f.dir
                .path()
                .join("youtube-dQw4w9WgXcQ.analysis.provenance.json"),
        )
        .unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(
        provenance["source"]["url"],
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );
    // A video has no folder of its own, whatever the task.
    let mut beside = video_job(&f, Task::Analysis, "analysis.video_description");
    beside.output.destination = OutputDestination::BesideSources;
    assert!(matches!(
        f.engine.create_job(beside),
        Err(EngineError::LinkNeedsFolder)
    ));
}

#[test]
fn a_prompt_that_cites_the_text_or_a_task_that_reads_pages_is_refused_a_video() {
    let f = fixture();
    // An interview's quotations are found word for word in a text: a video has none.
    assert!(matches!(
        f.engine
            .create_job(video_job(&f, Task::Analysis, "analysis.interview")),
        Err(EngineError::CitedNeedsText(_))
    ));
    assert!(matches!(
        f.engine.create_job(video_job(
            &f,
            Task::TextExtraction,
            "text_extraction.printed"
        )),
        Err(EngineError::UnsupportedSource(_))
    ));
    let rules = f.engine.task_rules();
    let reads_links: Vec<Task> = rules
        .iter()
        .filter(|r| r.sources.contains(&InputKind::YouTube))
        .map(|r| r.task)
        .collect();
    assert_eq!(
        reads_links,
        [
            Task::Analysis,
            Task::AudioTranscription,
            Task::QuickDecision
        ]
    );
}

#[test]
fn a_video_is_never_sent_in_a_batch() {
    let f = fixture();
    let video = f.engine.inspect_links(&[LINK]).into_iter().flatten().next();
    let Some(video) = video else {
        panic!("the link is a video");
    };
    for task in [Task::Analysis, Task::AudioTranscription] {
        assert_eq!(at_once(task, &video, Reads::default()), Some(AtOnce::Link));
    }
    // Its length is known only once it is read: the estimate gives no price.
    let estimate = f.engine.estimate(&EstimateRequest {
        task: Task::Analysis,
        sources: vec![video],
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("gemini"),
            model: "gemini-4-hydrogen".into(),
            preset_id: Some("analysis.video_summary".into()),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        sample_pages: None,
        sample_spread: false,
    });
    assert!(estimate.rows.iter().all(|r| r.estimate.usd.is_none()));
}
