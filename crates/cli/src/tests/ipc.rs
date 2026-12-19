//! Local loopback channel between a running desktop app and `kalamu-cli` (#345):
//! authentication, relative-path resolution against the terminal's working directory, live job
//! creation on the shared engine, side-effect reload notifications, `Ctrl+C` pause relay,
//! `--no-keychain` refusal, and stale endpoint cleanup.

use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use super::*;
use crate::headless;
use crate::ipc::{self, Changed, ENDPOINT_FILE, LiveApp};
use crate::session::{ClientMsg, PROTOCOL_VERSION, ServerMsg};

/// Stand-in Gemini provider with an optional per-page delay so `Ctrl+C` cancellation can land
/// mid-job.
struct StubGemini {
    delay: Duration,
}

#[async_trait::async_trait]
impl Provider for StubGemini {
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
        if !self.delay.is_zero() {
            tokio::time::sleep(self.delay).await;
        }
        Ok(ProcessOutput {
            text: format!("Read by {} on live engine.", request.model),
            usage: Usage {
                input_tokens: 100,
                output_tokens: 20,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

/// Starts an in-process `LiveApp` + `IpcServer` on a temporary data folder, returning the folder,
/// the running server guard, the live engine and the recorded side-effect notifications.
async fn start_live(
    delay: Duration,
) -> (
    Folder,
    ipc::IpcServer,
    Arc<kalamu_engine::Engine>,
    Arc<Mutex<Vec<Changed>>>,
) {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(vec![Arc::new(StubGemini { delay })]),
            keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
        },
    )
    .unwrap();
    let index = headless::search::index(&f.data()).unwrap();
    let vectors = headless::search::vectors(&f.data()).unwrap();
    let search = headless::search::search(&shell.store, index, vectors.clone());
    let models = shell.engine.catalog().embedding_models().to_vec();
    let meaning = kalamu_engine::Meaning::new(
        shell.engine.clone(),
        search.clone(),
        vectors,
        shell.store.clone(),
        Vec::new(),
        models,
    );
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let hook = Arc::clone(&recorded);
    let live = Arc::new(LiveApp {
        engine: shell.engine.clone(),
        store: shell.store.clone(),
        search,
        meaning,
        data: f.data(),
        logs: f.data().join("logs"),
        embedders: Vec::new(),
        on_changed: Arc::new(move |c| {
            hook.lock().unwrap().push(c);
        }),
    });
    let server = ipc::serve(live).await.unwrap();
    (f, server, shell.engine, recorded)
}

/// Sends one `ClientMsg::Run` over loopback TCP and collects stdout lines, stderr text and the
/// final exit code.
async fn send_command(
    port: u16,
    token: &str,
    args: &[&str],
    cwd: &Path,
) -> (Vec<String>, String, Option<u8>) {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .unwrap();
    let (read_half, mut write_half) = stream.into_split();
    let msg = ClientMsg::Run {
        version: PROTOCOL_VERSION,
        token: token.into(),
        args: args.iter().map(|s| (*s).to_string()).collect(),
        cwd: cwd.to_path_buf(),
        stdin_is_tty: false,
        stderr_is_tty: false,
        stdin_data: None,
    };
    let mut bytes = serde_json::to_vec(&msg).unwrap();
    bytes.push(b'\n');
    write_half.write_all(&bytes).await.unwrap();
    write_half.flush().await.unwrap();

    let mut reader = BufReader::new(read_half);
    let mut stdout = Vec::new();
    let mut stderr = String::new();
    let mut code = None;
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).await.unwrap();
        if n == 0 {
            break;
        }
        match serde_json::from_str::<ServerMsg>(&line).unwrap() {
            ServerMsg::Stdout { line } => stdout.push(line),
            ServerMsg::Stderr { text } => stderr.push_str(&text),
            ServerMsg::Prompt { .. } => {}
            ServerMsg::Done { exit_code } => {
                code = Some(exit_code);
                break;
            }
        }
    }
    (stdout, stderr, code)
}

#[tokio::test(flavor = "multi_thread")]
async fn delegates_run_export_and_reload_hooks_with_client_cwd() {
    let (f, server, engine, changes) = start_live(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).expect("kalamu-ipc.json written");
    assert_eq!(endpoint.version, PROTOCOL_VERSION);
    assert_eq!(endpoint.port, server.port());
    assert_eq!(endpoint.token.len(), 64);

    // Put a relative input PDF inside a separate working directory from the test process's cwd.
    let work = f.dir.path().join("terminal-cwd");
    std::fs::create_dir_all(&work).unwrap();
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0)], false);
    std::fs::write(work.join("letter.pdf"), pdf).unwrap();

    // Run a job using relative paths (`letter.pdf` and `--out ./out`).
    let (stdout, stderr, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &[
            "--json",
            "run",
            "--pipeline",
            "letters",
            "letter.pdf",
            "--out",
            "out",
        ],
        &work,
    )
    .await;
    assert_eq!(code, Some(0), "stderr: {stderr}");
    assert!(
        stdout.iter().any(|l| l.contains("\"job_finished\"")),
        "{stdout:?}"
    );
    assert!(
        work.join("out").join("letter.txt").is_file(),
        "relative --out resolved against client cwd"
    );

    // The job ran on the live engine directly.
    let listed = engine.jobs().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].status, JobStatus::Completed);

    // `jobs` and `export --to rel-export` also resolve against client cwd.
    let short_id = &listed[0].id.to_string()[..8];
    let (exp_out, exp_err, exp_code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["export", short_id, "txt", "--to", "rel-export"],
        &work,
    )
    .await;
    assert_eq!(exp_code, Some(0), "stderr: {exp_err}, out: {exp_out:?}");
    assert!(work.join("rel-export").join("letter.txt").is_file());

    // Mutating settings and pipelines triggers the live app's reload hook.
    let (_, s_err, s_code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["settings", "set", "default_ceiling_usd", "12.5"],
        &work,
    )
    .await;
    assert_eq!(s_code, Some(0), "{s_err}");
    let (_, p_err, p_code) = send_command(
        endpoint.port,
        &endpoint.token,
        &[
            "pipelines",
            "new",
            "--name",
            "via-ipc",
            "--task",
            "text_extraction",
            "--model",
            MODEL,
        ],
        &work,
    )
    .await;
    assert_eq!(p_code, Some(0), "{p_err}");
    let seen = changes.lock().unwrap().clone();
    assert!(seen.iter().any(|c| c.settings), "{seen:?}");
    assert!(seen.iter().any(|c| c.pipelines), "{seen:?}");

    // `--no-keychain` is refused while the live app is open.
    let err = ipc::connect_and_run(&f.data(), vec!["jobs".into()], true)
        .await
        .unwrap_err();
    assert_eq!(err.code(), Code::Usage);

    // Dropping the server removes `kalamu-ipc.json`.
    drop(server);
    assert!(!f.data().join(ENDPOINT_FILE).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_token_is_rejected_without_output() {
    let (f, _server, _engine, _) = start_live(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let (stdout, stderr, code) = send_command(
        endpoint.port,
        "0000000000000000000000000000000000000000000000000000000000000000",
        &["jobs"],
        f.dir.path(),
    )
    .await;
    assert!(stdout.is_empty());
    assert!(stderr.is_empty());
    assert_eq!(code, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn cancel_signal_pauses_a_running_job_over_ipc() {
    let (f, _server, engine, _) = start_live(Duration::from_millis(250)).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let work = f.dir.path().join("slow");
    std::fs::create_dir_all(&work).unwrap();
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0); 4], false);
    std::fs::write(work.join("multi.pdf"), pdf).unwrap();

    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port))
        .await
        .unwrap();
    let (read_half, mut write_half) = stream.into_split();
    let run = ClientMsg::Run {
        version: PROTOCOL_VERSION,
        token: endpoint.token,
        args: vec![
            "run".into(),
            "--pipeline".into(),
            "letters".into(),
            "multi.pdf".into(),
            "--out".into(),
            "out".into(),
        ],
        cwd: work,
        stdin_is_tty: false,
        stderr_is_tty: false,
        stdin_data: None,
    };
    let mut bytes = serde_json::to_vec(&run).unwrap();
    bytes.push(b'\n');
    write_half.write_all(&bytes).await.unwrap();
    write_half.flush().await.unwrap();

    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    let mut sent_cancel = false;
    let mut exit_code = None;
    loop {
        line.clear();
        let n = reader.read_line(&mut line).await.unwrap();
        if n == 0 {
            break;
        }
        match serde_json::from_str::<ServerMsg>(&line).unwrap() {
            ServerMsg::Stdout { line } => {
                if !sent_cancel && line.starts_with("Started:") {
                    sent_cancel = true;
                    let mut c = serde_json::to_vec(&ClientMsg::Cancel).unwrap();
                    c.push(b'\n');
                    write_half.write_all(&c).await.unwrap();
                    write_half.flush().await.unwrap();
                }
            }
            ServerMsg::Done { exit_code: code } => {
                exit_code = Some(code);
                break;
            }
            _ => {}
        }
    }
    assert!(sent_cancel, "never saw Started line before job finished");
    assert_eq!(exit_code, Some(Code::Interrupted.number()));
    let jobs = engine.jobs().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].status, JobStatus::Paused);
}

#[test]
fn open_or_delegate_clears_stale_ipc_file_when_lock_is_free() {
    let f = Folder::new();
    std::fs::write(
        f.data().join(ENDPOINT_FILE),
        r#"{"version":1,"port":9,"token":"stale","pid":1}"#,
    )
    .unwrap();
    let opened = Shell::open_or_delegate(&crate::shell::Choices {
        data_dir: Some(f.data()),
        keychain: false,
    })
    .unwrap();
    assert!(matches!(opened, crate::shell::OpenedShell::Local(_)));
    assert!(!f.data().join(ENDPOINT_FILE).exists());
}
