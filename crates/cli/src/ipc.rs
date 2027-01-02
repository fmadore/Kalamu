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
//!
//! A connection, line by line: the client's `Hello` (the protocol it speaks, a nonce), the
//! app's `Welcome` (its nonce, its proof that it holds the token), the client's `Auth` (its own
//! proof), then `Run`. Neither end hands anything over before the other proved itself
//! ([`crate::handshake`]), and until then the app reads only two short lines, within a moment,
//! from a few connections at once. What the app does around the command, beyond its engine, it
//! lends through [`Host`].

use std::ffi::OsString;
use std::io::{BufRead, IsTerminal, Read, Write};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use kalamu_engine::{Engine, Meaning};
use kalamu_search::Search;
use kalamu_store::SqliteStore;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, mpsc as tokio_mpsc, oneshot, watch};
use tokio::task::AbortHandle;

use crate::exit::{CliError, Code};
use crate::handshake;
pub use crate::host::{Host, Keychain, OfflineEngines, ServersKept};
use crate::session::{Answers, ClientMsg, OUTPUT_QUEUE, PROTOCOL_VERSION, ServerMsg, Session};

/// Name of the per-launch IPC descriptor written inside the data folder.
pub const ENDPOINT_FILE: &str = "kalamu-ipc.json";

/// Maximum bytes read for a single NDJSON request/message line (16 MiB), once both ends have
/// proved themselves.
const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

/// The most a line may hold before then: a `Hello`, a `Welcome` or an `Auth`, a few hundred
/// bytes each.
const HANDSHAKE_LINE_BYTES: usize = 4096;

/// How long the app waits for a connection's `Hello` and `Auth` together, and the client for the
/// app's `Welcome`: both are written at once by a program on this computer.
const HANDSHAKE_WAIT: Duration = Duration::from_secs(2);

/// How many connections may be at their handshake at once; one more is closed unread. A
/// command line proves itself in a moment, so only something else on this computer fills these.
const UNPROVEN_AT_ONCE: usize = 8;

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
    /// The version of the Kalamu that listens, which runs the command: `kalamu-cli` says so
    /// when it is not its own.
    #[serde(default)]
    pub app_version: String,
}

/// Which on-disk app state a delegated CLI command may have mutated, so the running desktop app
/// can reload its in-memory copies and notify its webview. The settings, the servers and the
/// keys are not here: a handed command changes those through the app's own state ([`Host`]),
/// under its locks, so there is nothing to read again.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Changed {
    pub catalog: bool,
    pub offline: bool,
    pub pipelines: bool,
    pub workflows: bool,
    pub profiles: bool,
    pub questions: bool,
    pub register_checks: bool,
    /// Which projects are kept on this computer, or their names: Settings says which one holds
    /// a copy back from the second place, and a copy goes there once none does.
    pub kept: bool,
    /// Jobs renamed, deleted or imported, which no progress event says.
    pub jobs: bool,
    /// The list of projects: one made, renamed, archived, kept on this computer or deleted.
    pub projects: bool,
}

impl Changed {
    pub fn any(self) -> bool {
        self.catalog
            || self.offline
            || self.pipelines
            || self.workflows
            || self.profiles
            || self.questions
            || self.register_checks
            || self.kept
            || self.jobs
            || self.projects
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
    /// The app's version, written in `kalamu-ipc.json`.
    pub version: String,
    /// What the app holds in memory beside its engine, changed under its own locks.
    pub host: Arc<dyn Host>,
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
    let token = handshake::fresh();
    let endpoint = Endpoint {
        version: PROTOCOL_VERSION,
        port,
        token: token.clone(),
        pid: std::process::id(),
        app_version: app.version.clone(),
    };
    let endpoint_path = app.data.join(ENDPOINT_FILE);
    write_endpoint(&app.data, &endpoint, app.host.as_ref())?;
    let expected = Arc::new(token);
    let unproven = Arc::new(Semaphore::new(UNPROVEN_AT_ONCE));
    let task = tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _peer)) => {
                    // No room for one more handshake: closed unread, and the command line,
                    // which finds no welcome, says so.
                    let Ok(handshaking) = Arc::clone(&unproven).try_acquire_owned() else {
                        continue;
                    };
                    let app = Arc::clone(&app);
                    let expected = Arc::clone(&expected);
                    tokio::spawn(async move {
                        handle_connection(stream, app, expected, handshaking).await;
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

/// Removes any stale `kalamu-ipc.json` left by a crashed app: called by whoever takes
/// `kalamu.lock`, the app as soon as it holds it (before anything can read the file as this
/// launch's) and `kalamu-cli` standalone.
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

/// The app's version when `<data>/kalamu-ipc.json` is there but written for another version of
/// the channel than this `kalamu-cli` speaks (an empty one when it did not say).
fn other_protocol(data: &Path) -> Option<String> {
    let text = std::fs::read_to_string(data.join(ENDPOINT_FILE)).ok()?;
    let endpoint: Endpoint = serde_json::from_str(&text).ok()?;
    (endpoint.version != PROTOCOL_VERSION).then_some(endpoint.app_version)
}

fn write_endpoint(data: &Path, endpoint: &Endpoint, host: &dyn Host) -> std::io::Result<()> {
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
    host.restrict_endpoint_file(temp.path())?;
    temp.write_all(&body)?;
    temp.as_file().sync_all()?;
    temp.persist(data.join(ENDPOINT_FILE))
        .map_err(|e| e.error)?;
    Ok(())
}

async fn read_bounded_line<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    most: usize,
) -> std::io::Result<Option<String>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((most + 1) as u64);
    let n = limited.read_until(b'\n', &mut buf).await?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > most {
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

/// One handshake line, read as a message: `None` when it is too long, not a message, or the
/// other end closed.
async fn read_handshake<R, M>(reader: &mut R) -> Option<M>
where
    R: tokio::io::AsyncBufRead + Unpin,
    M: serde::de::DeserializeOwned,
{
    let line = read_bounded_line(reader, HANDSHAKE_LINE_BYTES)
        .await
        .ok()??;
    serde_json::from_str(&line).ok()
}

/// The app's side of the handshake: the client's `Hello` answered with the app's proof, then
/// the client's own proof checked. `None`, and the connection is dropped without a word, when
/// the client speaks another protocol or does not hold the token.
async fn welcome<R, W>(reader: &mut R, writer: &mut W, token: &str) -> Option<()>
where
    R: tokio::io::AsyncBufRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let ClientMsg::Hello { version, nonce } = read_handshake(reader).await? else {
        return None;
    };
    if version != PROTOCOL_VERSION {
        return None;
    }
    let ours = handshake::fresh();
    let welcome = ServerMsg::Welcome {
        proof: handshake::app_proof(token, &nonce, &ours),
        nonce: ours.clone(),
    };
    write_msg(writer, &welcome).await.ok()?;
    let ClientMsg::Auth { proof } = read_handshake(reader).await? else {
        return None;
    };
    handshake::same(&proof, &handshake::client_proof(token, &nonce, &ours)).then_some(())
}

async fn handle_connection(
    stream: TcpStream,
    app: Arc<LiveApp>,
    expected_token: Arc<String>,
    handshaking: tokio::sync::OwnedSemaphorePermit,
) {
    let _ = stream.set_nodelay(true);
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    // Both lines within a moment, or the connection is dropped: nothing waits on a program
    // that connected and said nothing.
    let proved = tokio::time::timeout(
        HANDSHAKE_WAIT,
        welcome(&mut reader, &mut write_half, &expected_token),
    )
    .await;
    drop(handshaking);
    if !matches!(proved, Ok(Some(()))) {
        return;
    }
    let Ok(Some(first)) = read_bounded_line(&mut reader, MAX_LINE_BYTES).await else {
        return;
    };
    let Ok(ClientMsg::Run {
        args,
        cwd,
        stdin_is_tty,
        stderr_is_tty,
    }) = serde_json::from_str::<ClientMsg>(&first)
    else {
        return;
    };

    // What the command writes waits in a queue of [`OUTPUT_QUEUE`] messages for the terminal
    // to read it; past that the command waits (`Session::send`). The queue is the standard
    // library's, which code that is not `async` can wait on, pumped into the writer's task.
    let (server_tx, queued) = mpsc::sync_channel::<ServerMsg>(OUTPUT_QUEUE);
    let (pumped_tx, mut pumped) = tokio_mpsc::channel::<ServerMsg>(1);
    let pump = tokio::task::spawn_blocking(move || {
        while let Ok(msg) = queued.recv() {
            if pumped_tx.blocking_send(msg).is_err() {
                break;
            }
        }
    });
    let (typed_tx, typed) = mpsc::channel::<Option<String>>();
    let (input_tx, input) = mpsc::channel::<String>();
    let (cancel_tx, cancel_rx) = watch::channel(0u32);

    let writer_task = tokio::spawn(async move {
        while let Some(msg) = pumped.recv().await {
            if write_msg(&mut write_half, &msg).await.is_err() {
                break;
            }
        }
    });

    let reader_task = tokio::spawn(async move {
        let mut cancels = 0u32;
        while let Ok(Some(line)) = read_bounded_line(&mut reader, MAX_LINE_BYTES).await {
            match serde_json::from_str::<ClientMsg>(&line) {
                Ok(ClientMsg::Cancel) => {
                    cancels = cancels.saturating_add(1);
                    let _ = cancel_tx.send(cancels);
                }
                Ok(ClientMsg::PromptReply { line }) => {
                    let _ = typed_tx.send(line);
                }
                Ok(ClientMsg::Input { text }) => {
                    let _ = input_tx.send(text);
                }
                _ => {}
            }
        }
        // Client disconnected: unblock what waits for its answer and nudge long-running loops
        // to stop.
        drop((typed_tx, input_tx));
        let _ = cancel_tx.send(cancels.saturating_add(1));
    });

    let session = Arc::new(Session::new(
        server_tx.clone(),
        Answers::new(typed, input),
        cancel_rx,
        cwd,
        stdin_is_tty,
        stderr_is_tty,
    ));
    let exit_code = on_command_thread(async move {
        crate::session::scope(session, crate::run_connected(&app, args)).await
    })
    .await
    .unwrap_or(Code::Error.number());
    // From a thread that may wait: the queue may be full of what the terminal has yet to read.
    let _ = tokio::task::spawn_blocking(move || {
        let _ = server_tx.send(ServerMsg::Done { exit_code });
    })
    .await;
    reader_task.abort();
    let _ = pump.await;
    let _ = writer_task.await;
}

/// Runs a handed command on a thread of its own, with the stack the command line gives itself
/// ([`crate::STACK`]): reading this many subcommands' arguments and holding the future of each
/// overflows a smaller one, and the commands that are not `async` wait on their calls where
/// they stand, which must not be one of the runtime's own threads. The command still runs in
/// this runtime (its tasks, its timers, the engine's). `None` when the thread could not be
/// started, or the command panicked.
pub(crate) async fn on_command_thread<F>(command: F) -> Option<u8>
where
    F: std::future::Future<Output = u8> + Send + 'static,
{
    let runtime = tokio::runtime::Handle::current();
    let (done_tx, done) = oneshot::channel();
    let started = std::thread::Builder::new()
        .name("kalamu-cli".into())
        .stack_size(crate::STACK)
        .spawn(move || {
            let _ = done_tx.send(runtime.block_on(Box::pin(command)));
        });
    if let Err(e) = started {
        tracing::warn!(error = %e, "no thread for a command handed over the local channel");
        return None;
    }
    done.await.ok()
}

/// Connects to the running desktop app for `data`, delegates `args`, streams output and `Ctrl+C`,
/// and returns its exit code. Returns `Ok(None)` when no reachable IPC server is present for
/// `data` (e.g. an older Kalamu version), letting the caller fall back to `CliError::InUse`.
pub async fn connect_and_run(
    data: &Path,
    args: Vec<OsString>,
    no_keychain: bool,
) -> Result<Option<ExitCode>, CliError> {
    let args = as_text(args)?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    crate::kept_path(&cwd)?;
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
        // An app of another release, whose channel this command line does not speak.
        if let Some(theirs) = other_protocol(data) {
            return Err(CliError::InUse(format!(
                "Kalamu{} is open on {} and this is kalamu-cli {}, which does not speak the same \
                 local channel: use the kalamu-cli installed with that Kalamu, close Kalamu \
                 first, or pass --data-dir to use another folder",
                version_said(&theirs),
                data.display(),
                env!("CARGO_PKG_VERSION"),
            )));
        }
        return Ok(None);
    };
    if no_keychain {
        return Err(CliError::Usage(
            "--no-keychain cannot be used while Kalamu is open on this data folder (the running \
             app uses its own keychain); close Kalamu or pass --data-dir"
                .into(),
        ));
    }

    let keys = crate::keys::environment_keys(std::env::vars_os());
    for line in notes_before_handing_over(&endpoint, env!("CARGO_PKG_VERSION"), &keys) {
        let _ = writeln!(std::io::stderr().lock(), "kalamu-cli: {line}");
    }

    let terminal = Terminal {
        cwd,
        stdin_is_tty: std::io::stdin().is_terminal(),
        stderr_is_tty: std::io::stderr().is_terminal(),
        input: Box::new(std::io::stdin()),
        listen_ctrl_c: true,
    };
    let code = run_client_over_stream(stream, endpoint.token, args, terminal).await?;
    Ok(Some(ExitCode::from(code)))
}

/// The arguments as they are handed over: text. A file's name that is not is refused, and said
/// ([`crate::name_not_utf8`]).
fn as_text(args: Vec<OsString>) -> Result<Vec<String>, CliError> {
    args.into_iter()
        .map(|arg| {
            arg.into_string()
                .map_err(|arg| CliError::Usage(crate::name_not_utf8(&arg.display().to_string())))
        })
        .collect()
}

/// ` 1.2.3`, or nothing for an app that did not say its version.
fn version_said(version: &str) -> String {
    if version.is_empty() {
        String::new()
    } else {
        format!(" {version}")
    }
}

/// What the command line says, on its standard error, before it hands a command to the open
/// app: that the app is another version than its own (the app runs the command, as its version
/// does), and that the provider keys set in this terminal's environment are not read (the app's
/// engine uses the keys saved in Settings; a key is never sent over the channel for a command's
/// use). Each once a command, and never a key's value.
pub(crate) fn notes_before_handing_over(
    endpoint: &Endpoint,
    own_version: &str,
    keys_set: &[String],
) -> Vec<String> {
    let mut notes = Vec::new();
    if !endpoint.app_version.is_empty() && endpoint.app_version != own_version {
        notes.push(format!(
            "note: Kalamu {} is open and runs this command; this kalamu-cli is {own_version}",
            endpoint.app_version
        ));
    }
    if !keys_set.is_empty() {
        notes.push(format!(
            "note: Kalamu is open and runs this command with the keys saved in its Settings: \
             {} is not read (close Kalamu, or pass --data-dir, to use it)",
            keys_set.join(", ")
        ));
    }
    notes
}

/// The most that is handed over of what was piped to a command: a megabyte less than a line
/// holds, for what stands around the text on it.
pub(crate) const MOST_PIPED: usize = MAX_LINE_BYTES - 1024 * 1024;

/// What was piped to the command, whole. More than the app takes on one line is refused, never
/// cut: a text missing its end would be read as if it were all there.
pub(crate) fn piped(input: impl std::io::Read) -> Result<String, CliError> {
    let most = MOST_PIPED;
    let mut bytes = Vec::new();
    input
        .take(most as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")))?;
    let text = kalamu_core::text_reading::read(&bytes);
    // As it travels, its quotes and line breaks escaped.
    let sent = serde_json::to_string(&text).map_or(usize::MAX, |s| s.len());
    if bytes.len() > most || sent > most {
        return Err(CliError::Usage(format!(
            "what was piped is longer than Kalamu takes while it is open ({} MB): save it to a \
             file and name the file, or close Kalamu first",
            most / (1024 * 1024)
        )));
    }
    Ok(text)
}

/// The terminal a command is handed over from.
pub(crate) struct Terminal {
    pub cwd: PathBuf,
    pub stdin_is_tty: bool,
    pub stderr_is_tty: bool,
    /// The standard input, read when the command asks for it and never before: what feeds a
    /// pipe may take its time (a password manager asking to be unlocked).
    pub input: Box<dyn Read + Send>,
    /// Off in the tests, which send their own cancels.
    pub listen_ctrl_c: bool,
}

/// Client protocol loop.
pub(crate) async fn run_client_over_stream(
    stream: TcpStream,
    token: String,
    args: Vec<String>,
    terminal: Terminal,
) -> Result<u8, CliError> {
    let Terminal {
        cwd,
        stdin_is_tty,
        stderr_is_tty,
        mut input,
        listen_ctrl_c,
    } = terminal;
    let _ = stream.set_nodelay(true);
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    // The app proves itself before anything is sent: the arguments, the folder and what was
    // piped (a key, for `keys save`) go only to the Kalamu that wrote this launch's token.
    let unproven = || {
        CliError::InUse(
            "what answers on Kalamu's local channel did not prove it is the Kalamu open on this \
             data folder, so nothing was handed to it: close Kalamu and open it again, or pass \
             --data-dir to use another folder"
                .into(),
        )
    };
    let nonce = handshake::fresh();
    let hello = ClientMsg::Hello {
        version: PROTOCOL_VERSION,
        nonce: nonce.clone(),
    };
    write_msg(&mut write_half, &hello)
        .await
        .map_err(|_| unproven())?;
    let welcome = tokio::time::timeout(HANDSHAKE_WAIT, read_handshake(&mut reader)).await;
    let Ok(Some(ServerMsg::Welcome {
        nonce: theirs,
        proof,
    })) = welcome
    else {
        return Err(unproven());
    };
    if !handshake::same(&proof, &handshake::app_proof(&token, &nonce, &theirs)) {
        return Err(unproven());
    }
    let auth = ClientMsg::Auth {
        proof: handshake::client_proof(&token, &nonce, &theirs),
    };
    write_msg(&mut write_half, &auth)
        .await
        .map_err(|_| unproven())?;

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
            args,
            cwd,
            stdin_is_tty,
            stderr_is_tty,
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

    let mut exit_code: Option<u8> = None;
    while let Ok(Some(line)) = read_bounded_line(&mut reader, MAX_LINE_BYTES).await {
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
            ServerMsg::ReadInput => {
                // One that cannot be handed over ends the command here: the app, whose client
                // is gone, stops waiting for it.
                let (from, read) = tokio::task::spawn_blocking(move || {
                    let read = piped(&mut input);
                    (input, read)
                })
                .await
                .map_err(|e| CliError::Other(format!("the standard input was not read: {e}")))?;
                input = from;
                let _ = client_tx.send(ClientMsg::Input { text: read? });
            }
            ServerMsg::Done { exit_code: code } => {
                exit_code = Some(code);
                break;
            }
            // Only the handshake's, read above.
            ServerMsg::Welcome { .. } => {}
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
