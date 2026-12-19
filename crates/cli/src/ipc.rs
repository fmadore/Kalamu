//! Local loopback channel between the open desktop app and `kalamu-cli` (#345).
//!
//! When Kalamu's window is open on a data folder, it holds `kalamu.lock` and starts a loopback
//! TCP listener (`127.0.0.1:0`) described by `<data_dir>/kalamu-ipc.json` (port, PID, and a
//! per-launch 244-bit random hex token, restricted to the current user). When `kalamu-cli` finds
//! `kalamu.lock` held by the app, it connects there instead of refusing with exit code 3, hands
//! over its arguments, working directory and terminal state, streams stdout/stderr/prompts and
//! `Ctrl+C` back and forth, and lets the app's single live `Engine` run the command. Jobs started
//! from a terminal then appear live in the app window, sharing the cache, spending limits,
//! provider rate gates and offline model memory.
//!
//! When the app is closed, `kalamu-cli` takes `kalamu.lock` as before and runs standalone.

use std::io::{BufRead, IsTerminal, Read, Write};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use kalamu_core::Embedder;
use kalamu_engine::{Engine, Meaning};
use kalamu_search::Search;
use kalamu_store::SqliteStore;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc as tokio_mpsc, watch};
use tokio::task::AbortHandle;
use uuid::Uuid;

use crate::exit::CliError;
use crate::session::{ClientMsg, PROTOCOL_VERSION, ServerMsg, Session};

/// Name of the per-launch IPC descriptor written inside the data folder.
pub const ENDPOINT_FILE: &str = "kalamu-ipc.json";

/// Maximum bytes read for a single NDJSON request/message line (16 MiB).
const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

/// How often `kalamu-cli` retries reading `kalamu-ipc.json` when the app has just acquired
/// `kalamu.lock` and is still finishing start-up.
const CONNECT_TRIES: u32 = 8;
const CONNECT_WAIT: Duration = Duration::from_millis(150);

/// What the running app writes to `<data_dir>/kalamu-ipc.json` while its listener is active.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Endpoint {
    pub version: u32,
    pub port: u16,
    pub token: String,
    pub pid: u32,
}

/// Which on-disk app state a delegated CLI command may have mutated, so the running desktop app
/// can reload its in-memory copies and notify its webview.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Changed {
    pub settings: bool,
    pub servers: bool,
    pub catalog: bool,
    pub offline: bool,
    pub pipelines: bool,
    pub workflows: bool,
    pub profiles: bool,
    pub questions: bool,
}

impl Changed {
    pub fn any(self) -> bool {
        self.settings
            || self.servers
            || self.catalog
            || self.offline
            || self.pipelines
            || self.workflows
            || self.profiles
            || self.questions
    }
}

/// Live handles owned by the running desktop app, shared with CLI commands arriving over IPC.
pub struct LiveApp {
    pub engine: Arc<Engine>,
    pub store: Arc<SqliteStore>,
    pub search: Arc<Search>,
    pub meaning: Arc<Meaning>,
    pub data: PathBuf,
    pub logs: PathBuf,
    pub embedders: Vec<Arc<dyn Embedder>>,
    pub on_changed: Arc<dyn Fn(Changed) + Send + Sync>,
}

/// Running local IPC listener; removes `kalamu-ipc.json` and stops accepting on drop or [`stop`].
pub struct IpcServer {
    endpoint_path: PathBuf,
    port: u16,
    abort: AbortHandle,
}

impl IpcServer {
    /// Port bound on `127.0.0.1` (for diagnostics and tests).
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Stops accepting new connections and deletes `kalamu-ipc.json`.
    pub fn stop(&self) {
        self.abort.abort();
        let _ = std::fs::remove_file(&self.endpoint_path);
    }
}

impl Drop for IpcServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Starts the loopback IPC server on `127.0.0.1:0` and writes `<data>/kalamu-ipc.json`
/// atomically with user-only permissions.
pub async fn serve(app: Arc<LiveApp>) -> std::io::Result<IpcServer> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let port = listener.local_addr()?.port();
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let endpoint = Endpoint {
        version: PROTOCOL_VERSION,
        port,
        token: token.clone(),
        pid: std::process::id(),
    };
    let endpoint_path = app.data.join(ENDPOINT_FILE);
    write_endpoint(&app.data, &endpoint)?;
    let expected = Arc::new(token);
    let task = tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _peer)) => {
                    let app = Arc::clone(&app);
                    let expected = Arc::clone(&expected);
                    tokio::spawn(async move {
                        handle_connection(stream, app, expected).await;
                    });
                }
                Err(e) => {
                    tracing::warn!(error = %e, "local CLI channel accept error");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    });
    Ok(IpcServer {
        endpoint_path,
        port,
        abort: task.abort_handle(),
    })
}

/// Removes any stale `kalamu-ipc.json` left by a crashed app (called once `kalamu-cli` holds
/// `kalamu.lock` standalone).
pub fn remove_endpoint(data: &Path) {
    let _ = std::fs::remove_file(data.join(ENDPOINT_FILE));
}

/// Reads `<data>/kalamu-ipc.json`, if present and well-formed.
pub fn read_endpoint(data: &Path) -> Option<Endpoint> {
    let text = std::fs::read_to_string(data.join(ENDPOINT_FILE)).ok()?;
    let endpoint: Endpoint = serde_json::from_str(&text).ok()?;
    (endpoint.version == PROTOCOL_VERSION && endpoint.port != 0 && !endpoint.token.is_empty())
        .then_some(endpoint)
}

fn write_endpoint(data: &Path, endpoint: &Endpoint) -> std::io::Result<()> {
    std::fs::create_dir_all(data)?;
    let body = serde_json::to_vec(endpoint)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut temp = tempfile::NamedTempFile::new_in(data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    temp.write_all(&body)?;
    temp.as_file().sync_all()?;
    temp.persist(data.join(ENDPOINT_FILE))
        .map_err(|e| e.error)?;
    Ok(())
}

/// Constant-time equality for comparing session tokens.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn read_bounded_line<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
) -> std::io::Result<Option<String>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((MAX_LINE_BYTES + 1) as u64);
    let n = limited.read_until(b'\n', &mut buf).await?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_LINE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "IPC line exceeded size limit",
        ));
    }
    String::from_utf8(buf)
        .map(Some)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

async fn write_msg<W: tokio::io::AsyncWrite + Unpin>(
    writer: &mut W,
    msg: &impl Serialize,
) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec(msg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    bytes.push(b'\n');
    writer.write_all(&bytes).await?;
    writer.flush().await
}

async fn handle_connection(stream: TcpStream, app: Arc<LiveApp>, expected_token: Arc<String>) {
    let _ = stream.set_nodelay(true);
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let Ok(Some(first)) = read_bounded_line(&mut reader).await else {
        return;
    };
    let Ok(ClientMsg::Run {
        version,
        token,
        args,
        cwd,
        stdin_is_tty,
        stderr_is_tty,
        stdin_data,
    }) = serde_json::from_str::<ClientMsg>(&first)
    else {
        return;
    };
    if version != PROTOCOL_VERSION || !ct_eq(token.as_bytes(), expected_token.as_bytes()) {
        return;
    }

    let (server_tx, mut server_rx) = tokio_mpsc::unbounded_channel::<ServerMsg>();
    let (prompt_tx, prompt_rx) = mpsc::channel::<Option<String>>();
    let (cancel_tx, cancel_rx) = watch::channel(0u32);

    let writer_task = tokio::spawn(async move {
        while let Some(msg) = server_rx.recv().await {
            if write_msg(&mut write_half, &msg).await.is_err() {
                break;
            }
        }
    });

    let reader_task = tokio::spawn(async move {
        let mut cancels = 0u32;
        while let Ok(Some(line)) = read_bounded_line(&mut reader).await {
            match serde_json::from_str::<ClientMsg>(&line) {
                Ok(ClientMsg::Cancel) => {
                    cancels = cancels.saturating_add(1);
                    let _ = cancel_tx.send(cancels);
                }
                Ok(ClientMsg::PromptReply { line }) => {
                    let _ = prompt_tx.send(line);
                }
                _ => {}
            }
        }
        // Client disconnected: unblock any prompt and nudge long-running loops to stop.
        drop(prompt_tx);
        let _ = cancel_tx.send(cancels.saturating_add(1));
    });

    let session = Arc::new(Session::new(
        server_tx.clone(),
        prompt_rx,
        cancel_rx,
        cwd,
        stdin_is_tty,
        stderr_is_tty,
        stdin_data,
    ));
    let exit_code = crate::session::scope(session, crate::run_connected(&app, args)).await;
    let _ = server_tx.send(ServerMsg::Done { exit_code });
    drop(server_tx);
    reader_task.abort();
    let _ = writer_task.await;
}

/// Connects to the running desktop app for `data`, delegates `args`, streams output and `Ctrl+C`,
/// and returns its exit code. Returns `Ok(None)` when no reachable IPC server is present for
/// `data` (e.g. an older Kalamu version), letting the caller fall back to `CliError::InUse`.
pub async fn connect_and_run(
    data: &Path,
    args: Vec<String>,
    no_keychain: bool,
) -> Result<Option<ExitCode>, CliError> {
    let mut connected: Option<(TcpStream, Endpoint)> = None;
    for attempt in 0..CONNECT_TRIES {
        if attempt > 0 {
            tokio::time::sleep(CONNECT_WAIT).await;
        }
        let Some(endpoint) = read_endpoint(data) else {
            continue;
        };
        if let Ok(stream) = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port)).await {
            connected = Some((stream, endpoint));
            break;
        }
    }
    let Some((stream, endpoint)) = connected else {
        return Ok(None);
    };
    if no_keychain {
        return Err(CliError::Usage(
            "--no-keychain cannot be used while Kalamu is open on this data folder (the running \
             app uses its own keychain); close Kalamu or pass --data-dir"
                .into(),
        ));
    }

    let stdin_is_tty = std::io::stdin().is_terminal();
    let stderr_is_tty = std::io::stderr().is_terminal();
    let stdin_data = if !stdin_is_tty && command_reads_stdin(&args) {
        let mut buf = String::new();
        std::io::stdin()
            .take(MAX_LINE_BYTES as u64)
            .read_to_string(&mut buf)
            .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")))?;
        Some(buf)
    } else {
        None
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    let code = run_client_over_stream(
        stream,
        endpoint.token,
        args,
        cwd,
        stdin_is_tty,
        stderr_is_tty,
        stdin_data,
        true,
    )
    .await?;
    Ok(Some(ExitCode::from(code)))
}

/// Whether `args` expects piped standard input (`-` file argument or `keys save`).
fn command_reads_stdin(args: &[String]) -> bool {
    args.iter().any(|a| a == "-")
        || (args.iter().any(|a| a == "keys") && args.iter().any(|a| a == "save"))
}

/// Client protocol loop; `listen_ctrl_c` is disabled in unit tests so tests can inject cancels
/// directly.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_client_over_stream(
    stream: TcpStream,
    token: String,
    args: Vec<String>,
    cwd: PathBuf,
    stdin_is_tty: bool,
    stderr_is_tty: bool,
    stdin_data: Option<String>,
    listen_ctrl_c: bool,
) -> Result<u8, CliError> {
    let _ = stream.set_nodelay(true);
    let (read_half, mut write_half) = stream.into_split();
    let (client_tx, mut client_rx) = tokio_mpsc::unbounded_channel::<ClientMsg>();
    let writer_task = tokio::spawn(async move {
        while let Some(msg) = client_rx.recv().await {
            if write_msg(&mut write_half, &msg).await.is_err() {
                break;
            }
        }
    });

    client_tx
        .send(ClientMsg::Run {
            version: PROTOCOL_VERSION,
            token,
            args,
            cwd,
            stdin_is_tty,
            stderr_is_tty,
            stdin_data,
        })
        .map_err(|_| CliError::Other("the running Kalamu app closed the local channel".into()))?;

    let ctrl_c_task = if listen_ctrl_c {
        let tx = client_tx.clone();
        Some(tokio::spawn(async move {
            while tokio::signal::ctrl_c().await.is_ok() {
                if tx.send(ClientMsg::Cancel).is_err() {
                    break;
                }
            }
        }))
    } else {
        None
    };

    let mut reader = BufReader::new(read_half);
    let mut exit_code: Option<u8> = None;
    while let Ok(Some(line)) = read_bounded_line(&mut reader).await {
        let Ok(msg) = serde_json::from_str::<ServerMsg>(&line) else {
            continue;
        };
        match msg {
            ServerMsg::Stdout { line } => {
                let _ = writeln!(std::io::stdout().lock(), "{line}");
            }
            ServerMsg::Stderr { text } => {
                let mut err = std::io::stderr().lock();
                let _ = write!(err, "{text}");
                let _ = err.flush();
            }
            ServerMsg::Prompt { text, secret } => {
                let reply = tokio::task::spawn_blocking(move || {
                    if secret {
                        rpassword::prompt_password(text).ok()
                    } else {
                        let mut err = std::io::stderr().lock();
                        let _ = write!(err, "{text}");
                        let _ = err.flush();
                        let mut answer = String::new();
                        std::io::stdin()
                            .lock()
                            .read_line(&mut answer)
                            .ok()
                            .map(|_| answer)
                    }
                })
                .await
                .ok()
                .flatten();
                let _ = client_tx.send(ClientMsg::PromptReply { line: reply });
            }
            ServerMsg::Done { exit_code: code } => {
                exit_code = Some(code);
                break;
            }
        }
    }

    if let Some(task) = ctrl_c_task {
        task.abort();
    }
    drop(client_tx);
    let _ = writer_task.await;
    exit_code.ok_or_else(|| {
        CliError::Other("the running Kalamu app closed before the command finished".into())
    })
}
