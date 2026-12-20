//! A YouTube video read from its link, and a recording's speakers named.

use super::*;

#[tokio::test]
async fn a_youtube_video_is_read_from_its_link_once_and_its_address_recorded() {
    let f = fixture();
    let new = |link: &str, destination: OutputDestination| NewJob {
        name: "Video".into(),
        task: Task::AudioTranscription,
        sources: f
            .engine
            .inspect_links(&[link])
            .into_iter()
            .flatten()
            .collect(),
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings {
            formats: vec![ExportFormat::Txt, ExportFormat::Srt],
            destination,
            ..Default::default()
        },
    };
    assert!(matches!(
        f.engine.inspect_links(&["https://vimeo.com/1"]).pop(),
        Some(Err(EngineError::NotYouTube(_)))
    ));
    // A video has no folder of its own to write beside.
    assert!(matches!(
        f.engine.create_job(new(
            "https://youtu.be/dQw4w9WgXcQ",
            OutputDestination::BesideSources
        )),
        Err(EngineError::LinkNeedsFolder)
    ));
    let folder = OutputDestination::Folder(f.dir.path().display().to_string());
    let job = f
        .engine
        .create_job(new("https://youtu.be/dQw4w9WgXcQ", folder.clone()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let srt =
        std::fs::read_to_string(f.dir.path().join("youtube-dQw4w9WgXcQ.srt")).unwrap_or_default();
    assert!(srt.contains("00:01:10,000"), "{srt}");
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("youtube-dQw4w9WgXcQ.provenance.json"))
            .unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(
        provenance["source"]["url"],
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );
    assert!(provenance["source"]["read_at"].is_number());
    // The review times each line from the text, for the links that open the video there.
    let views = f
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_default();
    let starts: Vec<u64> = views[0].segments.iter().map(|s| s.start_ms).collect();
    assert_eq!(starts, vec![5_000, 70_000]);

    // The same video under another form of link comes from the cache.
    let again = f
        .engine
        .create_job(new("https://www.youtube.com/shorts/dQw4w9WgXcQ", folder))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(again.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 1);
}

#[tokio::test]
async fn speaker_names_rename_the_review_and_the_files_but_not_the_output() {
    let f = fixture();
    let source = f.pdf("entretien.pdf", 1);
    // The fake model writes "<model> page 1", so this model's text opens with a speaker label.
    let job = f.new_job(vec![source.clone()], &["Speaker 1:"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    f.engine
        .save_speaker_names(
            job.id,
            SpeakerNames {
                setup_id: job.setups[0].id,
                source_id: source.id,
                names: [("Speaker 1".to_string(), "Imam Traoré".to_string())]
                    .into_iter()
                    .collect(),
                roles: Default::default(),
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.engine.write_outdated().ok(), Some(0));
    let txt = std::fs::read_to_string(f.dir.path().join("entretien.txt")).unwrap_or_default();
    assert!(txt.contains("Imam Traoré: page 1"), "{txt}");
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("entretien.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(
        provenance["renamed_speakers"],
        serde_json::json!(["Speaker 1"]),
        "provenance says which labels were renamed"
    );
    assert!(
        !provenance.to_string().contains("Traoré"),
        "but not the names of the people recorded"
    );
    let views = f
        .engine
        .source_pieces(job.id, source.id)
        .unwrap_or_default();
    assert_eq!(views[0].ai_text.as_deref(), Some("Imam Traoré: page 1"));
    assert_eq!(
        views[0].speaker_names.get("Speaker 1").map(String::as_str),
        Some("Imam Traoré")
    );
    let key = f
        .store
        .pieces(job.id)
        .unwrap_or_default()
        .into_iter()
        .find_map(|p| p.cache_key)
        .unwrap_or_default();
    let stored = f.store.cached_result(&CacheKey(key)).ok().flatten();
    assert_eq!(
        stored.map(|r| r.output.text).as_deref(),
        Some("Speaker 1: page 1"),
        "the model's output keeps its own labels"
    );
}
