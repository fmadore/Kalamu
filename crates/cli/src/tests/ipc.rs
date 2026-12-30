//! Local loopback channel between a running desktop app and `kalamu-cli` (#345): the handshake
//! (each end proves it holds the launch's token before anything is handed over, within a moment
//! and in short lines), relative-path resolution against the terminal's working directory, live
//! job creation on the shared engine, the app's own state changed through its [`Host`] (settings,
//! keys), side-effect reload notifications, `Ctrl+C` pause relay, `--no-keychain` refusal, what
//! the command line says before it hands a command over, and stale endpoint cleanup.

use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use wiremock::matchers::method;
use wiremock::{Mock, ResponseTemplate};

use super::*;
use crate::handshake;
use crate::ipc::{self, Changed, ENDPOINT_FILE, Host, Keychain, LiveApp, ServersKept};
use crate::session::{ClientMsg, PROTOCOL_VERSION, ServerMsg};
use kalamu_shell::settings::Settings;

/// The open app's state as these tests hold it: the settings and the servers in memory, saved
/// to the folder's files as the app saves them; a keychain in memory, which the stand-in's
/// engine does not read; what each command said it changed.
struct StandInHost {
    data: PathBuf,
    settings: Mutex<Settings>,
    servers: Mutex<kalamu_catalog::OwnServers>,
    keychain: Arc<InMemory>,
    exports: Arc<kalamu_shell::exports::ExportLedger>,
    /// What the app was told of the copies' second place, in order.
    second: Mutex<Vec<Option<kalamu_shell::second_place::Second>>>,
    changes: Arc<Mutex<Vec<Changed>>>,
}

#[derive(Default)]
struct InMemory(Mutex<std::collections::HashMap<ProviderId, String>>);

impl Keychain for InMemory {
    fn read(&self, provider: &ProviderId) -> Result<Option<String>, String> {
        Ok(self.0.lock().unwrap().get(provider).cloned())
    }

    fn save(&self, provider: &ProviderId, key: &str) -> Result<(), String> {
        self.0.lock().unwrap().insert(provider.clone(), key.into());
        Ok(())
    }

    fn remove(&self, provider: &ProviderId) -> Result<(), String> {
        self.0.lock().unwrap().remove(provider);
        Ok(())
    }
}

impl Host for StandInHost {
    fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    fn change_settings(
        &self,
        change: &mut dyn FnMut(&Settings) -> Result<Settings, String>,
    ) -> Result<Settings, String> {
        let mut current = self.settings.lock().unwrap();
        let next = change(&current)?;
        next.save(&self.data.join("settings.json"))
            .map_err(|e| e.to_string())?;
        *current = next;
        Ok(current.clone())
    }

    fn servers(&self) -> kalamu_catalog::OwnServers {
        self.servers.lock().unwrap().clone()
    }

    fn publish_servers(
        &self,
        from: &kalamu_catalog::OwnServers,
        next: &kalamu_catalog::OwnServers,
    ) -> Result<(), ServersKept> {
        let mut current = self.servers.lock().unwrap();
        if *current != *from {
            return Err(ServersKept::Changed);
        }
        *current = next.clone();
        Ok(())
    }

    fn keychain(&self) -> Arc<dyn Keychain> {
        self.keychain.clone()
    }

    fn keys(&self) -> Arc<dyn kalamu_engine::KeySource> {
        Arc::new(CliKeys::given(&[("gemini", "test-key")]))
    }

    fn offline(&self) -> ipc::OfflineEngines {
        kalamu_shell::providers::offline(&self.data, &[], false, None)
    }

    fn embedders(&self) -> Vec<Arc<dyn kalamu_core::Embedder>> {
        Vec::new()
    }

    fn protection(&self) -> Arc<kalamu_store::protect::Protection> {
        Arc::new(kalamu_store::protect::Protection::new(
            self.data.join("jobs.sqlite"),
            self.data.join("backups"),
        ))
    }

    fn second_place_changed(&self, sent: Option<kalamu_shell::second_place::Second>) {
        self.second.lock().unwrap().push(sent);
    }

    fn exports(&self) -> Arc<kalamu_shell::exports::ExportLedger> {
        self.exports.clone()
    }

    fn changed(&self, changed: Changed) {
        self.changes.lock().unwrap().push(changed);
    }
}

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
    let (f, server, engine, host) = start_live_with_host(delay).await;
    let changes = host.changes.clone();
    (f, server, engine, changes)
}

/// [`start_live`], with the stand-in for the app's own state.
async fn start_live_with_host(
    delay: Duration,
) -> (
    Folder,
    ipc::IpcServer,
    Arc<kalamu_engine::Engine>,
    Arc<StandInHost>,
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
    let (live, host) = opened(&shell);
    let server = ipc::serve(live).await.unwrap();
    (f, server, shell.engine, host)
}

/// The app open on `shell`'s folder, with its engine, its database and its embedders, and the
/// stand-in for its own state.
fn opened(shell: &Shell) -> (Arc<LiveApp>, Arc<StandInHost>) {
    let data = shell.data.clone();
    let index = kalamu_shell::search::index(&data).unwrap();
    let vectors = kalamu_shell::search::vectors(&data).unwrap();
    let search = kalamu_shell::search::search(&shell.store, index, vectors.clone());
    let models = shell.engine.catalog().embedding_models().to_vec();
    let meaning = kalamu_engine::Meaning::new(
        shell.engine.clone(),
        search.clone(),
        vectors,
        shell.store.clone(),
        shell.embedders.clone(),
        models,
    );
    let host = Arc::new(StandInHost {
        settings: Mutex::new(Settings::load(&data.join("settings.json")).0),
        servers: Mutex::default(),
        keychain: Arc::default(),
        exports: Arc::new(kalamu_shell::exports::ExportLedger::open(
            data.join("exports.json"),
        )),
        second: Mutex::default(),
        changes: Arc::default(),
        data: data.clone(),
    });
    let live = Arc::new(LiveApp {
        engine: shell.engine.clone(),
        store: shell.store.clone(),
        search,
        meaning,
        logs: data.join("logs"),
        data,
        version: env!("CARGO_PKG_VERSION").into(),
        host: host.clone(),
    });
    (live, host)
}

async fn write_line(to: &mut (impl AsyncWriteExt + Unpin), msg: &ClientMsg) {
    let mut bytes = serde_json::to_vec(msg).unwrap();
    bytes.push(b'\n');
    to.write_all(&bytes).await.unwrap();
    to.flush().await.unwrap();
}

/// A connection to the app on `port` taken through the handshake with `token`, as the command
/// line takes it: `None` when the app closed it instead of welcoming or after the proof.
async fn connect(
    port: u16,
    token: &str,
) -> (
    BufReader<tokio::net::tcp::OwnedReadHalf>,
    tokio::net::tcp::OwnedWriteHalf,
) {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .unwrap();
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let nonce = handshake::fresh();
    let hello = ClientMsg::Hello {
        version: PROTOCOL_VERSION,
        nonce: nonce.clone(),
    };
    write_line(&mut write_half, &hello).await;
    let mut line = String::new();
    reader.read_line(&mut line).await.unwrap();
    let ServerMsg::Welcome {
        nonce: theirs,
        proof,
    } = serde_json::from_str(&line).unwrap()
    else {
        panic!("no welcome: {line}");
    };
    // The app proved itself whatever this client holds: only one that holds the token can tell.
    let _ = proof;
    let auth = ClientMsg::Auth {
        proof: handshake::client_proof(token, &nonce, &theirs),
    };
    write_line(&mut write_half, &auth).await;
    (reader, write_half)
}

/// Sends one `ClientMsg::Run` over loopback TCP and collects stdout lines, stderr text and the
/// final exit code; nothing was piped to it.
async fn send_command(
    port: u16,
    token: &str,
    args: &[&str],
    cwd: &Path,
) -> (Vec<String>, String, Option<u8>) {
    send_command_with(port, token, args, cwd, "").await
}

/// [`send_command`], with what was piped to the command line, sent when the command asks.
async fn send_command_with(
    port: u16,
    token: &str,
    args: &[&str],
    cwd: &Path,
    piped: &str,
) -> (Vec<String>, String, Option<u8>) {
    let (mut reader, mut write_half) = connect(port, token).await;
    let msg = ClientMsg::Run {
        args: args.iter().map(|s| (*s).to_string()).collect(),
        cwd: cwd.to_path_buf(),
        stdin_is_tty: false,
        stderr_is_tty: false,
    };
    // A client the app turned away finds the connection closed: nothing more to write.
    let mut bytes = serde_json::to_vec(&msg).unwrap();
    bytes.push(b'\n');
    let _ = write_half.write_all(&bytes).await;
    let _ = write_half.flush().await;

    let mut stdout = Vec::new();
    let mut stderr = String::new();
    let mut code = None;
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).await.unwrap_or(0);
        if n == 0 {
            break;
        }
        match serde_json::from_str::<ServerMsg>(&line).unwrap() {
            ServerMsg::Stdout { line } => stdout.push(line),
            ServerMsg::Stderr { text } => stderr.push_str(&text),
            ServerMsg::ReadInput => {
                let text = piped.to_string();
                write_line(&mut write_half, &ClientMsg::Input { text }).await;
            }
            ServerMsg::Prompt { .. } | ServerMsg::Welcome { .. } => {}
            ServerMsg::Done { exit_code } => {
                code = Some(exit_code);
                break;
            }
        }
    }
    (stdout, stderr, code)
}

/// A watch's reading while Kalamu is open: the app runs it, and the watch goes by its lines, each
/// with the words for a person; a file it cannot read is told by its path.
#[tokio::test(flavor = "multi_thread")]
async fn a_watch_reads_through_the_open_app() {
    let (f, _server, engine, _) = start_live(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let scans = f.dir.path().join("scans");
    std::fs::create_dir_all(&scans).unwrap();
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0)], false);
    std::fs::write(scans.join("a.pdf"), pdf).unwrap();
    std::fs::write(scans.join("b.pdf"), "%PDF-1.7 cut short").unwrap();
    let paths = ["a.pdf", "b.pdf"].map(|name| scans.join(name).display().to_string());
    let mut asked = vec![
        "--said",
        "--json",
        "run",
        "--only-new",
        "--wait-for-connection",
    ];
    asked.extend([
        "--pipeline",
        "letters",
        "--ceiling",
        "1",
        "--agreed",
        "gemini",
    ]);
    asked.extend(paths.iter().map(String::as_str));
    let (stdout, stderr, code) =
        send_command(endpoint.port, &endpoint.token, &asked, f.dir.path()).await;
    assert_eq!(code, Some(Code::Unfinished.number()), "stderr: {stderr}");
    let events: Vec<serde_json::Value> = stdout
        .iter()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let of = |name: &str| events.iter().find(|line| line["event"] == name).unwrap();
    assert_eq!(of("not_read")["path"], paths[1]);
    assert_eq!(of("job_created")["name"], "a.pdf");
    assert!(
        of("job_finished")["said"]
            .as_str()
            .unwrap()
            .contains("completed")
    );
    assert!(stdout.iter().any(|line| line.starts_with("[1/1] a.pdf")));
    assert_eq!(engine.jobs().unwrap().len(), 1);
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
    // The pipeline is read again by the app; the setting was changed in the app's own state,
    // so there is nothing of it to read again.
    let seen = changes.lock().unwrap().clone();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(seen[0].pipelines, "{seen:?}");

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

    let (mut reader, mut write_half) = connect(endpoint.port, &endpoint.token).await;
    let run = ClientMsg::Run {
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
    };
    write_line(&mut write_half, &run).await;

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
                    write_line(&mut write_half, &ClientMsg::Cancel).await;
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

/// A server that starts only when it is asked is waited for, for minutes: Ctrl+C in the terminal
/// ends the wait of a command the app runs, which no closed terminal would.
#[tokio::test(flavor = "multi_thread")]
async fn cancel_signal_ends_the_wait_for_a_server_over_ipc() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let mock = server_here().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(60)))
        .mount(&mock)
        .await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let (mut reader, mut write_half) = connect(endpoint.port, &endpoint.token).await;
    let args = ["servers", "add", &mock.uri(), "--name", "Atelier"].map(String::from);
    let run = ClientMsg::Run {
        args: args.to_vec(),
        cwd: f.dir.path().to_path_buf(),
        stdin_is_tty: false,
        stderr_is_tty: false,
    };
    write_line(&mut write_half, &run).await;
    let asked = async || {
        while mock.received_requests().await.is_none_or(|r| r.is_empty()) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(20), asked())
        .await
        .expect("the server was asked");
    write_line(&mut write_half, &ClientMsg::Cancel).await;

    let mut said = String::new();
    let ended = async {
        let mut line = String::new();
        loop {
            line.clear();
            assert!(reader.read_line(&mut line).await.unwrap() > 0, "{said}");
            match serde_json::from_str::<ServerMsg>(&line).unwrap() {
                ServerMsg::Stderr { text } => said.push_str(&text),
                ServerMsg::Done { exit_code } => return exit_code,
                _ => {}
            }
        }
    };
    let code = tokio::time::timeout(Duration::from_secs(20), ended)
        .await
        .expect("the wait ends");
    assert_eq!(code, Code::Interrupted.number());
    assert!(said.contains("stopped: nothing is saved"), "{said}");
    assert!(host.servers.lock().unwrap().servers.is_empty());
}

#[test]
fn open_or_delegate_clears_stale_ipc_file_when_lock_is_free() {
    let f = Folder::new();
    std::fs::write(
        f.data().join(ENDPOINT_FILE),
        r#"{"version":2,"port":9,"token":"stale","pid":1}"#,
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

/// What the window would have changed since a handed command read the settings stays, and the
/// command's own change is made on it: the settings are the app's, changed in its turn, never a
/// copy read from the disk and written back over the app's.
#[tokio::test(flavor = "multi_thread")]
async fn a_handed_command_changes_the_apps_own_settings() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    // The window agreed to send to a provider, held in the app's memory and not yet in the
    // file a command line standing alone would read.
    let agreed = ProviderId::new("mistral");
    host.settings
        .lock()
        .unwrap()
        .ai_consent
        .push(agreed.clone());
    let (_, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["settings", "set", "default_ceiling_usd", "12.5"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    let now = host.settings.lock().unwrap().clone();
    assert_eq!(now.default_ceiling_usd, Some(12.5));
    assert!(
        now.ai_consent.contains(&agreed),
        "the window's consent stays"
    );
    // Saved by the app, as it holds them.
    let (saved, _) = Settings::load(&f.data().join("settings.json"));
    assert_eq!(saved.default_ceiling_usd, Some(12.5));
    assert!(saved.ai_consent.contains(&agreed));
}

/// A table a handed command writes is recorded in the app's own list of exported files, the
/// one its window asks before the next export replaces a file: no second list is opened.
#[tokio::test(flavor = "multi_thread")]
async fn a_handed_export_is_recorded_in_the_apps_own_list() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let (_, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["spending", "export", "spent.xlsx"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert!(host.exports.wrote(&f.dir.path().join("spent.xlsx")));
    assert!(host.exports.wrote(&f.dir.path().join("spent.csv")));
}

/// A project made, renamed, kept on this computer or deleted by a handed command is told to the
/// app, whose window lists the projects, and whose Settings says which one kept here holds a
/// copy back from the second place; so are jobs renamed or deleted. A command that only reads
/// tells it nothing.
#[tokio::test(flavor = "multi_thread")]
async fn what_a_handed_command_changed_of_the_lists_is_told_to_the_app() {
    let (f, _server, engine, host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    std::fs::write(
        f.dir.path().join("letter.pdf"),
        kalamu_media::sample_pdf(&[(595.0, 842.0)], false),
    )
    .unwrap();
    let handed = async |args: &[&str]| {
        host.changes.lock().unwrap().clear();
        let (_, err, code) = send_command(endpoint.port, &endpoint.token, args, f.dir.path()).await;
        assert_eq!(code, Some(0), "{args:?}: {err}");
        host.changes.lock().unwrap().clone()
    };
    let listed = Changed {
        projects: true,
        ..Changed::default()
    };
    let kept = Changed {
        kept: true,
        ..listed
    };
    for (args, told) in [
        (vec!["projects", "new", "Interviews"], vec![listed]),
        (vec!["projects", "show", "interviews"], vec![]),
        (vec!["projects", "keep", "interviews"], vec![kept]),
        (vec!["projects", "lift-lock", "interviews"], vec![kept]),
        (vec!["projects", "delete", "interviews"], vec![kept]),
    ] {
        assert_eq!(handed(&args).await, told, "{args:?}");
    }

    // A run says itself, by its progress, that there is one job more; the project it is made
    // for, as soon as it is made, then that it has a document.
    let run = ["run", "--pipeline", "letters", "letter.pdf", "--out", "out"];
    let mut for_a_project = run.to_vec();
    for_a_project.extend(["--project", "Letters", "--make-project"]);
    assert_eq!(handed(&for_a_project).await, vec![listed, listed]);
    assert_eq!(handed(&run).await, vec![]);
    let id = engine.jobs().unwrap()[0].id.to_string();
    let jobs = Changed {
        jobs: true,
        ..Changed::default()
    };
    assert_eq!(handed(&["jobs"]).await, vec![]);
    assert_eq!(handed(&["rename", &id, "Letters, 1912"]).await, vec![jobs]);
    assert_eq!(handed(&["delete", &id, "--yes"]).await, vec![jobs]);
}

/// `pause` and `cancel` reach the job the open app runs, as its page's buttons do; a job that
/// does not run is said to be what it is.
#[tokio::test(flavor = "multi_thread")]
async fn a_job_the_app_runs_is_paused_and_cancelled_from_a_terminal() {
    let (f, _server, engine, _host) = start_live_with_host(Duration::from_millis(100)).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let work = f.dir.path().to_path_buf();
    let send =
        async |args: &[&str]| send_command(endpoint.port, &endpoint.token, args, &work).await;
    for (name, pages, stop, event, status, ends) in [
        (
            "a.pdf",
            60,
            "pause",
            "job_pausing",
            JobStatus::Paused,
            Code::Paused,
        ),
        (
            "b.pdf",
            61,
            "cancel",
            "job_cancelling",
            JobStatus::Cancelled,
            Code::Unfinished,
        ),
    ] {
        let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(work.join(name), pdf).unwrap();
        let read = ["run", "--pipeline", "letters", name, "--out", "out"];
        let run = send(&read);
        let stopped = async {
            let id = loop {
                let running = engine.running_jobs();
                match running.first() {
                    Some(id) => break *id,
                    None => tokio::time::sleep(Duration::from_millis(5)).await,
                }
            };
            let asked = id.to_string();
            let (said, err, code) = send(&["--json", stop, &asked]).await;
            assert_eq!(code, Some(0), "{stop}: {err}");
            assert!(said[0].contains(event), "{stop}: {said:?}");
            id
        };
        let ((_, _, code), id) = tokio::join!(run, stopped);
        assert_eq!(code, Some(ends.number()), "{stop}");
        assert_eq!(engine.job(id).unwrap().status, status);

        // Asked again once it no longer runs, it is told so rather than that it was done.
        let (said, err, code) = send(&[stop, &id.to_string()]).await;
        assert_eq!(code, Some(Code::Usage.number()), "{said:?} {err}");
        assert!(err.contains("does not run now"), "{err}");
    }
}

/// `delete` handed to the app takes the job's text out of the index the app searches.
#[tokio::test(flavor = "multi_thread")]
async fn a_job_deleted_by_a_handed_command_leaves_the_apps_search_index() {
    let (f, _server, engine, _host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let work = f.dir.path().to_path_buf();
    let pdf = kalamu_media::sample_pdf(&[(595.0, 842.0)], false);
    std::fs::write(work.join("letter.pdf"), pdf).unwrap();
    let handed = async |args: &[&str]| {
        let (_, err, code) = send_command(endpoint.port, &endpoint.token, args, &work).await;
        assert_eq!(code, Some(0), "{args:?}: {err}");
    };
    handed(&["run", "--pipeline", "letters", "letter.pdf", "--out", "out"]).await;
    let job = engine.jobs().unwrap()[0].id;
    let id = job.to_string();
    handed(&["projects", "new", "Letters"]).await;
    handed(&["projects", "link", "letters", &id]).await;
    handed(&["projects", "search", "letters", "engine"]).await;
    assert_eq!(super::project_search::indexed(&f.data()), [job]);
    handed(&["delete", &id, "--yes"]).await;
    assert!(super::project_search::indexed(&f.data()).is_empty());
}

/// A project kept on this computer from a terminal, or a job tied to one that is, stops the job
/// the app is running on its files, which would have gone on sending them.
#[tokio::test(flavor = "multi_thread")]
async fn a_handed_command_that_keeps_a_project_pauses_the_apps_running_job() {
    let (f, _server, engine, _host) = start_live_with_host(Duration::from_millis(100)).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let work = f.dir.path().to_path_buf();
    let handed = async |args: &[&str]| {
        let (_, err, code) = send_command(endpoint.port, &endpoint.token, args, &work).await;
        assert_eq!(code, Some(0), "{args:?}: {err}");
    };
    handed(&["projects", "new", "Letters"]).await;
    for (name, pages, link_first) in [("a.pdf", 60, true), ("b.pdf", 61, false)] {
        let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(work.join(name), pdf).unwrap();
        let args = ["run", "--pipeline", "letters", name, "--out", "out"];
        let run = send_command(endpoint.port, &endpoint.token, &args, &work);
        let keep = async {
            let job = loop {
                let jobs = engine.jobs().unwrap();
                match jobs.iter().find(|j| j.status == JobStatus::Running) {
                    Some(job) => break job.id.to_string(),
                    None => tokio::time::sleep(Duration::from_millis(5)).await,
                }
            };
            if link_first {
                handed(&["projects", "link", "letters", &job]).await;
                handed(&["projects", "keep", "letters"]).await;
            } else {
                handed(&["projects", "link", "letters", &job]).await;
            }
        };
        let ((_, _, code), ()) = tokio::join!(run, keep);
        assert_eq!(code, Some(Code::Paused.number()), "{name}");
    }
}

/// `copies second-place` handed to the app tells it what became of the copy, and that the place
/// was given up: Settings in the open window would otherwise show the launch's answer.
#[tokio::test(flavor = "multi_thread")]
async fn a_second_place_chosen_by_a_handed_command_is_told_to_the_app() {
    use kalamu_shell::second_place::Second;
    use kalamu_store::protect::Sending;
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let place = f.dir.path().join("usb");
    std::fs::create_dir_all(&place).unwrap();
    let place = place.to_string_lossy().to_string();
    // Only checked: nothing is chosen, and the app is told nothing.
    let (_, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["copies", "second-place", &place, "--check"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert!(host.second.lock().unwrap().is_empty());

    let (_, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["copies", "second-place", &place, "--yes"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    // No daily copy is made in this folder yet: said so, rather than left as it was.
    assert_eq!(
        *host.second.lock().unwrap(),
        [Some(Second::Sending(Sending::NoCopy))]
    );

    let (_, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["copies", "second-place", "--none"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(host.second.lock().unwrap().last(), Some(&None));
}

/// `keys save` and `keys remove` handed to the app go through the app's keychain, the one its
/// engine's keys are read through, and `keys` reads it back.
#[tokio::test(flavor = "multi_thread")]
async fn a_handed_key_is_saved_and_removed_through_the_apps_keychain() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let gemini = ProviderId::new("gemini");
    let (out, err, code) = send_command_with(
        endpoint.port,
        &endpoint.token,
        &["keys", "save", "gemini"],
        f.dir.path(),
        "AIza-a-key-typed-in-the-terminal\n",
    )
    .await;
    assert_eq!(code, Some(0), "{err} {out:?}");
    assert_eq!(
        host.keychain.read(&gemini).unwrap().as_deref(),
        Some("AIza-a-key-typed-in-the-terminal")
    );
    assert!(!format!("{out:?}{err}").contains("AIza"), "never said back");
    let (out, _, _) = send_command(endpoint.port, &endpoint.token, &["keys"], f.dir.path()).await;
    assert!(
        out.iter()
            .any(|l| l.starts_with("gemini") && l.contains("saved in the system keychain")),
        "{out:?}"
    );
    let (_, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["keys", "remove", "gemini"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(host.keychain.read(&gemini).unwrap(), None);
}

/// A connection that says nothing, or too much, before it proved itself is dropped: within a
/// moment, and before more than a short line is read.
#[tokio::test(flavor = "multi_thread")]
async fn a_connection_that_does_not_prove_itself_is_dropped() {
    let (f, _server, _engine, _) = start_live(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    // Silent: closed by the app once the handshake's moment is over.
    let mut silent = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port))
        .await
        .unwrap();
    let mut rest = Vec::new();
    let closed = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::io::AsyncReadExt::read_to_end(&mut silent, &mut rest),
    )
    .await;
    assert!(matches!(closed, Ok(Ok(0))), "{closed:?}");

    // A first line far longer than a `Hello`: closed without a welcome.
    let mut long = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port))
        .await
        .unwrap();
    let _ = long.write_all(&vec![b'x'; 64 * 1024]).await;
    let mut rest = Vec::new();
    let closed = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::io::AsyncReadExt::read_to_end(&mut long, &mut rest),
    )
    .await;
    // Closed, or reset with what it wrote unread: never welcomed.
    assert!(closed.is_ok(), "the connection was left open");
    assert!(rest.is_empty(), "{}", String::from_utf8_lossy(&rest));

    // Connections held open at their handshake do not keep a command line out for long.
    let mut held = Vec::new();
    for _ in 0..32 {
        held.push(
            TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port))
                .await
                .unwrap(),
        );
    }
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let (out, err, code) =
        send_command(endpoint.port, &endpoint.token, &["jobs"], f.dir.path()).await;
    assert_eq!(code, Some(0), "{err} {out:?}");
}

/// The command line hands nothing to a program that answers on the port without proving it
/// holds the launch's token (a stale file's port taken by something else).
#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_handed_to_what_does_not_prove_it_is_the_app() {
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    let impostor = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let (read_half, mut write_half) = stream.into_split();
        let mut reader = BufReader::new(read_half);
        let mut hello = String::new();
        reader.read_line(&mut hello).await.unwrap();
        let welcome = ServerMsg::Welcome {
            nonce: handshake::fresh(),
            proof: handshake::app_proof("not the token", "nor the nonce", "at all"),
        };
        let mut bytes = serde_json::to_vec(&welcome).unwrap();
        bytes.push(b'\n');
        write_half.write_all(&bytes).await.unwrap();
        // Everything the command line sends after the welcome.
        let mut rest = String::new();
        let _ = tokio::io::AsyncReadExt::read_to_string(&mut reader, &mut rest).await;
        (hello, rest)
    });
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .unwrap();
    let refused = ipc::run_client_over_stream(
        stream,
        "the launch's token".into(),
        vec!["keys".into(), "save".into(), "gemini".into()],
        terminal(Path::new("/a/private/folder"), "AIza-a-key"),
    )
    .await
    .unwrap_err();
    assert_eq!(refused.code(), Code::InUse);
    let (hello, rest) = impostor.await.unwrap();
    assert!(hello.contains("\"hello\""), "{hello}");
    assert!(rest.is_empty(), "handed over: {rest}");
    assert!(!hello.contains("the launch's token"));
}

/// A whole command through the client the command line runs: both proofs, then the output.
#[tokio::test(flavor = "multi_thread")]
async fn the_command_lines_own_client_proves_itself_and_runs() {
    let (f, _server, _engine, _) = start_live(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    assert_eq!(endpoint.app_version, env!("CARGO_PKG_VERSION"));
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port))
        .await
        .unwrap();
    let code = ipc::run_client_over_stream(
        stream,
        endpoint.token,
        vec!["jobs".into()],
        terminal(f.dir.path(), ""),
    )
    .await
    .unwrap();
    assert_eq!(code, 0);
}

/// A handed command runs on a thread of its own with the command line's stack, where waiting
/// on a call from code that is not `async` holds no thread of the runtime's.
#[tokio::test(flavor = "multi_thread")]
async fn a_handed_command_runs_on_a_thread_of_its_own() {
    let code = ipc::on_command_thread(async {
        assert_eq!(std::thread::current().name(), Some("kalamu-cli"));
        // More than a runtime thread's 2 MiB of stack, used.
        let deep = std::hint::black_box([1u8; 6 * 1024 * 1024]);
        // A wait where it stands, as the commands that are not `async` wait, with the tasks
        // it spawned run by the runtime meanwhile.
        let handle = tokio::runtime::Handle::current();
        let waited = tokio::task::block_in_place(|| {
            handle.block_on(async { tokio::spawn(async { 7u8 }).await.unwrap() })
        });
        waited + deep[deep.len() - 1]
    })
    .await;
    assert_eq!(code, Some(8));
    // A command that panics ends as an error, the app's connection with it.
    let panicked =
        ipc::on_command_thread(async { panic!("a command panicked (expected in this test)") })
            .await;
    assert_eq!(panicked, None);
}

#[test]
fn the_command_line_says_what_the_open_app_will_not_read_or_is() {
    let endpoint = |version: &str| ipc::Endpoint {
        version: PROTOCOL_VERSION,
        port: 1,
        token: "t".into(),
        pid: 1,
        app_version: version.into(),
    };
    // The same version, no key in the environment: nothing to say.
    assert!(ipc::notes_before_handing_over(&endpoint("1.2.3"), "1.2.3", &[]).is_empty());
    // An app that did not say its version is not called another one.
    assert!(ipc::notes_before_handing_over(&endpoint(""), "1.2.3", &[]).is_empty());
    let notes = ipc::notes_before_handing_over(
        &endpoint("1.3.0"),
        "1.2.3",
        &["KALAMU_GEMINI_API_KEY".into()],
    );
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes[0].contains("1.3.0") && notes[0].contains("1.2.3"));
    assert!(notes[1].contains("KALAMU_GEMINI_API_KEY") && notes[1].contains("not read"));

    // The keys an environment holds, by name: set and not blank, Kalamu's own variables only.
    let vars = [
        ("KALAMU_OPENAI_API_KEY", "sk-secret"),
        ("KALAMU_GEMINI_API_KEY", "AIza-secret"),
        ("KALAMU_MISTRAL_API_KEY", "  "),
        ("KALAMU__API_KEY", "x"),
        ("GEMINI_API_KEY", "x"),
        ("KALAMU_PANIC_TEST", "1"),
    ]
    .map(|(name, value)| (name.into(), value.into()));
    let named = crate::keys::environment_keys(vars.into_iter());
    assert_eq!(named, ["KALAMU_GEMINI_API_KEY", "KALAMU_OPENAI_API_KEY"]);
}

/// An app of a release whose channel this command line does not speak is told apart from one
/// with no channel at all.
#[tokio::test]
async fn an_app_speaking_another_channel_is_said_so() {
    let f = Folder::new();
    std::fs::write(
        f.data().join(ENDPOINT_FILE),
        r#"{"version":1,"port":9,"token":"t","pid":1}"#,
    )
    .unwrap();
    assert!(ipc::read_endpoint(&f.data()).is_none());
    let refused = ipc::connect_and_run(&f.data(), vec!["jobs".into()], false)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), Code::InUse);
    assert!(refused.to_string().contains("local channel"), "{refused}");
}

fn a_server() -> kalamu_catalog::OwnServers {
    kalamu_catalog::OwnServers {
        servers: vec![kalamu_catalog::OwnServer {
            id: ProviderId::new("own-0000abcd"),
            name: "Mac mini".into(),
            address: "http://192.168.1.20:11434".into(),
            dialect: kalamu_core::Dialect::Ollama,
            key: false,
            at_once: 1,
            models: Vec::new(),
            another_computer: false,
            memory_gb: None,
        }],
    }
}

/// A server removed by a handed command is removed from the app's own list, and the consent
/// given to it withdrawn from the app's own settings: a save from the window, made on those,
/// cannot bring it back.
#[tokio::test(flavor = "multi_thread")]
async fn a_server_removed_by_a_handed_command_leaves_the_apps_own_state() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let id = ProviderId::new("own-0000abcd");
    *host.servers.lock().unwrap() = a_server();
    // Agreed in the window, in the app's memory only.
    host.settings.lock().unwrap().ai_consent.push(id.clone());
    let (out, err, code) = send_command(
        endpoint.port,
        &endpoint.token,
        &["servers", "remove", "Mac mini", "--yes"],
        f.dir.path(),
    )
    .await;
    assert_eq!(code, Some(0), "{err} {out:?}");
    assert!(host.servers.lock().unwrap().servers.is_empty());
    assert!(!host.settings.lock().unwrap().ai_consent.contains(&id));
    let (saved, _) = Settings::load(&f.data().join("settings.json"));
    assert!(!saved.ai_consent.contains(&id));
    // Nothing for the app to read again: it was the app's state that changed.
    assert!(host.changes.lock().unwrap().is_empty());
}

/// Servers the window changed while a handed command worked are not written over.
#[tokio::test(flavor = "multi_thread")]
async fn servers_changed_in_the_window_meanwhile_are_kept() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let mut shell = f.shell();
    shell.host = Some(host.clone());
    let read = shell.servers().unwrap();
    *host.servers.lock().unwrap() = a_server();
    let refused = shell
        .publish_servers(&read, &kalamu_catalog::OwnServers::default())
        .unwrap_err();
    assert!(
        refused.to_string().contains("run the command again"),
        "{refused}"
    );
    assert_eq!(*host.servers.lock().unwrap(), a_server());
    // From the list as it now is, the change goes through.
    let read = shell.servers().unwrap();
    shell
        .publish_servers(&read, &kalamu_catalog::OwnServers::default())
        .unwrap();
    assert!(host.servers.lock().unwrap().servers.is_empty());
}

/// The terminal a command is handed over from by the client the command line runs: a script's
/// in `cwd`, with `piped` on its standard input.
fn terminal(cwd: &Path, piped: &str) -> ipc::Terminal {
    ipc::Terminal {
        cwd: cwd.to_path_buf(),
        stdin_is_tty: false,
        stderr_is_tty: false,
        input: Box::new(std::io::Cursor::new(piped.to_string())),
        listen_ctrl_c: false,
    }
}

/// A command handed to the app of `f`'s data folder from there, with `piped` on its standard
/// input.
async fn piped_to(f: &Folder, args: &[&str], piped: &str) -> Result<u8, CliError> {
    let endpoint = ipc::read_endpoint(&f.data()).unwrap();
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port))
        .await
        .unwrap();
    ipc::run_client_over_stream(
        stream,
        endpoint.token,
        args.iter().map(|a| (*a).to_string()).collect(),
        terminal(f.dir.path(), piped),
    )
    .await
}

/// A list of files piped to a command (`--files-from -`) reaches it while Kalamu is open, each
/// looked for where the command was typed.
#[tokio::test(flavor = "multi_thread")]
async fn a_list_of_files_is_piped_to_the_open_app() {
    let (f, _server, engine, _host) = start_live_with_host(Duration::ZERO).await;
    for (pages, name) in [(1, "été.pdf"), (2, "hiver.pdf")] {
        let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(f.dir.path().join(name), pdf).unwrap();
    }
    let run = ["run", "-p", "letters", "--out", "out", "--files-from", "-"];
    let ended = piped_to(&f, &run, "été.pdf\n\nhiver.pdf\n").await;
    assert_eq!(ended.unwrap(), 0);
    let job = engine.jobs().unwrap().remove(0);
    assert_eq!((job.source_count, job.pieces_finished), (2, 3));

    let nothing = piped_to(&f, &run, "\n").await;
    assert_eq!(nothing.unwrap(), Code::Usage.number());
    assert_eq!(engine.jobs().unwrap().len(), 1);
}

/// A key piped to `servers` while Kalamu is open reaches the command that reads it, asked for
/// when it is read: with `--asks-key`, and when a server's new address asks for its key again,
/// which nothing in the arguments says.
#[tokio::test(flavor = "multi_thread")]
async fn a_server_s_key_is_piped_to_the_open_app() {
    let (f, _server, _engine, host) = start_live_with_host(Duration::ZERO).await;
    let mock = super::servers::ollama(true).await;
    let elsewhere = super::servers::ollama(true).await;
    let handed = async |args: &[&str], key: &str| piped_to(&f, args, key).await;
    let add = ["servers", "add", &mock.uri(), "--name", "Atelier"].map(String::from);
    let mut add: Vec<&str> = add.iter().map(String::as_str).collect();
    add.push("--asks-key");
    assert_eq!(handed(&add, "first-key\n").await.unwrap(), 0);
    let id = host.servers.lock().unwrap().servers[0].id.clone();
    let kept = || host.keychain.read(&id).unwrap();
    assert_eq!(kept().as_deref(), Some("first-key"));

    let moved = ["servers", "try", "Atelier", "--address", &elsewhere.uri()].map(String::from);
    let moved: Vec<&str> = moved.iter().map(String::as_str).collect();
    assert_eq!(handed(&moved, "second-key\n").await.unwrap(), 0);
    assert_eq!(kept().as_deref(), Some("second-key"));

    // More than is handed over is refused, never cut, and the command ends with it.
    let long = "k".repeat(ipc::MOST_PIPED + 1);
    let refused = handed(&add, &long).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("15 MB")),
        "{refused:?}"
    );
    assert_eq!(host.servers.lock().unwrap().servers.len(), 1);
}

/// What is piped is taken whole or refused: cut, a text would be read as if it were all there.
#[test]
fn what_is_piped_is_whole_or_refused() {
    let words = "ligne\n".repeat(1000);
    assert_eq!(ipc::piped(words.as_bytes()).unwrap(), words);
    let most = ipc::MOST_PIPED;
    assert!(ipc::piped("a".repeat(most - 2).as_bytes()).is_ok());
    let refused = ipc::piped("a".repeat(most + 1).as_bytes());
    assert!(matches!(refused, Err(crate::CliError::Usage(ref m)) if m.contains("15 MB")));
    // Escaped as it travels, its line breaks take two bytes each.
    assert!(ipc::piped("\n".repeat(most - 2).as_bytes()).is_err());
    // Read as a file is: a program on Windows writes UTF-16 or its own page.
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("Été à Gao\r\n".encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(ipc::piped(utf16.as_slice()).unwrap(), "Été à Gao\r\n");
    let latin: Vec<u8> = "Été à Gao".chars().map(|c| c as u8).collect();
    assert_eq!(ipc::piped(latin.as_slice()).unwrap(), "Été à Gao");
    assert_eq!(ipc::piped("\u{feff}Été".as_bytes()).unwrap(), "Été");
}

/// Settings that cannot be read hold the spending limits and what was agreed to be sent: the
/// command line stops rather than work without them, and leaves the file for the app.
#[test]
fn settings_that_cannot_be_read_stop_the_command_line() {
    let f = Folder::new();
    let file = f.data().join("settings.json");
    std::fs::write(&file, "{ not json").unwrap();
    let opened = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(Vec::new()),
            keys: Arc::new(CliKeys::given(&[])),
        },
    );
    let Err(refused) = opened else {
        panic!("opened without its settings");
    };
    assert!(refused.to_string().contains("spending limits"), "{refused}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{ not json");
}

/// A list of servers that cannot be read stops it too, and is left for the app, which says where
/// it sets it aside: set aside here, the servers would be gone with nobody told.
#[test]
fn servers_that_cannot_be_read_stop_the_command_line() {
    let f = Folder::new();
    let file = f.data().join("servers.json");
    std::fs::write(&file, "{ not json").unwrap();
    let opened = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(Vec::new()),
            keys: Arc::new(CliKeys::given(&[])),
        },
    );
    let Err(refused) = opened else {
        panic!("opened without the servers");
    };
    assert!(refused.to_string().contains("servers.json"), "{refused}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{ not json");
}

/// `--allow-send` agrees for the command it is given to: the search by meaning it was given to is
/// the open app's, which goes on after the command. The next command, and a question from the
/// app's own window, are asked again, and nothing is sent for them.
#[tokio::test(flavor = "multi_thread")]
async fn allow_send_ends_with_its_command_for_the_open_app_s_search_by_meaning() {
    let s = super::project_search::Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    let project = s.letters(&shell).await;
    let model = "openai/text-embedding-3-small";
    super::project_search::ok(&shell, &["meaning", "letters", "choose", model]);
    let (live, _host) = opened(&shell);
    let _server = ipc::serve(live.clone()).await.unwrap();
    let endpoint = ipc::read_endpoint(&s.f.data()).unwrap();
    let run = async |last: &[&str]| {
        let mut args = vec!["projects", "meaning", "letters"];
        args.extend_from_slice(last);
        send_command(endpoint.port, &endpoint.token, &args, s.f.dir.path())
            .await
            .2
    };
    let refused = Some(Code::Consent.number());

    assert_eq!(run(&["prepare"]).await, refused);
    assert_eq!(run(&["ask", "the market"]).await, refused);
    assert!(s.cloud.calls().is_empty());

    assert_eq!(run(&["prepare", "--allow-send"]).await, Some(0));
    let sent = s.cloud.calls().len();
    assert!(sent > 0);
    let choice = live.meaning.status(project).unwrap().choice.unwrap();
    assert!(choice.consented_at.is_none(), "never recorded");

    assert_eq!(run(&["ask", "the market"]).await, refused);
    let question = kalamu_search::MeaningRequest {
        query: "the market".into(),
        collection: None,
        tag: None,
        task: None,
        review: kalamu_search::ReviewFilter::Any,
        results: kalamu_search::ResultPolicy::Preferred,
        include_media: false,
    };
    assert!(matches!(
        live.meaning.search(project, question).await,
        Err(kalamu_engine::MeaningError::NoConsent(_))
    ));
    assert_eq!(s.cloud.calls().len(), sent, "nothing sent for either");

    // Agreed to again, for that one.
    assert_eq!(run(&["ask", "the market", "--allow-send"]).await, Some(0));
    assert_eq!(s.cloud.calls().len(), sent + 1);
    assert_eq!(run(&["ask", "the market"]).await, refused);
}
