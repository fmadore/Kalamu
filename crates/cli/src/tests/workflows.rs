//! Workflows and their runs from the command line: a workflow saved from a file, copied,
//! exported, imported and deleted; a run started on files and followed to its end, a step's
//! review approved, a step paused at its ceiling resumed without sending again, a run cancelled
//! and deleted; and the refusals `run` makes (consent, a project kept on this computer) made
//! before any run is made.

use std::time::Duration;

use kalamu_core::{FieldAnswer, FieldKind, FieldValue, ProgressEvent, StepInput, StepState};
use kalamu_prompts::{Workflow, WorkflowLibrary, WorkflowStep};

use super::*;
use crate::workflows::{self, runs};

/// Gemini, standing in for every step: reads each page, and answers an analysis's fields once
/// `analyses` lets it.
struct Reader {
    calls: AtomicU32,
    analyses: tokio::sync::Semaphore,
}

#[async_trait::async_trait]
impl Provider for Reader {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let usage = Usage {
            input_tokens: 1_000,
            output_tokens: 100,
            ..Usage::default()
        };
        if let Some(schema) = request.analysis {
            let _turn = self.analyses.acquire().await;
            let fields: Vec<FieldAnswer> = schema
                .fields
                .iter()
                .map(|f| FieldAnswer {
                    key: f.key.clone(),
                    value: match &f.kind {
                        FieldKind::List { .. } => FieldValue::List(vec!["Kankan".into()]),
                        _ => FieldValue::Text("a letter".into()),
                    },
                    reason: None,
                    inferred: None,
                    context: None,
                })
                .collect();
            return Ok(ProcessOutput {
                text: schema.render(&fields),
                fields,
                usage,
                ..ProcessOutput::default()
            });
        }
        Ok(ProcessOutput {
            text: format!("{} read a page", request.model),
            usage,
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// The data folder of [`Folder`] and the provider that reads every step.
pub(super) struct Bench {
    pub(super) f: Folder,
    reader: Arc<Reader>,
}

impl Bench {
    pub(super) fn new() -> Self {
        Self::answering(1)
    }

    /// Answers `analyses` of them at once, none until more are let.
    fn answering(analyses: usize) -> Self {
        Self {
            f: Folder::new(),
            reader: Arc::new(Reader {
                calls: AtomicU32::new(0),
                analyses: tokio::sync::Semaphore::new(analyses),
            }),
        }
    }

    pub(super) fn shell(&self) -> Shell {
        Shell::assemble(
            self.f.data(),
            None,
            Wiring {
                providers: Some(vec![self.reader.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap()
    }

    pub(super) fn calls(&self) -> u32 {
        self.reader.calls.load(Ordering::SeqCst)
    }

    /// Settings with consent to send to Gemini, and these other settings.
    pub(super) fn settings(&self, more: &str) {
        std::fs::create_dir_all(self.f.data()).unwrap();
        std::fs::write(
            self.f.data().join("settings.json"),
            format!(r#"{{ "ai_consent": ["gemini"]{more} }}"#),
        )
        .unwrap();
    }

    /// *Letters* saved as a workflow: its text read, then, when `analyse`, the people and places
    /// in that text listed, a review asked after the reading when `review`.
    pub(super) fn save(&self, analyse: bool, review: bool) -> Workflow {
        let letters = PipelineLibrary::open(&self.f.data().join("pipelines"))
            .unwrap()
            .list()
            .remove(0);
        let mut workflow = Workflow::from_pipeline(letters.clone());
        workflow.name = "Letters, read and listed".into();
        workflow.steps[0].review = review;
        if analyse {
            let mut analysis = letters;
            analysis.name = "People and places".into();
            analysis.task = Task::Analysis;
            analysis.setups[0].preset_id = Some("analysis.entities".into());
            analysis.formats = vec![ExportFormat::Json];
            workflow.steps.push(WorkflowStep {
                pipeline: analysis,
                input: StepInput::Step { step: 0 },
                review: false,
            });
        }
        WorkflowLibrary::open(&self.f.data().join("workflows"))
            .unwrap()
            .save(workflow)
            .unwrap()
    }

    pub(super) fn start(&self, allow_send: bool) -> runs::StartAsked {
        runs::StartAsked {
            workflow: "letters, read and listed".into(),
            files: vec![self.f.letter()],
            name: Some("Dupuis".into()),
            out: Some(self.f.results()),
            allow_send,
            ..runs::StartAsked::default()
        }
    }
}

fn the_run(shell: &Shell) -> kalamu_engine::RunView {
    let mut views = shell.engine.run_views().unwrap();
    assert_eq!(views.len(), 1, "{views:?}");
    views.remove(0)
}

fn states(view: &kalamu_engine::RunView) -> Vec<StepState> {
    view.steps.iter().map(|s| s.state).collect()
}

/// Puts back the only workflow as it was first saved, as its next version.
fn library_as_it_was(shell: &Shell, saved: &Workflow) {
    workflows::library(shell)
        .unwrap()
        .save(saved.clone())
        .unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_workflow_is_saved_from_a_file_copied_exported_imported_and_deleted() {
    let b = Bench::new();
    let shell = b.shell();
    let saved = b.save(true, true);
    let dir = b.f.dir.path().join("shared");
    std::fs::create_dir_all(&dir).unwrap();

    // What `workflows show --json` writes, read back: saved over the workflow only when asked,
    // as its next version.
    let file = dir.join("workflow.json");
    std::fs::write(
        &file,
        serde_json::to_string(&serde_json::json!({ "event": "workflow", "workflow": saved }))
            .unwrap(),
    )
    .unwrap();
    let refused = workflows::save(&shell, &file, false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    workflows::save(&shell, &file, true, OUT).unwrap();
    let library = workflows::library(&shell).unwrap();
    assert_eq!(library.list().len(), 1);
    assert_eq!(library.get(&saved.id).unwrap().version, 2);

    // The same workflow from another computer, whose id means nothing here, goes by its name.
    let mut from_elsewhere = saved.clone();
    from_elsewhere.id = format!("workflow-{}", uuid::Uuid::new_v4());
    from_elsewhere.name = "LETTERS, read and listed".into();
    std::fs::write(&file, serde_json::to_string(&from_elsewhere).unwrap()).unwrap();
    let refused = workflows::save(&shell, &file, false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    workflows::save(&shell, &file, true, OUT).unwrap();
    let library = workflows::library(&shell).unwrap();
    assert_eq!(library.list().len(), 1);
    let replaced = library.get(&saved.id).unwrap();
    assert_eq!(
        (replaced.name.as_str(), replaced.version),
        ("LETTERS, read and listed", 3)
    );
    library_as_it_was(&shell, &saved);

    // A step that reads a later one, a model Kalamu does not have, or a prompt not saved, is
    // refused, and nothing is saved.
    let mut broken = saved.clone();
    broken.name = "Broken".into();
    broken.steps[0].input = StepInput::Step { step: 1 };
    std::fs::write(&file, serde_json::to_string(&broken).unwrap()).unwrap();
    assert!(matches!(
        workflows::save(&shell, &file, true, OUT),
        Err(CliError::Usage(_))
    ));
    let mut unknown = saved.clone();
    unknown.id = String::new();
    unknown.name = "Unknown model".into();
    unknown.steps[0].pipeline.setups[0].model = "no-such-model".into();
    std::fs::write(&file, serde_json::to_string(&unknown).unwrap()).unwrap();
    assert!(matches!(
        workflows::save(&shell, &file, false, OUT),
        Err(CliError::Usage(_))
    ));
    let library = workflows::library(&shell).unwrap();
    assert_eq!(library.list().len(), 1);
    assert_eq!(library.get(&saved.id).unwrap().version, 4);

    workflows::duplicate(
        &shell,
        "LETTERS, READ AND LISTED",
        "Letters, read and listed",
        OUT,
    )
    .unwrap();
    let names: Vec<String> = workflows::library(&shell)
        .unwrap()
        .list()
        .into_iter()
        .map(|w| w.name)
        .collect();
    assert_eq!(
        names,
        ["Letters, read and listed", "Letters, read and listed (2)"]
    );

    workflows::export(&shell, &saved.id, &dir.join("letters"), false, OUT).unwrap();
    let markdown = std::fs::read_to_string(dir.join("letters.md")).unwrap();
    assert!(
        markdown.starts_with("# Letters, read and listed"),
        "{markdown}"
    );
    workflows::import(&shell, &dir.join("letters.json"), OUT).unwrap();
    let library = workflows::library(&shell).unwrap();
    assert_eq!(library.list().len(), 3);
    let imported = workflows::find(&library, "Letters, read and listed (3)").unwrap();
    assert_eq!(imported.steps.len(), 2);
    assert!(
        imported
            .steps
            .iter()
            .all(|s| s.pipeline.destination == OutputDestination::BesideSources)
    );

    let refused = workflows::delete(&shell, "letters, read and listed (3)", false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    workflows::delete(&shell, "letters, read and listed (3)", true, OUT).unwrap();
    assert_eq!(workflows::library(&shell).unwrap().list().len(), 2);
    let missing = workflows::show(&shell, "nothing like it", OUT);
    assert!(matches!(missing, Err(CliError::NotFound(_))), "{missing:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_waits_for_a_review_then_goes_on_once_approved() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(true, true);

    let code = runs::start(&shell, b.start(false), OUT).await.unwrap();
    assert_eq!(code, Code::Waiting);
    let view = the_run(&shell);
    assert_eq!(states(&view), [StepState::Review, StepState::Waiting]);
    assert_eq!(b.calls(), 3, "three pages read, nothing analysed yet");
    assert_eq!(view.run.name, "Dupuis");

    // The run is found by its name or the start of its id; a step that does not wait is not
    // approved.
    let id = view.run.id.to_string();
    runs::show(&shell, &id[..8], OUT).unwrap();
    let job = view.steps[0].job.as_ref().unwrap().id.to_string();
    runs::show_job(&shell, &job[..8], OUT).unwrap();
    let refused = runs::approve(&shell, "dupuis", 2, false, OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let refused = runs::approve(&shell, "dupuis", 3, false, OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");

    let code = runs::approve(&shell, "dupuis", 1, false, OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    let view = the_run(&shell);
    assert_eq!(view.status, kalamu_core::RunStatus::Finished);
    assert_eq!(states(&view), [StepState::Done, StepState::Done]);
    assert_eq!(b.calls(), 4, "then one analysis of the text read");
    assert!(view.steps[0].job.as_ref().unwrap().id != view.steps[1].job.as_ref().unwrap().id);
    runs::list(&shell, OUT).unwrap();
}

/// A step whose start was not heard, more having happened than the engine keeps for a listener
/// that is behind, is read from the run: said once, and followed to its end (#654).
#[tokio::test(flavor = "multi_thread")]
async fn a_step_whose_start_was_missed_is_said_and_followed() {
    let b = Bench::answering(0);
    b.settings("");
    let shell = b.shell();
    b.save(true, true);
    assert_eq!(
        runs::start(&shell, b.start(false), OUT).await.unwrap(),
        Code::Waiting
    );
    let run = the_run(&shell).run.id;

    // A listener that keeps one event at a time, given the engine's by hand.
    let (events, heard) = tokio::sync::broadcast::channel(1);
    let going_on = async {
        shell.engine.approve_step(run, 0).unwrap();
        let job = the_run(&shell).steps[1].job.as_ref().unwrap().id;
        let started = ProgressEvent::StepStarted {
            run_id: run,
            step: 1,
            job_id: job,
        };
        let finished = ProgressEvent::JobFinished {
            job_id: job,
            status: JobStatus::Completed,
        };
        // The start is lost to the next event; heard later all the same, it is not said again.
        for event in [started.clone(), ProgressEvent::RunChanged { run_id: run }] {
            events.send(event).unwrap();
        }
        for event in [finished, started] {
            while !events.is_empty() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            events.send(event).unwrap();
        }
        b.reader.analyses.add_permits(1);
        job
    };
    let ((ended, lines), job) =
        tokio::join!(printed(runs::follow(&shell, run, heard, OUT)), going_on);
    assert_eq!(ended.unwrap(), Code::Done);
    let said: Vec<&serde_json::Value> = lines
        .iter()
        .filter(|l| l["event"] == "step_started" || l["event"] == "progress")
        .collect();
    let [started, progress] = said[..] else {
        panic!("its start, then its end: {lines:?}");
    };
    assert_eq!(started["event"], "step_started");
    assert_eq!(started["step"], 2);
    assert_eq!(started["job"], job.to_string());
    assert_eq!(progress["event"], "progress");
    assert_eq!(progress["step"], 2, "its end is said as its step's");
}

#[tokio::test(flavor = "multi_thread")]
async fn resuming_one_job_follows_the_step_that_reads_it() {
    let b = Bench::new();
    b.settings(r#", "default_ceiling_usd": 0.001"#);
    let shell = b.shell();
    b.save(true, false);
    assert_eq!(
        runs::start(&shell, b.start(false), OUT).await.unwrap(),
        Code::Paused
    );
    let asked = crate::commands::ResumeAsked {
        job: the_run(&shell).steps[0]
            .job
            .as_ref()
            .unwrap()
            .id
            .to_string(),
        ceiling: Some(1.0),
        ..crate::commands::ResumeAsked::default()
    };
    assert_eq!(
        crate::commands::resume(&shell, asked, OUT).await.unwrap(),
        Code::Done
    );
    assert_eq!(states(&the_run(&shell)), [StepState::Done, StepState::Done]);
    assert_eq!(b.calls(), 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_step_paused_at_its_ceiling_is_resumed_without_sending_again() {
    let b = Bench::new();
    // Each page costs about a fifth of a cent: the first passes a ceiling of a tenth of one.
    b.settings(r#", "default_ceiling_usd": 0.001"#);
    let shell = b.shell();
    b.save(false, false);

    let code = runs::start(&shell, b.start(false), OUT).await.unwrap();
    assert_eq!(code, Code::Paused);
    assert_eq!(states(&the_run(&shell)), [StepState::Paused]);
    let read = b.calls();
    assert!(read < 3, "{read}");

    let code = runs::resume(&shell, "dupuis", Some(1.0), false, OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(states(&the_run(&shell)), [StepState::Done]);
    assert_eq!(b.calls(), 3, "each page read once");
    let written = read_all(&b.f.results());
    assert!(written.contains("read a page"), "{written}");

    // Nothing left to start: said, and ended as the run stands.
    let code = runs::resume(&shell, "dupuis", None, false, OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(b.calls(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_is_cancelled_then_deleted_its_jobs_kept() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(true, true);
    assert_eq!(
        runs::start(&shell, b.start(false), OUT).await.unwrap(),
        Code::Waiting
    );

    let refused = runs::cancel(&shell, "dupuis", false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    runs::cancel(&shell, "dupuis", true, OUT).unwrap();
    let view = the_run(&shell);
    assert!(view.run.cancelled);
    assert_eq!(view.status, kalamu_core::RunStatus::Stopped);
    let refused = runs::approve(&shell, "dupuis", 1, false, OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let refused = runs::resume(&shell, "dupuis", None, false, OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");

    runs::delete(&shell, "dupuis", true, OUT).unwrap();
    assert!(shell.engine.run_views().unwrap().is_empty());
    assert_eq!(shell.engine.jobs().unwrap().len(), 1, "its job stays");
    let missing = runs::show(&shell, "dupuis", OUT);
    assert!(matches!(missing, Err(CliError::NotFound(_))), "{missing:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn without_consent_no_run_is_made_or_sent() {
    let b = Bench::new();
    let shell = b.shell();
    b.save(true, false);
    let refused = runs::start(&shell, b.start(false), OUT).await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    assert!(shell.engine.run_views().unwrap().is_empty());
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(b.calls(), 0);

    // Agreed for this run only, never written.
    let code = runs::start(&shell, b.start(true), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert!(!b.f.data().join("settings.json").exists());
}

/// A project kept on this computer whose document is the letter, as the app would keep it.
fn keep_the_letter(b: &Bench, shell: &Shell) {
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    let (source, _) = shell
        .engine
        .inspect(&[b.f.letter()])
        .pop()
        .unwrap()
        .unwrap();
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_kept_on_this_computer_is_refused_a_run_whatever_the_consent() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(true, false);
    keep_the_letter(&b, &shell);

    let refused = runs::start(&shell, b.start(true), OUT).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(
        e.to_string()
            .contains("“Entretiens” is kept on this computer"),
        "{e}"
    );
    assert!(shell.engine.run_views().unwrap().is_empty());
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(b.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_step_approved_once_its_project_is_kept_here_is_refused() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(true, true);
    assert_eq!(
        runs::start(&shell, b.start(false), OUT).await.unwrap(),
        Code::Waiting
    );
    let read = b.calls();
    // The letter joins a project kept on this computer while the run waits for its review.
    keep_the_letter(&b, &shell);

    let refused = runs::approve(&shell, "dupuis", 1, true, OUT).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert_eq!(b.calls(), read);
    let view = the_run(&shell);
    assert_eq!(states(&view), [StepState::Review, StepState::Waiting]);
    assert!(view.run.steps[0].progress.approval.is_none());
}

/// The files a run is started on are prepared as `run` prepares its own (#607), for the step
/// that reads them, and asked for when no step does, refused.
#[tokio::test(flavor = "multi_thread")]
async fn the_double_pages_of_a_run_s_files_are_split() {
    let b = Bench::new();
    b.settings("");
    let shell = b.shell();
    b.save(true, false);
    let spread = b.f.dir.path().join("spread.pdf");
    let pdf = kalamu_media::sample_pdf(&[(1_190.0, 842.0), (595.0, 842.0)], false);
    std::fs::write(&spread, pdf).unwrap();
    let (spread, results) = (
        spread.display().to_string(),
        b.f.results().display().to_string(),
    );
    let start = |more: &[&str]| {
        let run = ["runs", "start", "Letters, read and listed"];
        let typed = [&run[..], &[&spread, "--out", &results], more].concat();
        let crate::Command::Runs(asked) = command_line(typed).unwrap().command else {
            panic!("not a command on runs");
        };
        runs::dispatch(&shell, asked, OUT)
    };
    let refused = start(&["--turn", "90"]).await.unwrap_err();
    assert!(refused.to_string().contains("a PDF's"), "{refused}");
    assert!(shell.engine.run_views().unwrap().is_empty());
    assert_eq!(start(&["--split-double-pages"]).await.unwrap(), Code::Done);
    let view = the_run(&shell);
    let read = view.steps[0].job.as_ref().unwrap().id;
    assert!(shell.engine.job(read).unwrap().sources[0].split_spreads);
    assert_eq!(b.calls(), 4, "three pages read, then what they say listed");
}
