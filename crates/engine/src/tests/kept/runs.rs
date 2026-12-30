//! A workflow's run made for a kept project with files it did not hold: its first steps make
//! them its documents.

use kalamu_core::{StepInput, Timestamp};
use kalamu_prompts::{Pipeline, Workflow, WorkflowStep};

use super::*;

/// One step, read by the server of the researcher's own.
fn read_on_the_server() -> Workflow {
    let NewJob { setups, output, .. } = on_the_server(Vec::new());
    Workflow {
        id: "local".into(),
        name: "Local reading".into(),
        version: 1,
        steps: vec![WorkflowStep {
            pipeline: Pipeline {
                id: String::new(),
                name: "Extract".into(),
                task: Task::TextExtraction,
                setups,
                settings: JobSettings::default(),
                formats: output.formats,
                destination: output.destination,
                updated_at: Timestamp(0),
            },
            input: StepInput::Sources,
            review: false,
        }],
        updated_at: Timestamp(0),
    }
}

/// What was already sending one of those files stops, as when the file is added to the project or
/// the job linked to it by hand.
#[tokio::test]
async fn a_run_on_new_files_of_a_kept_project_stops_what_was_sending_them() {
    let s = with_server(Reach::ThisComputer, "http://localhost:11434");
    let project = s.projects.list().unwrap_or_default()[0].project.id;
    let path = s.dir.path().join("lettres.pdf");
    std::fs::write(
        &path,
        kalamu_media::sample_pdf(&[(595.0, 842.0); 60], false),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let letters = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));

    // No project holds the letters yet: a company's service may read them.
    let sending = s
        .engine
        .create_job(cloud_job(Task::TextExtraction, vec![letters.clone()]))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut events = s.engine.subscribe();
    s.engine.start(sending.id).unwrap_or_else(|e| panic!("{e}"));
    let next = async |events: &mut tokio::sync::broadcast::Receiver<ProgressEvent>| {
        match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
            Ok(Ok(event)) => event,
            other => panic!("nothing more happened: {other:?}"),
        }
    };
    while !matches!(
        next(&mut events).await,
        ProgressEvent::PieceUpdated {
            status: PieceStatus::Done,
            ..
        }
    ) {}

    s.engine
        .start_run(StartRun {
            workflow: read_on_the_server(),
            name: "Lettres".into(),
            sources: vec![letters],
            project: Some(project),
            collection: None,
        })
        .unwrap_or_else(|e| panic!("every step on this computer: {e}"));
    let status = loop {
        if let ProgressEvent::JobFinished { job_id, status } = next(&mut events).await
            && job_id == sending.id
        {
            break status;
        }
    };
    assert_eq!(status, JobStatus::Paused);
    let left = s.engine.store.pieces(sending.id).unwrap_or_default();
    assert!(count(&left, PieceStatus::Pending) > 0, "stopped part-way");
    refused(s.engine.start(sending.id));
}
