//! A YouTube video named by its link on the command line (#476): `run` reads it as New job's
//! *Read a YouTube video* does, with a pipeline of a task that reads videos and its prompt (here
//! the transcript with visual notes), its results in the folder `--out` names; a video has no
//! folder of its own, so a pipeline that writes beside the files is refused it.

use super::*;

const LINK: &str = "https://youtu.be/dQw4w9WgXcQ";

/// *Lectures*: Gemini's transcript with visual notes, as `pipelines new --prompt` saves it.
fn lectures(f: &Folder) {
    let mut pipelines = PipelineLibrary::open(&f.data().join("pipelines")).unwrap();
    pipelines
        .save(Pipeline {
            id: String::new(),
            name: "Lectures".into(),
            task: Task::AudioTranscription,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: MODEL.into(),
                preset_id: Some("audio_transcription.video_visual_notes".into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            formats: vec![ExportFormat::Txt, ExportFormat::Srt],
            destination: OutputDestination::BesideSources,
            updated_at: Timestamp::now(),
        })
        .unwrap();
}

fn asked(out: Option<PathBuf>) -> RunAsked {
    RunAsked {
        pipeline: "lectures".into(),
        files: vec![PathBuf::from(LINK)],
        name: None,
        out,
        ceiling: None,
        allow_send: true,
        ..RunAsked::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_youtube_link_runs_a_pipeline_of_a_task_that_reads_videos() {
    let f = Folder::new();
    lectures(&f);
    let shell = f.shell();
    // A video has no folder of its own to write beside.
    let beside = commands::run(&shell, asked(None), OUT).await;
    assert!(beside.is_err(), "{beside:?}");
    assert_eq!(f.calls(), 0);

    let code = commands::run(&shell, asked(Some(f.results())), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 1);
    let job = shell.engine.jobs().unwrap().pop().unwrap();
    assert_eq!(job.status, JobStatus::Completed);
    let srt = std::fs::read_to_string(f.results().join("youtube-dQw4w9WgXcQ.srt")).unwrap();
    let txt = std::fs::read_to_string(f.results().join("youtube-dQw4w9WgXcQ.txt")).unwrap();
    // The note is kept in the text, and left out of the subtitles.
    assert!(txt.contains("[Visual: a slide titled \"Kankan\"]"), "{txt}");
    assert!(srt.contains("Bonjour.") && !srt.contains("Visual"), "{srt}");
}

/// A list may name a video twice, or in two forms of its link: it is asked for, and paid, once.
#[tokio::test(flavor = "multi_thread")]
async fn a_video_named_twice_is_read_once() {
    let f = Folder::new();
    lectures(&f);
    let shell = f.shell();
    let mut twice = asked(Some(f.results()));
    let whole = "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42s";
    twice.files.extend([whole, LINK].map(PathBuf::from));
    let code = commands::run(&shell, twice, OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 1);
    let job = shell.engine.jobs().unwrap().pop().unwrap();
    assert_eq!(job.source_count, 1);
}
