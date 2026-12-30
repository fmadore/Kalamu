//! `Ctrl+C` while an answer a project asked for is awaited: the terminal is given back, and an
//! answer already asked for is kept, never paid for twice.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use kalamu_core::ProjectId;

use super::project_search::{Set, trade};
use super::*;
use crate::projects::{answered, themes};
use crate::session::{Answers, OUTPUT_QUEUE, ServerMsg, Session, cancel_handle, scope};

/// Waits, a moment at most, for `there`.
async fn until(there: impl Fn() -> bool) {
    for _ in 0..1_000 {
        if there() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("never");
}

/// A terminal in which a command of the open app runs.
struct Terminal {
    session: Arc<Session>,
    cancel: tokio::sync::watch::Sender<u32>,
    _lines: mpsc::Receiver<ServerMsg>,
}

impl Terminal {
    fn new() -> Self {
        let (tx, _lines) = mpsc::sync_channel(OUTPUT_QUEUE);
        let (cancel, pressed) = tokio::sync::watch::channel(0);
        let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
        let session = Session::new(tx, answers, pressed, PathBuf::new(), false, false);
        Self {
            session: Arc::new(session),
            cancel,
            _lines,
        }
    }

    fn ctrl_c(&self) {
        self.cancel.send_modify(|n| *n += 1);
    }

    /// A synthesis asked for in it, `Ctrl+C` pressed once `when` is true, and how it ended.
    fn interrupted(
        &self,
        shell: &Shell,
        project: ProjectId,
        when: impl Fn() -> bool + Send + Sync,
    ) -> Code {
        let (session, cancel) = (self.session.clone(), &self.cancel);
        // The command waits on a thread of its own, as each does in the open app.
        let asked = async {
            let asked = async { themes::synthesise(shell, trade(project), false, false, OUT) };
            scope(session, asked).await
        };
        let stopped = async {
            until(when).await;
            cancel.send_modify(|n| *n += 1);
        };
        let runtime = tokio::runtime::Handle::current();
        let ended = std::thread::scope(|threads| {
            let asked = threads.spawn(|| runtime.block_on(asked));
            threads.spawn(|| runtime.block_on(stopped));
            asked.join().unwrap()
        });
        ended.unwrap_err().code()
    }
}

/// A call told to come back later waits to be sent again: `Ctrl+C` ends it there, and nothing
/// more is sent nor awaited.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_c_before_an_answer_is_asked_for_again_sends_nothing_more() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    let project = s.letters(&shell).await;
    let read = s.calls();
    let later = Duration::from_millis(400);
    *s.reader.later.lock().unwrap() = Some(later);
    let ended = Terminal::new().interrupted(&shell, project, || s.calls() == read + 1);
    assert_eq!(ended, Code::Interrupted);
    until(|| shell.engine.answers_awaited() == 0).await;
    tokio::time::sleep(later * 2).await;
    assert_eq!(s.calls(), read + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn ctrl_c_gives_the_terminal_back_and_the_answer_asked_for_is_kept() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    let project = s.letters(&shell).await;
    let read = s.calls();
    s.reader.held.store(true, Ordering::SeqCst);

    let terminal = Terminal::new();
    let ended = terminal.interrupted(&shell, project, || s.calls() == read + 1);
    assert_eq!(ended, Code::Interrupted);
    assert_eq!(shell.engine.answers_awaited(), 1, "still asked for");

    // A program of its own waits for it before it ends, unless it is told to end once more.
    let keep = || {
        scope(terminal.session.clone(), async {
            let mut cancel = cancel_handle();
            // The key pressed before, already heard.
            assert!(cancel.next().await);
            answered::keep_what_was_asked(&shell.engine, cancel, OUT).await;
        })
    };
    let again = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(shell.engine.answers_awaited(), 1);
        terminal.ctrl_c();
    };
    tokio::join!(keep(), again);
    assert_eq!(shell.engine.answers_awaited(), 1, "told to end, it ended");
    let answers = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        s.reader.held.store(false, Ordering::SeqCst);
    };
    tokio::join!(keep(), answers);
    assert_eq!(shell.engine.answers_awaited(), 0);

    // Asked again, it is there.
    let found = themes::synthesise(&shell, trade(project), false, false, OUT);
    assert_eq!(found.unwrap(), Code::Done);
    assert_eq!(s.calls(), read + 1);
}
