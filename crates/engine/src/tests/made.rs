//! A job as it is made: a source its task does not read refused, and only the formats its
//! task writes kept.

use super::*;

#[test]
fn a_job_is_refused_a_source_its_task_does_not_read() {
    let f = fixture();
    let source = f.pdf("issue.pdf", 1);
    let refused = f.engine.create_job(NewJob {
        name: "Test".into(),
        task: Task::AudioTranscription,
        sources: vec![source],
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
        output: Default::default(),
    });
    assert!(matches!(refused, Err(EngineError::UnsupportedSource(name)) if name == "issue.pdf"));
}

#[test]
fn a_job_keeps_only_the_formats_its_task_writes() {
    let f = fixture();
    let source = f.pdf("issue.pdf", 1);
    let job = f
        .engine
        .create_job(NewJob {
            name: "Test".into(),
            task: Task::TextExtraction,
            sources: vec![source],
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
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(job.output.formats, vec![ExportFormat::Txt]);
}
