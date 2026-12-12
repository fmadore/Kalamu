//! The command line's path through the engine, with a stand-in provider and a data folder of its
//! own: the refusals the app makes are made here too (consent, a project kept on this computer,
//! a ceiling, a folder in use), and a job stopped at its ceiling goes on without sending again
//! what was read. Never a live service.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use kalamu_core::{
    ApiKey, ExportFormat, JobStatus, OutputDestination, ProcessOutput, ProcessRequest, Provider,
    ProviderError, ProviderId, SetupRequest, Task, Timestamp, Usage,
};
use kalamu_prompts::{Pipeline, PipelineLibrary};

use crate::commands::{self, ResumeAsked, RunAsked};
use crate::exit::{CliError, Code};
use crate::keys::CliKeys;
use crate::output::Out;
use crate::shell::{Shell, Wiring};

/// The model the stand-in answers as: a priced one, so that a ceiling can be reached.
const MODEL: &str = "gemini-4-hydrogen";
/// A script reads JSON lines, and a test is never asked at a terminal.
const OUT: Out = Out { json: true };

/// A company's service, standing in for Gemini: each page read is counted, and answered with
/// a few cents' worth of tokens at most, or, `heavy`, with far more than the estimate counted.
struct StandIn {
    calls: AtomicU32,
    heavy: AtomicBool,
}

#[async_trait::async_trait]
impl Provider for StandIn {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let heavy = if self.heavy.load(Ordering::SeqCst) {
            200
        } else {
            1
        };
        Ok(ProcessOutput {
            text: format!("{} read a page", request.model),
            usage: Usage {
                input_tokens: 1_000 * heavy,
                output_tokens: 100 * heavy,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// A data folder with one saved pipeline (*Letters*: text from the pages, by the stand-in), a
/// PDF of three pages to read, and a folder for the results.
struct Folder {
    dir: tempfile::TempDir,
    stand_in: Arc<StandIn>,
}

impl Folder {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut pipelines = PipelineLibrary::open(&dir.path().join("data/pipelines")).unwrap();
        pipelines
            .save(Pipeline {
                id: String::new(),
                name: "Letters".into(),
                task: Task::TextExtraction,
                setups: vec![SetupRequest {
                    provider: ProviderId::new("gemini"),
                    model: MODEL.into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                formats: vec![ExportFormat::Txt, ExportFormat::Json],
                destination: OutputDestination::BesideSources,
                updated_at: Timestamp::now(),
            })
            .unwrap();
        let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0); 3], false);
        std::fs::write(dir.path().join("letter.pdf"), pdf).unwrap();
        Self {
            dir,
            stand_in: Arc::new(StandIn {
                calls: AtomicU32::new(0),
                heavy: AtomicBool::new(false),
            }),
        }
    }

    fn data(&self) -> PathBuf {
        self.dir.path().join("data")
    }

    fn results(&self) -> PathBuf {
        self.dir.path().join("results")
    }

    fn letter(&self) -> PathBuf {
        self.dir.path().join("letter.pdf")
    }

    /// The researcher agreed in the app's Settings to send files to Gemini.
    fn agree_in_settings(&self) {
        std::fs::create_dir_all(self.data()).unwrap();
        std::fs::write(
            self.data().join("settings.json"),
            r#"{ "ai_consent": ["gemini"] }"#,
        )
        .unwrap();
    }

    /// The shell the command line makes, its provider the stand-in, its key given.
    fn shell(&self) -> Shell {
        Shell::assemble(
            self.data(),
            None,
            Wiring {
                providers: Some(vec![self.stand_in.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap()
    }

    fn run(&self, allow_send: bool, ceiling: Option<f64>) -> RunAsked {
        RunAsked {
            pipeline: "letters".into(),
            files: vec![self.letter()],
            name: None,
            out: Some(self.results()),
            ceiling,
            allow_send,
        }
    }

    fn calls(&self) -> u32 {
        self.stand_in.calls.load(Ordering::SeqCst)
    }
}

fn read_all(folder: &Path) -> String {
    std::fs::read_dir(folder)
        .unwrap()
        .flatten()
        .map(|e| std::fs::read_to_string(e.path()).unwrap_or_default())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn without_consent_nothing_is_made_or_sent() {
    let f = Folder::new();
    let shell = f.shell();
    let refused = commands::run(&shell, f.run(false, None), OUT).await;
    let Err(e @ CliError::Consent(_)) = refused else {
        panic!("not refused for consent: {refused:?}");
    };
    assert_eq!(e.code(), Code::Consent);
    assert!(e.to_string().contains("--allow-send"), "{e}");
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(f.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_runs_headlessly_and_says_it_came_from_the_command_line() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let code = commands::run(&shell, f.run(false, None), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 3);
    let jobs = shell.engine.jobs().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].status, JobStatus::Completed);
    assert!(jobs[0].cost_usd.is_some_and(|c| c > 0.0));
    // Written where `--out` said, with provenance naming the interface.
    let written = read_all(&f.results());
    assert!(written.contains("read a page"), "{written}");
    assert!(
        written.contains("\"interface\": \"command line\""),
        "{written}"
    );

    // The job is in the app's database, and exported again from it without a call.
    let exported = f.dir.path().join("exported");
    let id = jobs[0].id.to_string();
    commands::export(&shell, &id[..8], "markdown", &exported, OUT).unwrap();
    assert!(read_all(&exported).contains("read a page"));
    assert_eq!(f.calls(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn allow_send_agrees_for_this_run_only() {
    let f = Folder::new();
    let shell = f.shell();
    let code = commands::run(&shell, f.run(true, None), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    // Never written to the app's settings: the next run asks again.
    assert!(!f.data().join("settings.json").exists());
    let refused = commands::run(&shell, f.run(false, None), OUT).await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_kept_on_this_computer_is_refused_whatever_the_consent() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    // The letter is a document of a project kept on this computer, as the app would keep it.
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    let (source, _) = shell.engine.inspect(&[f.letter()]).pop().unwrap().unwrap();
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();

    let refused = commands::run(&shell, f.run(true, None), OUT).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(
        e.to_string()
            .contains("“Entretiens” is kept on this computer"),
        "{e}"
    );
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(f.calls(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_paused_job_whose_project_is_now_kept_here_is_not_resumed() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let code = commands::run(&shell, f.run(false, Some(0.001)), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Paused);
    let job = shell.engine.jobs().unwrap().remove(0);
    let read = f.calls();
    // The letter becomes a document of a project kept on this computer after the job was made.
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    let source = shell.engine.job(job.id).unwrap().sources.remove(0);
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();

    let refused = commands::resume(&shell, resume(&job.id.to_string(), Some(1.0)), OUT).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert_eq!(f.calls(), read);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_ceiling_pauses_the_job_and_resume_goes_on_without_sending_again() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    // Each page costs about a fifth of a cent at the catalogue's price: the first passes a
    // ceiling of a tenth of a cent.
    let code = commands::run(&shell, f.run(false, Some(0.001)), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Paused);
    let job = shell.engine.jobs().unwrap().remove(0);
    assert_eq!(job.status, JobStatus::Paused);
    assert!(
        matches!(job.hold, Some(kalamu_core::JobHold::Ceiling { .. })),
        "{:?}",
        job.hold
    );
    let read = f.calls();
    assert!(read < 3, "{read} pages read past the ceiling");

    // Resumed with a ceiling that allows the rest: only the pages not yet read are sent.
    let code = commands::resume(&shell, resume(&job.id.to_string(), Some(1.0)), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_past_its_estimate_pauses_as_settings_ask() {
    let f = Folder::new();
    f.agree_in_settings();
    f.stand_in.heavy.store(true, Ordering::SeqCst);
    let shell = f.shell();
    let code = commands::run(&shell, f.run(false, None), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Paused);
    let job = shell.engine.jobs().unwrap().remove(0);
    assert!(
        matches!(job.hold, Some(kalamu_core::JobHold::PastEstimate { .. })),
        "{:?}",
        job.hold
    );
    // `resume` is the researcher's word, as Start is in the app: it is not paused for it again.
    let code = commands::resume(&shell, resume(&job.id.to_string(), None), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(f.calls(), 3);
}

/// `resume` for the job whose id starts as `id` does.
fn resume(id: &str, ceiling: Option<f64>) -> ResumeAsked {
    ResumeAsked {
        job: id[..8].into(),
        ceiling,
        allow_send: false,
    }
}

#[test]
fn the_folder_is_refused_while_kalamu_holds_it() {
    let f = Folder::new();
    std::fs::create_dir_all(f.data()).unwrap();
    let app = kalamu_storage::lock::hold(&f.data()).unwrap();
    let refused = Shell::open(&crate::shell::Choices {
        data_dir: Some(f.data()),
        keychain: false,
    });
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::InUse);
    assert!(
        e.to_string().contains("Kalamu is using the data folder"),
        "{e}"
    );
    drop(app);
    let shell = Shell::open(&crate::shell::Choices {
        data_dir: Some(f.data()),
        keychain: false,
    })
    .unwrap();
    // While the command line runs, the app is told it holds the folder.
    assert!(kalamu_storage::lock::held_by_command_line(&f.data()));
    drop(shell);
    assert!(!kalamu_storage::lock::held_by_command_line(&f.data()));
}

#[test]
fn an_unknown_pipeline_or_job_is_not_found() {
    let f = Folder::new();
    let shell = f.shell();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut asked = f.run(true, None);
    asked.pipeline = "Interviews".into();
    let refused = rt.block_on(commands::run(&shell, asked, OUT));
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
    let refused = commands::status(&shell, "0000", OUT);
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
}
