//! A recording paired with the transcript a kept project has of it is that project's from then
//! on, as the transcript is: a job sending it stops, and another is refused.

use kalamu_core::ProjectStore;

use super::*;

const SRT: &str = "1\n00:00:01,000 --> 00:00:04,200\nOù êtes-vous né ?\n\n";

/// The transcript of an interview, in the project from the day it was imported.
fn imported(k: &Kept, recording: Option<&SourceFile>) -> Job {
    let path = k.f.dir.path().join("entretien.srt");
    std::fs::write(&path, SRT).unwrap_or_else(|e| panic!("{e}"));
    let job =
        k.f.engine
            .import_captions(CaptionsImport {
                name: String::new(),
                files: vec![CaptionsFile {
                    path: path.display().to_string(),
                    speakers: Vec::new(),
                    recording: recording.map(|r| r.path.clone()),
                }],
                languages: None,
            })
            .unwrap_or_else(|e| panic!("{e}"));
    k.link(job.id);
    job
}

fn cassettes(k: &Kept, count: u8) -> Vec<SourceFile> {
    let cassette = |n: u8| {
        let path = k.f.dir.path().join(format!("cassette {n}.ogg"));
        std::fs::write(&path, [b"OggS-fake-audio-bytes".as_slice(), &[n]].concat())
            .unwrap_or_else(|e| panic!("{e}"));
        let mut source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
        source.duration_ms = Some(60_000);
        source
    };
    (0..count).map(cassette).collect()
}

#[tokio::test]
async fn a_recording_paired_with_a_kept_project_s_transcript_is_sent_no_more() {
    let k = kept();
    k.keep(true);
    let transcript = imported(&k, None);
    k.f.fake.takes_audio.store(true, Ordering::SeqCst);
    k.f.fake.slow_ms.store(20, Ordering::SeqCst);
    let recordings = cassettes(&k, 20);
    let last = recordings[19].clone();
    let job =
        k.f.engine
            .create_job(cloud_job(Task::AudioTranscription, recordings))
            .unwrap_or_else(|e| panic!("{e}"));
    let mut events = k.f.engine.subscribe();
    k.f.engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    while k.f.fake.calls() < 2 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    k.f.engine
        .pair_recording(
            transcript.id,
            transcript.sources[0].id,
            Some(std::path::Path::new(&last.path)),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Paused);
    assert!(k.f.fake.calls() < 20, "stopped part-way");
    refused(k.f.engine.start(job.id));
    refused(
        k.f.engine
            .create_job(cloud_job(Task::AudioTranscription, vec![last.clone()])),
    );

    // Taken away again, the recording is nobody's.
    k.f.engine
        .pair_recording(transcript.id, transcript.sources[0].id, None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(k.f.run(job.id).await, JobStatus::Completed);
}

/// Imported first alone, then once more with its recording: the project's one document of it has
/// the recording as well.
#[tokio::test]
async fn a_recording_that_came_with_a_second_import_is_the_kept_project_s_too() {
    let k = kept();
    k.keep(true);
    k.f.fake.takes_audio.store(true, Ordering::SeqCst);
    let recording = cassettes(&k, 1).remove(0);
    let send = || {
        let job = cloud_job(Task::AudioTranscription, vec![recording.clone()]);
        k.f.engine.create_job(job)
    };
    imported(&k, None);
    assert!(send().is_ok());
    imported(&k, Some(&recording));
    let documents = k.f.store.documents(k.project).unwrap_or_default();
    assert_eq!(documents.len(), 1);
    refused(send());
}
