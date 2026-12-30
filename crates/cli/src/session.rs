//! Per-invocation I/O, working directory and cancellation channel for `kalamu-cli`.
//!
//! When `kalamu-cli` runs standalone (the desktop app is closed), every helper talks straight to
//! the process's own stdout, stderr, stdin, working directory and `Ctrl+C` signal. When a command
//! runs inside the open desktop app on behalf of a connected `kalamu-cli` over the local IPC
//! channel ([`crate::ipc`]), a task-local [`Session`] redirects those exact same calls onto that
//! connection so parallel CLI invocations and tests never interfere with each other or with the
//! app's own process state.

use std::io::{BufRead, IsTerminal, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::exit::CliError;

/// Current IPC wire protocol version. 2: both ends prove they hold the launch's token before
/// anything is handed over ([`crate::handshake`]); the token itself never crosses the channel;
/// what is piped to the command is asked for when it reads it.
pub const PROTOCOL_VERSION: u32 = 2;

/// How many lines of output may wait for a slow terminal before the command that writes them is
/// held back: a client that stops reading holds its command, never the app's memory.
pub const OUTPUT_QUEUE: usize = 1024;

/// Messages sent from the running app (server) to the connected `kalamu-cli` (client).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// Answer to [`ClientMsg::Hello`]: the app's own nonce, and its proof that it holds the
    /// launch's token ([`crate::handshake::proof`]), which the client checks before it sends
    /// its arguments, its folder or anything piped to it.
    Welcome { nonce: String, proof: String },
    /// One line written to the client's standard output (with trailing newline added by client).
    Stdout { line: String },
    /// Raw text written to the client's standard error (exact bytes, with or without newline).
    Stderr { text: String },
    /// Interactive prompt on the client's terminal; client replies with [`ClientMsg::PromptReply`].
    Prompt { text: String, secret: bool },
    /// The command reads its standard input now (a file named `-`, a key piped to it): the
    /// client reads its own whole and answers with [`ClientMsg::Input`]. Asked for rather than
    /// guessed from the arguments, which do not always say it (a server edited may need its key
    /// typed again).
    ReadInput,
    /// The command finished with this process exit code.
    Done { exit_code: u8 },
}

/// Messages sent from the connected `kalamu-cli` (client) to the running app (server).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// First line of a connection: the protocol spoken and a nonce of the client's, which the
    /// app's proof covers. Small, and read within a moment or the connection is dropped.
    Hello { version: u32, nonce: String },
    /// After [`ServerMsg::Welcome`]: the client's proof that it holds the launch's token, over
    /// both nonces. Nothing is run, and nothing large read, before it is checked.
    Auth { proof: String },
    /// After [`ClientMsg::Auth`]: asks to run `args`.
    Run {
        /// Arguments after `argv[0]`.
        args: Vec<String>,
        /// Working directory of the terminal where `kalamu-cli` was invoked.
        cwd: PathBuf,
        stdin_is_tty: bool,
        stderr_is_tty: bool,
    },
    /// Answer to [`ServerMsg::Prompt`].
    PromptReply { line: Option<String> },
    /// Answer to [`ServerMsg::ReadInput`]: the client's standard input, whole.
    Input { text: String },
    /// The user pressed `Ctrl+C` in the terminal (first: graceful pause; second: stop now).
    Cancel,
}

/// Active IPC session bound via [`SESSION`] while the running app executes a CLI command.
pub struct Session {
    tx: mpsc::SyncSender<ServerMsg>,
    answers: Answers,
    cancel: watch::Receiver<u32>,
    cwd: PathBuf,
    stdin_is_tty: bool,
    stderr_is_tty: bool,
}

/// What the client answers when the command asks it: a line typed at its terminal, its standard
/// input. Each ends when the client is gone, so nothing waits for a terminal that closed.
pub struct Answers {
    typed: Mutex<mpsc::Receiver<Option<String>>>,
    input: Mutex<mpsc::Receiver<String>>,
}

impl Answers {
    pub fn new(typed: mpsc::Receiver<Option<String>>, input: mpsc::Receiver<String>) -> Self {
        Self {
            typed: Mutex::new(typed),
            input: Mutex::new(input),
        }
    }
}

/// Waits for the client's next answer on `from`; `None` once it is gone.
fn answer<T>(from: &Mutex<mpsc::Receiver<T>>) -> Option<T> {
    patiently(|| {
        from.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recv()
            .ok()
    })
}

impl Session {
    pub fn new(
        tx: mpsc::SyncSender<ServerMsg>,
        answers: Answers,
        cancel: watch::Receiver<u32>,
        cwd: PathBuf,
        stdin_is_tty: bool,
        stderr_is_tty: bool,
    ) -> Self {
        Self {
            tx,
            answers,
            cancel,
            cwd,
            stdin_is_tty,
            stderr_is_tty,
        }
    }
}

impl Session {
    /// Hands `msg` to the connection's writer. When [`OUTPUT_QUEUE`] messages already wait for
    /// the terminal, this waits for room: the command is held back rather than the queue
    /// growing. `false` once the client is gone.
    fn send(&self, msg: ServerMsg) -> bool {
        match self.tx.try_send(msg) {
            Ok(()) => true,
            Err(mpsc::TrySendError::Disconnected(_)) => false,
            // Waiting is told to the runtime where a runtime's thread would wait: the thread a
            // handed command runs on is its own, but a task it spawned may write too.
            Err(mpsc::TrySendError::Full(msg)) => patiently(|| self.tx.send(msg).is_ok()),
        }
    }
}

/// Runs `wait`, which may block, telling Tokio first when this is one of its threads.
fn patiently<T>(wait: impl FnOnce() -> T) -> T {
    if tokio::runtime::Handle::try_current()
        .is_ok_and(|h| h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread)
    {
        tokio::task::block_in_place(wait)
    } else {
        wait()
    }
}

tokio::task_local! {
    pub(crate) static SESSION: Arc<Session>;
}

/// Runs `fut` with `session` active on this task.
pub async fn scope<F: std::future::Future>(session: Arc<Session>, fut: F) -> F::Output {
    SESSION.scope(session, fut).await
}

/// Captures the active IPC session on this task, if any, so nested `block_on` or spawned tasks can
/// keep writing to the same client.
pub fn current() -> Option<Arc<Session>> {
    SESSION.try_with(Arc::clone).ok()
}

/// Writes one line (without trailing newline) to stdout, or over the active IPC channel.
pub fn write_stdout_line(line: &str) {
    let sent = SESSION
        .try_with(|s| {
            s.send(ServerMsg::Stdout {
                line: line.to_string(),
            });
        })
        .is_ok();
    if !sent {
        let _ = writeln!(std::io::stdout().lock(), "{line}");
    }
}

/// Writes text (as-is, with or without newline) to stderr, or over the active IPC channel.
pub fn write_stderr(text: &str) {
    let sent = SESSION
        .try_with(|s| {
            s.send(ServerMsg::Stderr {
                text: text.to_string(),
            });
        })
        .is_ok();
    if !sent {
        let mut err = std::io::stderr().lock();
        let _ = write!(err, "{text}");
        let _ = err.flush();
    }
}

/// Writes one error line (`kalamu-cli: ...`) to stderr, or over the active IPC channel.
pub fn write_stderr_line(line: &str) {
    write_stderr(&format!("{line}\n"));
}

/// Working directory of the invoking terminal (IPC client's `cwd`, or the process's own).
pub fn cwd() -> PathBuf {
    SESSION
        .try_with(|s| s.cwd.clone())
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

/// `path` whole, from [`cwd`] when relative, written one way however it was typed: without a last
/// separator, nor the `..` it holds, so that a file named twice is one. The links it goes through
/// stay as typed, as those of a folder gone through do.
pub fn resolve(path: &Path) -> PathBuf {
    let joined = cwd().join(path);
    let whole = std::path::absolute(&joined).unwrap_or(joined);
    let mut resolved = PathBuf::new();
    for part in whole.components() {
        let up = matches!(part, Component::ParentDir);
        match up.then(|| above(&resolved)).flatten() {
            Some(above) => resolved = above,
            None => resolved.push(part),
        }
    }
    resolved
}

/// The folder above `folder`: asked of the disk past a symbolic link, which may lead elsewhere.
/// None when `folder` is not one.
fn above(folder: &Path) -> Option<PathBuf> {
    let found = std::fs::symlink_metadata(folder).ok()?;
    if found.is_symlink() {
        return std::fs::canonicalize(folder.join("..")).ok();
    }
    let above = folder.parent().unwrap_or(folder);
    found.is_dir().then(|| above.to_path_buf())
}

/// Whether the invoking terminal's stdin is interactive.
pub fn stdin_is_tty() -> bool {
    SESSION
        .try_with(|s| s.stdin_is_tty)
        .unwrap_or_else(|_| std::io::stdin().is_terminal())
}

/// Whether the invoking terminal's stderr is interactive.
pub fn stderr_is_tty() -> bool {
    SESSION
        .try_with(|s| s.stderr_is_tty)
        .unwrap_or_else(|_| std::io::stderr().is_terminal())
}

/// Prompts the user interactively on stderr/TTY and returns their line, or `None` when not
/// interactive or disconnected. Works both standalone and over the IPC channel.
pub fn prompt_line(question: &str, secret: bool) -> Option<String> {
    if let Ok(session) = SESSION.try_with(Arc::clone) {
        if !session.stdin_is_tty {
            return None;
        }
        if !session.send(ServerMsg::Prompt {
            text: question.to_string(),
            secret,
        }) {
            return None;
        }
        answer(&session.answers.typed).flatten()
    } else if secret {
        rpassword::prompt_password(question).ok()
    } else {
        write_stderr(question);
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .ok()
            .map(|_| line)
    }
}

/// Reads the standard input whole: the process's own, or, over the IPC channel, the client's,
/// which is asked for it now ([`ServerMsg::ReadInput`]). Its bytes are read as a file's
/// ([`kalamu_core::text_reading`]): what a program on Windows writes is not always UTF-8.
pub fn read_stdin_to_string() -> std::io::Result<String> {
    if let Ok(session) = SESSION.try_with(Arc::clone) {
        let gone = || std::io::Error::other("the terminal that ran this command is gone");
        if !session.send(ServerMsg::ReadInput) {
            return Err(gone());
        }
        return answer(&session.answers.input).ok_or_else(gone);
    }
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes)?;
    Ok(kalamu_core::text_reading::read(&bytes))
}

/// `-`, where a command takes a file: the standard input.
pub fn is_stdin(from: &Path) -> bool {
    from.as_os_str() == "-"
}

/// A text the researcher gives, from a file ([`read_file`]) or, for `-`, the standard input.
pub fn read_text(from: &Path) -> Result<String, CliError> {
    if is_stdin(from) {
        return read_stdin_to_string()
            .map_err(|e| CliError::Other(format!("the standard input cannot be read: {e}")));
    }
    read_file(from)
}

/// The text of a file the researcher gives, however the program that wrote it did
/// ([`kalamu_shell::exports::read_whole`]).
pub fn read_file(from: &Path) -> Result<String, CliError> {
    let from = resolve(from);
    kalamu_shell::exports::read_whole(&from).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            CliError::NotFound(format!("{} cannot be found", from.display()))
        }
        _ => CliError::Other(format!("{} cannot be read: {e}", from.display())),
    })
}

/// A handle that can be moved into spawned tasks to await `Ctrl+C` (standalone) or an IPC
/// [`ClientMsg::Cancel`] signal (connected).
#[derive(Clone)]
pub struct CancelHandle {
    rx: Option<watch::Receiver<u32>>,
}

impl CancelHandle {
    /// Waits for the next cancellation signal (`Ctrl+C` or IPC `Cancel`). Returns `false` if the
    /// channel closed without a cancellation (e.g. client disconnected abnormally — treated as
    /// cancel by callers that stop on disconnect).
    pub async fn next(&mut self) -> bool {
        match &mut self.rx {
            Some(rx) => rx.changed().await.is_ok(),
            None => tokio::signal::ctrl_c().await.is_ok(),
        }
    }
}

/// Captures the current task's cancellation source so it can be awaited directly or moved into a
/// spawned task.
pub fn cancel_handle() -> CancelHandle {
    let rx = SESSION.try_with(|s| s.cancel.clone()).ok();
    CancelHandle { rx }
}

/// Waits once for `Ctrl+C` (standalone) or the next IPC `Cancel` message (connected).
pub async fn cancelled() {
    let mut handle = cancel_handle();
    let _ = handle.next().await;
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn session(queue: usize) -> (Session, mpsc::Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::sync_channel(queue);
        let (_, cancel) = watch::channel(0);
        let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
        let session = Session::new(tx, answers, cancel, PathBuf::new(), false, false);
        (session, rx)
    }

    fn line(n: usize) -> ServerMsg {
        ServerMsg::Stdout {
            line: n.to_string(),
        }
    }

    /// A path through the folder above leads where the system would go, past a symbolic link too,
    /// and one that leads nowhere is kept to be named in the message.
    #[test]
    fn a_path_through_the_folder_above_is_the_file_it_leads_to() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        std::fs::create_dir_all(root.join("far").join("deep")).unwrap();
        // As text: two paths a separator apart are the same path.
        let text = |path: PathBuf| path.display().to_string();
        let around = |start: &Path| text(resolve(&start.join("..").join("a.pdf")));
        assert_eq!(around(&root.join("far")), text(root.join("a.pdf")));
        let typed = root.join("far").join("");
        assert_eq!(text(resolve(&typed)), text(root.join("far")));
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(root.join("far").join("deep"), root.join("near")).unwrap();
            let real = std::fs::canonicalize(root).unwrap();
            let led = text(real.join("far").join("a.pdf"));
            assert_eq!(around(&root.join("near")), led);
            // A link further up stays as typed, as it does in the files of its folder.
            symlink(root, root.join("again")).unwrap();
            let again = root.join("again");
            assert_eq!(around(&again.join("far")), text(again.join("a.pdf")));
            let nowhere = root.join("nowhere");
            assert_eq!(around(&nowhere), text(nowhere.join("..").join("a.pdf")));
        }
    }

    /// What a command writes waits in a queue of a fixed length: once it is full the command
    /// waits for the terminal to read, and nothing is lost or kept beyond it.
    #[test]
    fn a_full_queue_holds_the_command_back_until_the_terminal_reads() {
        let (session, rx) = session(2);
        assert!(session.send(line(0)) && session.send(line(1)));
        let (wrote, written) = mpsc::channel();
        let writer = std::thread::spawn(move || {
            let sent = session.send(line(2));
            let _ = wrote.send(());
            sent
        });
        // Held back while the queue is full.
        assert!(written.recv_timeout(Duration::from_millis(200)).is_err());
        let read = |rx: &mpsc::Receiver<ServerMsg>| match rx.recv().unwrap() {
            ServerMsg::Stdout { line } => line,
            other => panic!("{other:?}"),
        };
        assert_eq!(read(&rx), "0");
        written.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(writer.join().unwrap());
        assert_eq!([read(&rx), read(&rx)], ["1", "2"]);
    }

    /// A client that went away holds nothing back: what is written to it is dropped.
    #[test]
    fn a_client_gone_holds_nothing_back() {
        let (session, rx) = session(1);
        assert!(session.send(line(0)));
        drop(rx);
        assert!(!session.send(line(1)));
    }
}
