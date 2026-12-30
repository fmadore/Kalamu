//! `Ctrl+C` while an answer a project asked for is awaited: the terminal is given back, and an
//! answer already asked for is kept, never paid for twice.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use super::project_search::{Set, trade};
use super::*;
use crate::projects::{answered, themes};
use crate::session::{Answers, OUTPUT_QUEUE, Session, cancel_handle, scope};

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

#[tokio::test(flavor = "multi_thread")]
async fn ctrl_c_gives_the_terminal_back_and_the_answer_asked_for_is_kept() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    let project = s.letters(&shell).await;
    let read = s.calls();
    s.reader.held.store(true, Ordering::SeqCst);

    let (tx, _lines) = mpsc::sync_channel(OUTPUT_QUEUE);
    let (terminal, cancel) = tokio::sync::watch::channel(0);
    let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
    let session = Arc::new(Session::new(
        tx,
        answers,
        cancel,
        PathBuf::new(),
        false,
        false,
    ));
    // The command waits on a thread of its own, as each does in the open app.
    let asked = async {
        let asked = async { themes::synthesise(&shell, trade(project), false, false, OUT) };
        scope(session.clone(), asked).await
    };
    let stopped = async {
        until(|| s.calls() == read + 1).await;
        terminal.send_modify(|n| *n += 1);
    };
    let runtime = tokio::runtime::Handle::current();
    let ended = std::thread::scope(|threads| {
        let asked = threads.spawn(|| runtime.block_on(asked));
        threads.spawn(|| runtime.block_on(stopped));
        asked.join().unwrap()
    });
    assert_eq!(ended.unwrap_err().code(), Code::Interrupted);
    assert_eq!(shell.engine.answers_awaited(), 1, "still asked for");

    // A program of its own waits for it before it ends, unless it is told to end once more.
    let keep = || {
        scope(session.clone(), async {
            let mut cancel = cancel_handle();
            // The key pressed before, already heard.
            assert!(cancel.next().await);
            answered::keep_what_was_asked(&shell.engine, cancel, OUT).await;
        })
    };
    let again = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(shell.engine.answers_awaited(), 1);
        terminal.send_modify(|n| *n += 1);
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
