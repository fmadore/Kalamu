//! Workflow runs: extraction then analysis, each step a job; a review or failed pieces holding
//! the next step until the researcher goes on; unchanged steps read again from the cache; at
//! launch nothing is sent without the researcher; definitions that cannot run refused.

use kalamu_core::{
    CollectionId, Correction, ProjectError, ProjectId, ProjectStore, RunId, RunStatus, StepInput,
    StepState, WorkflowError,
};
use kalamu_projects::Projects;
use kalamu_prompts::{Pipeline, Workflow, WorkflowStep};

use super::*;

fn pipeline(name: &str, task: Task, model: &str, preset: Option<&str>) -> Pipeline {
    Pipeline {
        id: String::new(),
        name: name.into(),
        task,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: model.into(),
            preset_id: preset.map(Into::into),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        formats: vec![ExportFormat::Txt, ExportFormat::Json],
        destination: OutputDestination::BesideSources,
        updated_at: Timestamp(0),
    }
}

/// Extract the text, then list the people and places in it.
pub(super) fn extract_then_analyse(review: bool, analyst: &str) -> Workflow {
    Workflow {
        id: "workflow-1".into(),
        name: "Registers".into(),
        version: 2,
        steps: vec![
            WorkflowStep {
                pipeline: pipeline("Extract", Task::TextExtraction, "fake-model", None),
                input: StepInput::Sources,
                review,
            },
            WorkflowStep {
                pipeline: pipeline(
                    "People and places",
                    Task::Analysis,
                    analyst,
                    Some("analysis.entities"),
                ),
                input: StepInput::Step { step: 0 },
                review: false,
            },
        ],
        updated_at: Timestamp(0),
    }
}

impl Fixture {
    /// Starts a run and waits until it no longer runs on its own: finished, or waiting for the
    /// researcher.
    pub(super) async fn run_workflow(
        &self,
        workflow: Workflow,
        sources: Vec<SourceFile>,
    ) -> RunView {
        self.run_from(workflow, sources, None, None).await
    }

    /// As [`Fixture::run_workflow`], for a run started from a project, in one of its
    /// collections.
    async fn run_from(
        &self,
        workflow: Workflow,
        sources: Vec<SourceFile>,
        project: Option<ProjectId>,
        collection: Option<CollectionId>,
    ) -> RunView {
        let events = self.engine.subscribe();
        let run = self
            .engine
            .start_run(StartRun {
                workflow,
                name: "Registre".into(),
                sources,
                project,
                collection,
            })
            .unwrap_or_else(|e| panic!("start run: {e}"));
        self.settle(run.id, events).await
    }

    async fn settle(
        &self,
        id: RunId,
        mut events: tokio::sync::broadcast::Receiver<ProgressEvent>,
    ) -> RunView {
        loop {
            let view = self.engine.run_view(id).unwrap_or_else(|e| panic!("{e}"));
            if view.status != RunStatus::Running {
                return view;
            }
            match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
                Ok(Ok(_)) => {}
                other => panic!("the run did not settle: {other:?} {view:?}"),
            }
        }
    }

    fn provenance(&self, name: &str) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(self.dir.path().join(name)).unwrap_or_default())
            .unwrap_or_default()
    }
}

pub(super) fn job_of(view: &RunView, step: usize) -> JobId {
    view.steps[step]
        .job
        .as_ref()
        .map(|j| j.id)
        .unwrap_or_else(|| panic!("step {step} has no job: {view:?}"))
}

fn states(view: &RunView) -> Vec<StepState> {
    view.steps.iter().map(|s| s.state).collect()
}

/// A text added to its project before Kalamu kept how it is read is read with its accents by a
/// workflow's steps, as by a new job.
#[tokio::test]
async fn a_text_added_before_is_read_in_full_by_a_workflow() {
    let f = fixture();
    let path = f.dir.path().join("lettre.txt");
    std::fs::write(&path, b"N\xe9 \xe0 S\xe9gou").unwrap_or_else(|e| panic!("{e}"));
    let mut source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    source.read_as = None;
    let mut workflow = extract_then_analyse(false, "fake-model");
    workflow.steps.remove(0);
    workflow.steps[0].input = StepInput::Sources;
    let view = f.run_workflow(workflow, vec![source]).await;
    let read = f.fake.read.lock().unwrap_or_else(|p| p.into_inner());
    assert_eq!(*read, ["Né à Ségou"]);
    assert_eq!(
        view.run.sources[0].read_as,
        Some(kalamu_core::TextReading::Windows1252)
    );
}

#[tokio::test]
async fn a_workflow_extracts_then_analyses_the_text_it_extracted() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 2);
    let view = f
        .run_workflow(
            extract_then_analyse(false, "fake-model"),
            vec![scan.clone()],
        )
        .await;
    assert_eq!(view.status, RunStatus::Finished, "{view:?}");
    assert_eq!(states(&view), [StepState::Done, StepState::Done]);
    assert_eq!(f.fake.calls(), 3, "two pages, then one analysis");

    let extraction = f
        .engine
        .job(job_of(&view, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    let analysis = f
        .engine
        .job(job_of(&view, 1))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(extraction.name, "Registre · Extract");
    assert_eq!(extraction.sources[0].id, scan.id);
    let from = analysis.sources[0]
        .derived_from
        .clone()
        .unwrap_or_else(|| panic!("the analysis reads a snapshot"));
    assert_eq!((from.job_id, from.source_id), (extraction.id, scan.id));
    let read = f
        .fake
        .read
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(read[0].contains("fake-model page 2"), "{read:?}");

    // Each step writes its files, and the analysis's provenance places it in the run.
    assert!(f.dir.path().join("registre.txt").is_file());
    let provenance = f.provenance("registre.analysis.provenance.json");
    let workflow = &provenance["workflow"];
    assert_eq!(workflow["run_id"], view.run.id.to_string());
    assert_eq!(workflow["name"], "Registers");
    assert_eq!(
        (workflow["version"].as_u64(), workflow["step"].as_u64()),
        (Some(2), Some(2))
    );
    assert_eq!(workflow["reads"], 1);
    assert!(workflow.get("approval").is_none(), "nothing was asked");
    assert_eq!(
        provenance["source"]["derived_from"]["job_id"],
        extraction.id.to_string()
    );
    let first = f.provenance("registre.provenance.json");
    assert_eq!(first["workflow"]["step"], 1);
    assert!(first["workflow"].get("reads").is_none());
}

#[tokio::test]
async fn a_review_holds_the_next_step_which_then_reads_the_corrections() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 2);
    let view = f
        .run_workflow(extract_then_analyse(true, "fake-model"), vec![scan])
        .await;
    assert_eq!(view.status, RunStatus::NeedsYou);
    assert_eq!(states(&view), [StepState::Review, StepState::Waiting]);
    assert!(
        view.steps[1].job.is_none(),
        "nothing starts before the review"
    );
    assert!(matches!(
        f.engine.approve_step(view.run.id, 1),
        Err(EngineError::StepNotFinished)
    ));

    let extraction = f
        .engine
        .job(job_of(&view, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    // The job's page knows it waits for its review.
    let step = f
        .engine
        .job_step(extraction.id)
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("a step"));
    assert_eq!(
        (step.step, step.view.steps[0].state),
        (0, StepState::Review)
    );
    f.engine
        .save_correction(Correction {
            job_id: extraction.id,
            setup_id: extraction.setups[0].id,
            source_id: extraction.sources[0].id,
            index: 0,
            text: Some("Registre des baptêmes, 1755.".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let events = f.engine.subscribe();
    f.engine
        .approve_step(view.run.id, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = f.settle(view.run.id, events).await;
    assert_eq!(states(&view), [StepState::Done, StepState::Done]);
    let read = f
        .fake
        .read
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(read[0].contains("Registre des baptêmes, 1755."), "{read:?}");

    let approval = &f.provenance("registre.analysis.provenance.json")["workflow"]["approval"];
    assert_eq!(approval["partial"], false);
    assert!(approval["at"].as_i64().is_some_and(|at| at > 0));
}

#[tokio::test]
async fn pages_not_read_hold_the_next_step_until_the_researcher_goes_on() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 3);
    f.fake.fail(2, vec![ProviderError::blocked("refused")]);
    let view = f
        .run_workflow(extract_then_analyse(false, "fake-model"), vec![scan])
        .await;
    assert_eq!(states(&view), [StepState::Attention, StepState::Waiting]);
    let events = f.engine.subscribe();
    f.engine
        .approve_step(view.run.id, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = f.settle(view.run.id, events).await;
    assert_eq!(view.status, RunStatus::Finished);
    assert_eq!(states(&view), [StepState::DoneWithErrors, StepState::Done]);
    let provenance = f.provenance("registre.analysis.provenance.json");
    assert_eq!(provenance["workflow"]["approval"]["partial"], true);
    assert_eq!(
        provenance["source"]["derived_from"]["missing"],
        serde_json::json!([2]),
        "the page not read is named"
    );
}

#[tokio::test]
async fn a_step_that_could_not_start_starts_once_its_input_is_read() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 1);
    f.fake.fail(1, vec![ProviderError::blocked("refused")]);
    let view = f
        .run_workflow(extract_then_analyse(false, "fake-model"), vec![scan])
        .await;
    // Going on with no page read: the next step has no text, and says so.
    f.engine
        .approve_step(view.run.id, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = f
        .engine
        .run_view(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(view.steps[1].job.is_none());
    assert!(view.run.steps[1].progress.error.is_some());

    // The page read on a retry: the step starts after all.
    let events = f.engine.subscribe();
    f.engine
        .retry_failed(job_of(&view, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    let view = f.settle(view.run.id, events).await;
    assert_eq!(view.status, RunStatus::Finished, "{view:?}");
    assert!(view.run.steps[1].progress.error.is_none());
}

#[tokio::test]
async fn a_step_job_is_recorded_with_its_step_or_not_at_all() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 1);
    let view = f
        .run_workflow(extract_then_analyse(true, "fake-model"), vec![scan.clone()])
        .await;
    let job = crate::setup::build_job(
        "Orphan".into(),
        Task::Analysis,
        vec![scan],
        Vec::new(),
        Default::default(),
        Default::default(),
    );
    let progress = kalamu_core::StepProgress {
        job_id: Some(job.id),
        ..Default::default()
    };
    // A step the run does not have: neither the job nor the progress is kept.
    assert!(
        f.store
            .create_step_job(&job, view.run.id, 9, &progress)
            .is_err()
    );
    assert!(f.store.job(job.id).is_err());
}

#[tokio::test]
async fn running_again_pays_only_for_the_steps_that_changed() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 2);
    f.run_workflow(
        extract_then_analyse(false, "fake-model"),
        vec![scan.clone()],
    )
    .await;
    assert_eq!(f.fake.calls(), 3);

    let again = f
        .run_workflow(
            extract_then_analyse(false, "fake-model"),
            vec![scan.clone()],
        )
        .await;
    assert_eq!(again.status, RunStatus::Finished);
    assert_eq!(
        f.fake.calls(),
        3,
        "the same run again is read from the cache"
    );

    let other = f
        .run_workflow(extract_then_analyse(false, "other-model"), vec![scan])
        .await;
    assert_eq!(other.status, RunStatus::Finished);
    assert_eq!(f.fake.calls(), 4, "only the analysis, whose model changed");
}

#[tokio::test]
async fn recovering_one_run_leaves_other_ready_runs_alone() {
    let f = fixture();
    let mut ids = Vec::new();
    for name in ["first.pdf", "second.pdf"] {
        let view = f
            .run_workflow(
                extract_then_analyse(true, "fake-model"),
                vec![f.pdf(name, 2)],
            )
            .await;
        let mut progress = view.run.steps[0].progress.clone();
        progress.approval = Some(kalamu_core::Approval {
            at: Timestamp::now(),
            partial: false,
        });
        f.store
            .set_step_progress(view.run.id, 0, &progress)
            .unwrap_or_else(|e| panic!("{e}"));
        ids.push(view.run.id);
    }
    f.engine
        .resume_run(ids[0])
        .unwrap_or_else(|e| panic!("{e}"));
    let made = |id| {
        f.engine
            .run_view(id)
            .unwrap_or_else(|e| panic!("{e}"))
            .steps[1]
            .job
            .is_some()
    };
    assert!(made(ids[0]));
    assert!(!made(ids[1]));
}

#[tokio::test]
async fn at_launch_a_step_made_ready_is_not_started_without_the_researcher() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 2);
    let view = f
        .run_workflow(extract_then_analyse(true, "fake-model"), vec![scan])
        .await;
    // The approval was recorded just as the app closed, before the next step was made.
    let mut progress = view.run.steps[0].progress.clone();
    progress.approval = Some(kalamu_core::Approval {
        at: Timestamp::now(),
        partial: false,
    });
    f.store
        .set_step_progress(view.run.id, 0, &progress)
        .unwrap_or_else(|e| panic!("{e}"));

    f.engine.resume_runs().unwrap_or_else(|e| panic!("{e}"));
    let view = f
        .engine
        .run_view(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(states(&view), [StepState::Done, StepState::Paused]);
    assert_eq!(view.status, RunStatus::NeedsYou);
    let analysis = job_of(&view, 1);
    assert_eq!(f.fake.calls(), 2, "nothing sent at launch");
    f.engine.resume_runs().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        f.engine.run_view(view.run.id).map(|v| job_of(&v, 1)).ok(),
        Some(analysis),
        "a step is made once"
    );

    assert_eq!(f.run(analysis).await, JobStatus::Completed);
    let view = f
        .engine
        .run_view(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(view.status, RunStatus::Finished);
}

#[tokio::test]
async fn a_workflow_that_cannot_run_is_refused_before_anything_is_sent() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 1);
    let start = |workflow| {
        f.engine.start_run(StartRun {
            workflow,
            name: String::new(),
            sources: vec![scan.clone()],
            project: None,
            collection: None,
        })
    };
    let mut forward = extract_then_analyse(false, "fake-model");
    forward.steps[0].input = StepInput::Step { step: 1 };
    assert!(matches!(
        start(forward),
        Err(EngineError::Workflow(WorkflowError::NotEarlier { step: 1 }))
    ));
    let mut unknown = extract_then_analyse(false, "fake-model");
    unknown.steps[1].pipeline.setups[0].provider = ProviderId::new("nowhere");
    let refused = start(unknown);
    assert!(
        matches!(&refused, Err(EngineError::Step { step: 2, source }) if matches!(**source, EngineError::UnknownProvider(_))),
        "{refused:?}"
    );
    // A transcription does not read scans.
    let mut audio = extract_then_analyse(false, "fake-model");
    audio.steps[0].pipeline.task = Task::AudioTranscription;
    assert!(matches!(
        start(audio),
        Err(EngineError::Step { step: 1, .. })
    ));
    assert!(f.engine.run_views().unwrap_or_default().is_empty());
    assert_eq!(f.fake.calls(), 0);
}

#[tokio::test]
async fn a_cancelled_run_starts_no_further_step() {
    let f = fixture();
    let scan = f.pdf("registre.pdf", 1);
    let view = f
        .run_workflow(extract_then_analyse(true, "fake-model"), vec![scan])
        .await;
    f.engine
        .cancel_run(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    f.engine
        .approve_step(view.run.id, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    let view = f
        .engine
        .run_view(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(view.status, RunStatus::Stopped);
    assert_eq!(view.steps[1].state, StepState::Cancelled);
    assert!(view.steps[1].job.is_none());

    // Forgetting the run keeps its jobs.
    let extraction = job_of(&view, 0);
    f.engine
        .delete_run(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(f.engine.job(extraction).is_ok());
    assert!(f.engine.run_views().unwrap_or_default().is_empty());
}

#[tokio::test]
async fn a_workflow_runs_on_the_text_of_an_earlier_job() {
    let f = fixture();
    let extraction = f.new_job(vec![f.pdf("registre.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(extraction.id).await, JobStatus::Completed);
    let texts = f
        .engine
        .snapshot(extraction.id, extraction.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let calls = f.fake.calls();

    // A workflow that reads scans first cannot start on text, and says which step.
    assert!(matches!(
        f.engine.start_run(StartRun {
            workflow: extract_then_analyse(false, "fake-model"),
            name: String::new(),
            sources: texts.clone(),
            project: None,
            collection: None,
        }),
        Err(EngineError::Step { step: 1, .. })
    ));

    let mut analyse = extract_then_analyse(false, "fake-model");
    analyse.steps.remove(0);
    analyse.steps[0].input = StepInput::Sources;
    let view = f.run_workflow(analyse, texts).await;
    assert_eq!(view.status, RunStatus::Finished);
    assert_eq!(f.fake.calls(), calls + 1, "the text is not read again");
    let analysis = f
        .engine
        .job(job_of(&view, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        analysis.sources[0].derived_from.as_ref().map(|d| d.job_id),
        Some(extraction.id)
    );
}

/// A run started from a project has each step's job tied to the project's documents by the
/// engine, which made it, whoever follows the run (#654): one more step does not depend on an
/// event being heard, nor on the collection the run was started from being there still. A document
/// taken out of that collection meanwhile stays out of it.
#[tokio::test]
async fn each_step_of_a_projects_run_is_tied_to_its_documents() {
    let f = fixture();
    let projects = Projects::new(f.store.clone(), f.store.clone());
    f.engine.set_source_documents(Arc::new(projects.clone()));
    let ok = |e: ProjectError| -> ! { panic!("{e}") };
    let project = projects.create("Archives", "").unwrap_or_else(|e| ok(e)).id;
    let registers = projects
        .create_collection(project, "Registers")
        .unwrap_or_else(|e| ok(e))
        .id;
    let scan = f.pdf("registre.pdf", 2);
    let documents = projects
        .add_documents(project, vec![scan.clone()], Some(registers))
        .unwrap_or_else(|e| ok(e));
    let tied = |job: JobId| -> Vec<kalamu_core::DocumentId> {
        let links = f.store.links(project).unwrap_or_else(|e| panic!("{e}"));
        links
            .iter()
            .filter(|l| l.job_id == job)
            .map(|l| l.document_id)
            .collect()
    };

    let workflow = extract_then_analyse(true, "fake-model");
    let view = f
        .run_from(workflow, vec![scan.clone()], Some(project), Some(registers))
        .await;
    assert_eq!(states(&view), [StepState::Review, StepState::Waiting]);
    assert_eq!(tied(job_of(&view, 0)), documents);

    // Two runs waiting for their review: the document is taken out of the collection before one
    // goes on, the collection deleted before the other does.
    let workflow = extract_then_analyse(true, "fake-model");
    let other = f
        .run_from(workflow, vec![scan], Some(project), Some(registers))
        .await;
    let go_on = async |run: RunId| {
        let events = f.engine.subscribe();
        f.engine
            .approve_step(run, 0)
            .unwrap_or_else(|e| panic!("{e}"));
        let view = f.settle(run, events).await;
        assert_eq!(states(&view), [StepState::Done, StepState::Done]);
        assert_eq!(
            tied(job_of(&view, 1)),
            documents,
            "the text read from the document is no document of its own"
        );
    };
    projects
        .remove_from_collection(project, registers, &documents)
        .unwrap_or_else(|e| ok(e));
    go_on(other.run.id).await;
    let members = f.store.members(project).unwrap_or_else(|e| panic!("{e}"));
    assert!(members.is_empty(), "{members:?}");
    projects
        .delete_collection(project, registers)
        .unwrap_or_else(|e| ok(e));
    go_on(view.run.id).await;
}

/// What the engine asked of the projects, which answer that they cannot.
#[derive(Default)]
struct Refusing(Mutex<Vec<(ProjectId, JobId, Option<CollectionId>)>>);

impl SourceDocuments for Refusing {
    fn documents(
        &self,
        _job: JobId,
        _source: SourceId,
    ) -> Result<Vec<kalamu_core::provenance::ProvenanceDocument>, StoreError> {
        Ok(Vec::new())
    }

    fn tie(
        &self,
        project: ProjectId,
        job: JobId,
        collection: Option<CollectionId>,
    ) -> Result<(), ProjectError> {
        let mut asked = self.0.lock().unwrap_or_else(|p| p.into_inner());
        asked.push((project, job, collection));
        Err(ProjectError::NotFound)
    }
}

/// Each step's tie is asked once, as its job is made, so a job the researcher takes out of the
/// project stays out; one that cannot be tied (the project deleted meanwhile) runs all the same.
#[tokio::test]
async fn a_steps_tie_is_asked_once_and_a_step_not_tied_runs_all_the_same() {
    let f = fixture();
    let projects = Arc::new(Refusing::default());
    f.engine.set_source_documents(projects.clone());
    let (project, collection) = (ProjectId::new(), CollectionId::new());
    let scan = f.pdf("registre.pdf", 2);
    let workflow = extract_then_analyse(false, "fake-model");
    let view = f
        .run_from(workflow, vec![scan], Some(project), Some(collection))
        .await;
    assert_eq!(states(&view), [StepState::Done, StepState::Done]);
    f.engine
        .resume_run(view.run.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let asked = projects.0.lock().unwrap_or_else(|p| p.into_inner());
    let steps = [(0, Some(collection)), (1, None)];
    assert_eq!(
        *asked,
        steps.map(|(step, collection)| (project, job_of(&view, step), collection))
    );
}
