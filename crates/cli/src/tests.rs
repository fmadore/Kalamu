//! The command line's path through the engine, with a stand-in provider and a data folder of its
//! own: the refusals the app makes are made here too (consent, a project kept on this computer,
//! a ceiling, a folder in use), and a job stopped at its ceiling goes on without sending again
//! what was read. Never a live service.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use clap::Parser;
use kalamu_core::{
    ApiKey, ExportFormat, JobStatus, OutputDestination, ProcessOutput, ProcessRequest, Provider,
    ProviderError, ProviderId, SetupRequest, Task, Timestamp, Usage,
};
use kalamu_prompts::{Pipeline, PipelineLibrary};

use crate::commands::{self, ResumeAsked, RunAsked};
use crate::exit::{CliError, Code};
use crate::jobs;
use crate::keys::CliKeys;
use crate::output::Out;
use crate::pipelines::{self, Choices, NewPipeline};
use crate::prompts::{self, NewPrompt};
use crate::shell::{Shell, Wiring};

mod answers;
mod catalog;
mod compare;
mod continued;
mod copies;
mod decide;
mod decisions;
mod decisions_saved;
mod diagnostics;
mod dictionary;
mod events;
mod evidence;
mod exports;
mod help;
mod ipc;
mod job_commands;
mod keys;
mod library;
mod listed;
mod matrix;
mod new_files;
mod new_job;
mod ocr;
mod offline;
mod ollama;
mod pages;
mod parity;
mod project_models;
mod project_new_files;
mod project_reading;
mod project_search;
mod project_sources;
mod projects;
mod questions;
mod records;
mod references;
mod register_checks;
mod reuse;
mod server_decisions;
mod server_pages;
mod servers;
mod settings;
mod spending;
mod starts;
mod storage;
mod transcripts;
mod translation;
mod units;
mod watch_check;
mod workflow_steps;
mod workflows;
mod youtube;

/// The model the stand-in answers as: a priced one, so that a ceiling can be reached.
const MODEL: &str = "gemini-helium";
/// A script reads JSON lines, and a test is never asked at a terminal.
const OUT: Out = Out {
    json: true,
    said: false,
};

/// What `f` makes on a thread with the stack the program gives itself ([`crate::STACK`]):
/// describing this many subcommands takes a debug build most of the 2 MB a test's own has.
fn on_its_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let thread = std::thread::Builder::new()
        .stack_size(crate::STACK)
        .spawn(f);
    thread.unwrap().join().unwrap()
}

/// What is typed after `kalamu-cli`, read as the program reads it.
pub(crate) fn command_line<W: Into<OsString>>(
    words: impl IntoIterator<Item = W>,
) -> Result<crate::Cli, clap::Error> {
    let typed = words.into_iter().map(Into::into);
    let line: Vec<OsString> = std::iter::once("kalamu-cli".into()).chain(typed).collect();
    on_its_stack(|| crate::Cli::try_parse_from(line))
}

/// Where a job's copies go when they may replace nothing.
fn into(folder: &Path) -> jobs::ExportTo {
    jobs::ExportTo {
        folder: folder.to_path_buf(),
        replace: false,
    }
}

/// `text` as Windows PowerShell's `>` writes it: UTF-16, with its mark.
fn by_powershell(text: &str) -> Vec<u8> {
    let units = std::iter::once(0xFEFF).chain(text.encode_utf16());
    units.flat_map(u16::to_le_bytes).collect()
}

/// Waits for `there`, half a minute at most: a machine that tests much at once is slow.
async fn until(there: impl Fn() -> bool) {
    for _ in 0..6_000 {
        if there() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    panic!("never");
}

/// A stand-in for a server on this computer, for one test alone. `MockServer::start()` lends the
/// same servers from one test to the next, and all of this program's requests to this computer go
/// through one client: a test could be handed a connection that ends with the test before it,
/// whose runtime it belongs to ("error sending request").
async fn server_here() -> wiremock::MockServer {
    wiremock::MockServer::builder().start().await
}

/// A company's service, standing in for Gemini: each page read is counted, and answered with
/// a few cents' worth of tokens at most, or, `heavy`, with far more than the estimate counted.
struct StandIn {
    calls: AtomicU32,
    heavy: AtomicBool,
    /// Whether no connection to it can be made.
    gone: AtomicBool,
    /// Whether it says it has a batch service, for a pipeline in economy mode.
    batching: AtomicBool,
}

impl StandIn {
    fn reached(&self) -> Result<(), ProviderError> {
        if self.gone.load(Ordering::SeqCst) {
            return Err(ProviderError::Unreachable("no route to the network".into()));
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl Provider for StandIn {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", kalamu_core::YOUTUBE_LINK]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.reached()?;
        self.calls.fetch_add(1, Ordering::SeqCst);
        let heavy = if self.heavy.load(Ordering::SeqCst) {
            200
        } else {
            1
        };
        // A YouTube video, transcribed with a note of what is seen (#476).
        let text = if request.input.mime == kalamu_core::YOUTUBE_LINK {
            "[00:00:01] Speaker 1: Bonjour.\n\n[00:00:04] [Visual: a slide titled \"Kankan\"]\n\n\
             [00:00:09] Speaker 1: Merci."
                .to_string()
        } else {
            format!("{} read a page", request.model)
        };
        Ok(ProcessOutput {
            text,
            usage: Usage {
                input_tokens: 1_000 * heavy,
                output_tokens: 100 * heavy,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        self.reached()?;
        Ok(vec![MODEL.into()])
    }

    fn batching(&self) -> Option<&dyn kalamu_core::Batching> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl kalamu_core::Batching for StandIn {
    fn batches(&self, _task: Task, _model: &str) -> bool {
        self.batching.load(Ordering::SeqCst)
    }

    async fn submit_batch(
        &self,
        _key: &ApiKey,
        _requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        Err(ProviderError::Unsupported("batches".into()))
    }

    async fn poll_batch(
        &self,
        _key: &ApiKey,
        _batch_id: &str,
        _context: kalamu_core::BatchContext<'_>,
        _ids: &[String],
    ) -> Result<kalamu_core::BatchProgress, ProviderError> {
        Err(ProviderError::Unsupported("batches".into()))
    }

    async fn cancel_batch(&self, _key: &ApiKey, _batch_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::Unsupported("batches".into()))
    }
}

#[test]
fn an_explicit_relative_data_folder_is_resolved_for_future_runs() {
    let path = crate::shell::data_folder(Some(std::path::Path::new("."))).unwrap();
    assert!(path.is_absolute());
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
                    question_set: None,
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
                gone: AtomicBool::new(false),
                batching: AtomicBool::new(false),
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
            ..RunAsked::default()
        }
    }

    fn calls(&self) -> u32 {
        self.stand_in.calls.load(Ordering::SeqCst)
    }
}

/// How `command` ended and the lines it printed: it runs on a connection of its own, as the open
/// app runs one for a terminal.
async fn written<F: Future>(command: F) -> (F::Output, Vec<String>) {
    use crate::session::{Answers, OUTPUT_QUEUE, ServerMsg, Session, scope};
    use std::sync::mpsc;
    let (tx, lines) = mpsc::sync_channel(OUTPUT_QUEUE);
    // Kept to the end: a terminal that goes away stops its command.
    let (_terminal, cancel) = tokio::sync::watch::channel(0);
    let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
    let session = Session::new(tx, answers, cancel, PathBuf::new(), false, false);
    let ended = scope(Arc::new(session), command).await;
    let said = lines.try_iter().filter_map(|message| match message {
        ServerMsg::Stdout { line } => Some(line),
        _ => None,
    });
    (ended, said.collect())
}

/// How `command` ended and the `--json` lines it printed.
async fn printed<F: Future>(command: F) -> (F::Output, Vec<serde_json::Value>) {
    let (ended, lines) = written(command).await;
    let read = lines
        .iter()
        .map(|line| serde_json::from_str(line).expect("a JSON line"));
    (ended, read.collect())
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
    jobs::export(&shell, &id[..8], "markdown", &into(&exported), None, OUT).unwrap();
    assert!(read_all(&exported).contains("read a page"));
    assert_eq!(f.calls(), 3);
    // Named as the job's own files are, written whole, and a copy without `provenance.json`.
    let names: Vec<String> = std::fs::read_dir(&exported)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["letter.md"]);
    // A format the task does not have is refused before anything is written.
    let refused = jobs::export(&shell, &id[..8], "srt", &into(&exported), None, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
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

/// The engine is the guard (`tests/consent.rs` in the engine): it reads the settings this
/// shell holds as they are now, and `--allow-send` only for as long as the command's shell
/// lives. The command line's own question comes first, to say how to agree.
#[tokio::test(flavor = "multi_thread")]
async fn the_engine_refuses_without_consent_whatever_a_command_asked() {
    let gemini = [ProviderId::new("gemini")];
    // How the engine's own refusal ends a command: the consent's exit code.
    let refused = |shell: &Shell| {
        shell
            .engine
            .check_consent(&gemini)
            .err()
            .map(|e| CliError::from(e).code())
    };
    let f = Folder::new();
    let shell = f.shell();
    // Nothing agreed to: the engine refuses on its own, with the consent's exit code.
    assert_eq!(refused(&shell), Some(Code::Consent));
    // Agreed for this run: it holds while this shell does, and not for another.
    let code = commands::run(&shell, f.run(true, None), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert!(shell.engine.check_consent(&gemini).is_ok());
    drop(shell);

    // Agreed to in the app's Settings: read from them, and withdrawn with them at once.
    f.agree_in_settings();
    let mut shell = f.shell();
    assert!(shell.engine.check_consent(&gemini).is_ok());
    shell
        .change_settings(|now| {
            let mut next = now.clone();
            next.ai_consent.clear();
            Ok(next)
        })
        .unwrap();
    assert_eq!(refused(&shell), Some(Code::Consent));
    let job = shell.engine.jobs().unwrap()[0].id;
    assert!(shell.engine.start(job).is_ok(), "nothing left to send");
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

/// Ollama reached through an SSH tunnel's end on this computer, said to lead to another computer
/// (#502): a kept project's pages are refused it before anything is sent, consent or not.
#[tokio::test(flavor = "multi_thread")]
async fn a_project_kept_on_this_computer_is_refused_a_server_said_to_lead_to_another_computer() {
    let f = Folder::new();
    std::fs::create_dir_all(f.data()).unwrap();
    let servers = kalamu_catalog::OwnServers::from_json(
        r#"{"servers": [{"id": "own-0000abcd", "name": "Mac mini",
            "address": "http://localhost:11435", "dialect": "ollama",
            "another_computer": true, "memory_gb": 128,
            "models": [{"id": "gemma3:12b", "reads_pages": true, "fills_forms": true,
                        "context": 16384, "max_output": 4096, "tried_at": "2026-12-16"}]}]}"#,
    )
    .unwrap();
    kalamu_shell::servers::write(&f.data().join("servers.json"), &servers).unwrap();
    // The server's provider as the command line builds it, beside the stand-in.
    let http = kalamu_providers::client();
    let stand_in: Arc<dyn Provider> = f.stand_in.clone();
    let shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(kalamu_shell::servers::providers(
                &[stand_in],
                &http,
                &servers,
            )),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap();
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    let (source, _) = shell.engine.inspect(&[f.letter()]).pop().unwrap().unwrap();
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();

    let mut asked = RunAsked {
        files: vec![f.letter()],
        out: Some(f.results()),
        allow_send: true,
        ..RunAsked::default()
    };
    asked.choices.task = Some("text_extraction".into());
    asked.choices.models = vec!["own-0000abcd/gemma3:12b".into()];
    let refused = commands::run(&shell, asked, OUT).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(shell.engine.jobs().unwrap().is_empty());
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
        ..ResumeAsked::default()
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
    let refused = jobs::status(&shell, "0000", OUT);
    assert!(
        matches!(refused, Err(ref e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
}

/// A pipeline made on the command line, with a prompt of the researcher's own written from a
/// file, as `pipelines new` and `prompts new` make them.
fn diaries(f: &Folder, shell: &mut Shell, reasoning: Option<String>) -> Result<Code, CliError> {
    let instructions = f.dir.path().join("my-hand.md");
    std::fs::write(
        &instructions,
        "Read Father Dupuis's hand, his abbreviations kept.",
    )
    .unwrap();
    prompts::new(
        shell,
        NewPrompt {
            name: "Dupuis's hand".into(),
            task: "text_extraction".into(),
            from: instructions,
            like: Some("handwritten".into()),
            ..NewPrompt::default()
        },
        OUT,
    )?;
    pipelines::new(
        shell,
        NewPipeline {
            name: "Diaries".into(),
            choices: Choices {
                task: None,
                models: vec![MODEL.into()],
                prompts: vec!["dupuis's HAND".into()],
                reasoning: reasoning.into_iter().collect(),
                languages: vec!["fr".into()],
                pace: None,
                formats: vec!["txt".into()],
                ..Choices::default()
            },
            out: Some(f.results()),
            replace: false,
        },
        OUT,
    )
}

/// The highest reasoning level the stand-in's model takes in the catalogue.
fn highest_level(shell: &Shell) -> String {
    let catalog = shell.engine.catalog();
    let model = catalog
        .model(&ProviderId::new("gemini"), MODEL)
        .expect("the stand-in's model is in the catalogue");
    model
        .reasoning
        .as_ref()
        .unwrap()
        .levels
        .last()
        .unwrap()
        .clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_made_here_runs_its_model_prompt_and_reasoning_under_the_name_asked() {
    let f = Folder::new();
    f.agree_in_settings();
    let mut shell = f.shell();
    let level = highest_level(&shell);
    assert_eq!(
        diaries(&f, &mut shell, Some(level.to_uppercase())).unwrap(),
        Code::Done
    );
    let saved = pipelines::find(&shell, "diaries").unwrap();
    assert_eq!(saved.task, Task::TextExtraction);
    assert_eq!(saved.formats, [ExportFormat::Txt]);
    let code = commands::run(
        &shell,
        RunAsked {
            pipeline: "Diaries".into(),
            files: vec![f.letter()],
            name: Some("Diary of 1907".into()),
            out: None,
            ceiling: None,
            allow_send: false,
            ..RunAsked::default()
        },
        OUT,
    )
    .await
    .unwrap();
    assert_eq!(code, Code::Done);
    let summary = &shell.engine.jobs().unwrap()[0];
    assert_eq!(summary.name, "Diary of 1907");
    let job = shell.engine.job(summary.id).unwrap();
    let setup = &job.setups[0];
    assert_eq!(setup.options.reasoning.as_deref(), Some(level.as_str()));
    assert_eq!(setup.prompt.preset_name, "Dupuis's hand");
    assert!(setup.prompt.template.contains("Father Dupuis"));
    let handwritten = shell
        .engine
        .with_prompts(|p| p.get("text_extraction.handwritten"))
        .unwrap();
    assert!(
        setup
            .prompt
            .user_prompt
            .starts_with(&handwritten.user_prompt),
        "the message sent with each page is the prompt it started from"
    );
    assert!(
        setup.prompt.user_prompt.contains("French"),
        "with the pipeline's language"
    );
    // The folder's listing in no order of its own: Linux gives it as the disk keeps it.
    let mut written: Vec<String> = std::fs::read_dir(f.results())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    written.sort();
    assert_eq!(
        written,
        ["letter.provenance.json", "letter.txt"],
        "into the pipeline's folder, in its one format"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_is_refused_what_its_model_or_task_does_not_take() {
    let f = Folder::new();
    let mut shell = f.shell();
    let refused = diaries(&f, &mut shell, Some("enormous".into()));
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("reasoning")),
        "{refused:?}"
    );
    assert!(pipelines::find(&shell, "Diaries").is_err(), "nothing saved");
    let mut asked = NewPipeline {
        name: "Diaries".into(),
        choices: Choices {
            models: vec![MODEL.into()],
            task: Some("text_extraction".into()),
            formats: vec!["srt".into()],
            ..Choices::default()
        },
        ..NewPipeline::default()
    };
    let refused = pipelines::new(&mut shell, asked, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    asked = NewPipeline {
        name: "Diaries".into(),
        choices: Choices {
            models: vec![MODEL.into()],
            ..Choices::default()
        },
        ..NewPipeline::default()
    };
    let refused = pipelines::new(&mut shell, asked, OUT);
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("--task")),
        "a model of several tasks needs one named: {refused:?}"
    );
    let first = NewPipeline {
        name: "Diaries".into(),
        choices: Choices {
            models: vec![MODEL.into()],
            prompts: vec!["text_extraction.printed".into()],
            ..Choices::default()
        },
        ..NewPipeline::default()
    };
    pipelines::new(&mut shell, first, OUT).unwrap();
    let id = pipelines::find(&shell, "Diaries").unwrap().id;
    let again = || NewPipeline {
        name: "diaries".into(),
        choices: Choices {
            models: vec![MODEL.into()],
            prompts: vec!["text_extraction.newspaper".into()],
            ..Choices::default()
        },
        ..NewPipeline::default()
    };
    let refused = pipelines::new(&mut shell, again(), OUT);
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("--replace")),
        "{refused:?}"
    );
    pipelines::new(
        &mut shell,
        NewPipeline {
            replace: true,
            ..again()
        },
        OUT,
    )
    .unwrap();
    let replaced = pipelines::find(&shell, "Diaries").unwrap();
    assert_eq!(replaced.id, id);
    assert_eq!(
        replaced.setups[0].preset_id.as_deref(),
        Some("text_extraction.newspaper")
    );
    pipelines::delete(&mut shell, "DIARIES", OUT).unwrap();
    assert!(shell.pipelines.list().iter().all(|p| p.name != "Diaries"));
}

#[test]
fn a_ready_made_prompt_is_never_replaced_from_the_command_line() {
    let f = Folder::new();
    let shell = f.shell();
    let file = f.dir.path().join("mine.md");
    std::fs::write(&file, "Mine.").unwrap();
    let refused = prompts::new(
        &shell,
        NewPrompt {
            name: "Handwritten document or manuscript".into(),
            task: "text_extraction".into(),
            from: file,
            replace: true,
            ..NewPrompt::default()
        },
        OUT,
    );
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    let builtin = shell
        .engine
        .with_prompts(|p| p.get("text_extraction.handwritten"))
        .unwrap();
    assert!(builtin.builtin && !builtin.modified);
}

#[test]
fn economy_mode_is_saved_only_for_a_model_its_provider_batches() {
    let f = Folder::new();
    let mut shell = f.shell();
    let asked = || NewPipeline {
        name: "Overnight".into(),
        choices: Choices {
            models: vec![MODEL.into()],
            prompts: vec!["printed".into()],
            pace: Some("batch".into()),
            ..Choices::default()
        },
        ..NewPipeline::default()
    };
    let refused = pipelines::new(&mut shell, asked(), OUT);
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("batch service")),
        "{refused:?}"
    );
    assert!(
        pipelines::find(&shell, "Overnight").is_err(),
        "nothing saved"
    );
    f.stand_in.batching.store(true, Ordering::SeqCst);
    pipelines::new(&mut shell, asked(), OUT).unwrap();
    let saved = pipelines::find(&shell, "Overnight").unwrap();
    assert_eq!(saved.settings.pace, kalamu_core::Pace::Economy);
}

#[test]
fn pipelines_new_enforces_layout_format_economy_and_prompt_stdin_rules() {
    let f = Folder::new();
    let mut shell = f.shell();
    f.stand_in.batching.store(true, Ordering::SeqCst);

    // Non-layout OCR model rejects layout-only format (ALTO XML).
    let layout_refused = pipelines::new(
        &mut shell,
        NewPipeline {
            name: "BadAlto".into(),
            choices: Choices {
                models: vec![MODEL.into()],
                task: Some("text_extraction".into()),
                formats: vec!["alto".into()],
                ..Choices::default()
            },
            ..NewPipeline::default()
        },
        OUT,
    );
    assert!(
        matches!(&layout_refused, Err(CliError::Usage(why)) if why.contains("positions")),
        "{layout_refused:?}"
    );

    // Keep-layout correction refuses economy (batch) pace.
    let economy_refused = pipelines::new(
        &mut shell,
        NewPipeline {
            name: "BadEconomy".into(),
            choices: Choices {
                models: vec![MODEL.into()],
                task: Some("text_correction".into()),
                prompts: vec![kalamu_core::KEEP_LAYOUT_PRESET.into()],
                pace: Some("economy".into()),
                ..Choices::default()
            },
            ..NewPipeline::default()
        },
        OUT,
    );
    assert!(
        matches!(&economy_refused, Err(CliError::Usage(why)) if why.contains("economy")),
        "{economy_refused:?}"
    );

    // Both --from - and --request - cannot read standard input simultaneously.
    let stdin_refused = prompts::new(
        &shell,
        NewPrompt {
            name: "DoubleStdin".into(),
            task: "text_extraction".into(),
            from: PathBuf::from("-"),
            request: Some(PathBuf::from("-")),
            ..NewPrompt::default()
        },
        OUT,
    );
    assert!(
        matches!(&stdin_refused, Err(CliError::Usage(why)) if why.contains("standard input")),
        "{stdin_refused:?}"
    );
}
