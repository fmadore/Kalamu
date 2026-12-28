//! `run --only-new`, for a folder read again and again, and `--wait-for-connection`, for a run
//! nobody is beside (#589).

use std::time::Duration;

use serde_json::Value;

use super::*;

impl Folder {
    /// A folder of scans beside the data folder, holding PDFs of so many pages.
    fn scans_of(&self, files: &[(&str, usize)]) -> PathBuf {
        let scans = self.dir.path().join("scans");
        std::fs::create_dir_all(&scans).unwrap();
        for (name, pages) in files {
            let pdf = kalamu_media::sample_pdf(&vec![(595.0, 842.0); *pages], false);
            std::fs::write(scans.join(name), pdf).unwrap();
        }
        scans
    }

    /// `run -p Letters --only-new FOLDER`, its results beside each file.
    fn new_in(&self, folder: PathBuf) -> RunAsked {
        RunAsked {
            files: vec![folder],
            out: None,
            only_new: true,
            ..self.run(true, None)
        }
    }
}

/// The lines about each `event`, by the file they name.
fn files_of<'a>(lines: &'a [Value], event: &str) -> Vec<&'a str> {
    let mut files: Vec<_> = lines
        .iter()
        .filter(|line| line["event"] == event)
        .map(|line| line["file"].as_str().unwrap_or_default())
        .collect();
    files.sort_unstable();
    files
}

/// Only what landed since is read, and paid for; a file renamed is the one it was, and Kalamu's
/// own results in the folder are not read as if they were new.
#[tokio::test(flavor = "multi_thread")]
async fn a_folder_run_again_reads_only_what_is_new_in_it() {
    let f = Folder::new();
    let shell = f.shell();
    let scans = f.scans_of(&[("a.pdf", 1), ("b.pdf", 2)]);
    let (ended, _) = printed(commands::run(&shell, f.new_in(scans.clone()), OUT)).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(f.calls(), 3);

    let (ended, lines) = printed(commands::run(&shell, f.new_in(scans.clone()), OUT)).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(files_of(&lines, "already_in_job"), ["a.pdf", "b.pdf"]);
    assert_eq!(lines.last().unwrap()["event"], "nothing_new");
    assert!(lines.iter().all(|line| line["event"] != "job_created"));

    std::fs::rename(scans.join("a.pdf"), scans.join("moved.pdf")).unwrap();
    std::fs::copy(scans.join("b.pdf"), scans.join("b.searchable.pdf")).unwrap();
    // As its own export writes it: other bytes than any source's.
    let result = kalamu_media::sample_pdf(&[(595.0, 842.0); 4], false);
    std::fs::write(scans.join("b.searchable.pdf"), result).unwrap();
    f.scans_of(&[("c.pdf", 5)]);
    let (ended, lines) = printed(commands::run(&shell, f.new_in(scans), OUT)).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(files_of(&lines, "already_in_job"), ["b.pdf", "moved.pdf"]);
    assert_eq!(files_of(&lines, "own_result"), ["b.searchable.pdf"]);
    let made = lines.iter().find(|l| l["event"] == "job_created").unwrap();
    assert_eq!(made["files"], 1);
    assert_eq!(f.calls(), 8);
    let jobs = shell.engine.jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    let job = shell.engine.job(jobs[0].id).unwrap();
    assert_eq!(job.sources[0].file_name, "c.pdf");
    let letters = pipelines::find(&shell, "letters").unwrap();
    assert_eq!(job.settings.pipeline, Some(letters.id));
}

/// A folder where nothing landed yet holds nothing new: no error for a run that comes back
/// every hour. A file named that is not there still is one.
#[tokio::test(flavor = "multi_thread")]
async fn an_empty_folder_holds_nothing_new() {
    let f = Folder::new();
    let shell = f.shell();
    let (ended, lines) = printed(commands::run(&shell, f.new_in(f.scans_of(&[])), OUT)).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(lines.last().unwrap()["event"], "nothing_new");
    let gone = f.new_in(f.dir.path().join("gone"));
    let refused = commands::run(&shell, gone, OUT).await.unwrap_err();
    assert_eq!(refused.code(), Code::NotFound);
}

/// A file that cannot be read does not keep the others that landed with it from being read: it is
/// named, and the command ends as a job some of whose pieces failed. Named by itself it is
/// still an error.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_file_that_cannot_be_read_leaves_the_others_to_be() {
    let f = Folder::new();
    let shell = f.shell();
    let scans = f.scans_of(&[("a.pdf", 1), ("c.pdf", 2)]);
    std::fs::write(scans.join("b.pdf"), "%PDF-1.7 cut short").unwrap();
    let (ended, lines) = printed(commands::run(&shell, f.new_in(scans.clone()), OUT)).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    assert_eq!(files_of(&lines, "not_read"), ["b.pdf"]);
    let made = lines.iter().find(|l| l["event"] == "job_created").unwrap();
    assert_eq!((&made["files"], f.calls()), (&2.into(), 3));

    // The two others are in their job now: the broken one is all that is new.
    let (ended, lines) = printed(commands::run(&shell, f.new_in(scans.clone()), OUT)).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    assert_eq!(files_of(&lines, "not_read"), ["b.pdf"]);
    assert!(lines.iter().all(|line| line["event"] != "nothing_new"));
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
}

/// What a watch was agreed to is all its readings may send to, were the pipeline given another
/// provider meanwhile.
#[tokio::test(flavor = "multi_thread")]
async fn a_reading_of_a_watch_sends_only_where_it_was_agreed_to() {
    let f = Folder::new();
    let shell = f.shell();
    let scans = f.scans_of(&[("a.pdf", 1)]);
    let agreed_to = |provider: &str| RunAsked {
        allow_send: false,
        agreed: vec![ProviderId::new(provider)],
        ..f.new_in(scans.clone())
    };
    let refused = commands::run(&shell, agreed_to("mistral"), OUT).await;
    assert_eq!(refused.unwrap_err().code(), Code::Consent);
    assert_eq!((f.calls(), shell.engine.jobs().unwrap().len()), (0, 0));
    let read = commands::run(&shell, agreed_to("gemini"), OUT).await;
    assert_eq!(read.unwrap(), Code::Done);
    assert_eq!(f.calls(), 1);
}

/// A file in a job stopped part-way is not given to a second job: the first is named, with how
/// it stands.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_in_an_unfinished_job_is_left_to_it() {
    let f = Folder::new();
    let shell = f.shell();
    f.stand_in.heavy.store(true, Ordering::SeqCst);
    let scans = f.scans_of(&[("a.pdf", 6)]);
    let asked = RunAsked {
        ceiling: Some(0.0001),
        ..f.new_in(scans.clone())
    };
    let (ended, _) = printed(commands::run(&shell, asked, OUT)).await;
    assert_eq!(ended.unwrap(), Code::Paused);
    let (_, lines) = printed(commands::run(&shell, f.new_in(scans), OUT)).await;
    let left = lines.iter().find(|l| l["event"] == "already_in_job");
    assert_eq!(left.unwrap()["status"], "paused");
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
}

/// The words for a person come with each line when both are asked for, and the notes as they
/// are.
#[tokio::test(flavor = "multi_thread")]
async fn both_the_words_and_the_lines_can_be_asked_for() {
    use crate::session::{Answers, OUTPUT_QUEUE, ServerMsg, Session, scope};
    use std::sync::mpsc;
    let f = Folder::new();
    let shell = f.shell();
    let scans = f.scans_of(&[("a.pdf", 1)]);
    let (tx, lines) = mpsc::sync_channel(OUTPUT_QUEUE);
    let (_terminal, cancel) = tokio::sync::watch::channel(0);
    let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
    let session = Session::new(tx, answers, cancel, PathBuf::new(), false, false);
    let both = Out {
        json: true,
        said: true,
    };
    let run = commands::run(&shell, f.new_in(scans), both);
    assert_eq!(scope(Arc::new(session), run).await.unwrap(), Code::Done);
    let (mut made, mut noted) = (None, false);
    for message in lines.try_iter() {
        let ServerMsg::Stdout { line } = message else {
            continue;
        };
        match serde_json::from_str::<Value>(&line) {
            Ok(event) if event["event"] == "job_created" => made = Some(event),
            Ok(_) => {}
            Err(_) => noted |= line.starts_with("[1/1] a.pdf"),
        }
    }
    let made = made.unwrap();
    assert!(made["said"].as_str().unwrap().starts_with("Job "), "{made}");
    assert!(made["job"].is_string());
    assert!(noted, "the notes were not said");
}

/// Waits for a job of `shell` to be held.
async fn held(shell: &Shell) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        let jobs = shell.engine.jobs().unwrap();
        if jobs.iter().any(|job| job.hold.is_some()) {
            return;
        }
        assert!(tokio::time::Instant::now() < deadline, "no job was held");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

impl Folder {
    /// The provider answers again, which another job's call that passes says at once, rather than
    /// the next time it is asked.
    async fn connected_again(&self, shell: &Shell) -> Code {
        self.stand_in.gone.store(false, Ordering::SeqCst);
        let mut other = self.run(true, None);
        other.files = vec![self.scans_of(&[("other.pdf", 1)])];
        commands::run(shell, other, OUT).await.unwrap()
    }
}

/// Without the flag a lost connection ends the command, the job paused; with it, the command
/// says that it waits and goes on by itself once the provider answers again, nothing read twice.
#[tokio::test(flavor = "multi_thread")]
async fn a_lost_connection_is_waited_out_when_asked() {
    use crate::session::{Answers, OUTPUT_QUEUE, ServerMsg, Session, scope};
    use std::sync::mpsc;
    let f = Folder::new();
    let shell = f.shell();
    f.stand_in.gone.store(true, Ordering::SeqCst);
    let ended = commands::run(&shell, f.run(true, None), OUT).await.unwrap();
    assert_eq!(ended, Code::Paused);
    let id = shell.engine.jobs().unwrap()[0].id.to_string();
    let asked = ResumeAsked {
        allow_send: true,
        wait_for_connection: true,
        ..resume(&id, None)
    };
    let (tx, lines) = mpsc::sync_channel(OUTPUT_QUEUE);
    let (_terminal, cancel) = tokio::sync::watch::channel(0);
    let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
    let session = Session::new(tx, answers, cancel, PathBuf::new(), false, false);
    let said_to_wait = |message| match message {
        ServerMsg::Stdout { line } => serde_json::from_str::<Value>(&line)
            .ok()
            .filter(|line| line["event"] == "waiting_for_connection"),
        _ => None,
    };
    let again = async {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        let waited = loop {
            if let Some(waited) = lines.try_iter().find_map(said_to_wait) {
                break waited;
            }
            assert!(tokio::time::Instant::now() < deadline, "no wait was said");
            tokio::time::sleep(Duration::from_millis(10)).await;
        };
        assert_eq!(waited["provider"], "gemini");
        f.connected_again(&shell).await
    };
    let resumed = scope(Arc::new(session), commands::resume(&shell, asked, OUT));
    let (ended, other) = tokio::join!(resumed, again);
    assert_eq!((ended.unwrap(), other), (Code::Done, Code::Done));
    assert_eq!(f.calls(), 4);
}

/// A connection back before the command has read that the job is paused: the job went on, and
/// so does the command, which would have ended as if the job were still paused.
#[tokio::test(flavor = "multi_thread")]
async fn a_connection_back_before_the_pause_is_read_is_no_end() {
    let f = Folder::new();
    let shell = f.shell();
    f.stand_in.gone.store(true, Ordering::SeqCst);
    let asked = RunAsked {
        wait_for_connection: true,
        ..f.run(true, None)
    };
    let all_done = async {
        held(&shell).await;
        assert_eq!(f.connected_again(&shell).await, Code::Done);
        let done = |job: &kalamu_core::JobSummary| job.status == JobStatus::Completed;
        while !shell.engine.jobs().unwrap().iter().all(done) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    // The command shares this task, which is kept from it until the job has gone on and is done.
    let runtime = tokio::runtime::Handle::current();
    let meanwhile = async {
        std::thread::scope(|threads| {
            threads.spawn(|| runtime.block_on(all_done));
        });
    };
    let (ended, ()) = tokio::join!(commands::run(&shell, asked, OUT), meanwhile);
    assert_eq!(ended.unwrap(), Code::Done);
}

/// Ctrl+C ends the wait at once and leaves the job paused for good.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_c_ends_the_wait_for_a_connection() {
    use crate::session::{Answers, OUTPUT_QUEUE, Session, scope};
    use std::sync::mpsc;
    let f = Folder::new();
    let shell = f.shell();
    f.stand_in.gone.store(true, Ordering::SeqCst);
    let (tx, _lines) = mpsc::sync_channel(OUTPUT_QUEUE);
    let (terminal, cancel) = tokio::sync::watch::channel(0);
    let answers = Answers::new(mpsc::channel().1, mpsc::channel().1);
    let session = Session::new(tx, answers, cancel, PathBuf::new(), false, false);
    let asked = RunAsked {
        wait_for_connection: true,
        ..f.run(true, None)
    };
    let stopped = async {
        held(&shell).await;
        terminal.send_modify(|n| *n += 1);
    };
    let run = scope(Arc::new(session), commands::run(&shell, asked, OUT));
    let (ended, ()) = tokio::join!(run, stopped);
    assert_eq!(ended.unwrap(), Code::Interrupted);
    let job = shell.engine.jobs().unwrap().remove(0);
    assert_eq!((job.status, job.hold), (JobStatus::Paused, None));
}
