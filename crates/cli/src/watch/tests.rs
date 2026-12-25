//! The watch's own rules, its readings a stand-in's: what is read, in what order, what ends it
//! and what does not. The real program is run by `crates/cli/tests/watch.rs`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Instant;

use kalamu_core::ProviderId;
use serde_json::json;

use super::check::Asks;
use super::follow::{MOST, groups};
use super::*;

/// What one reading was asked, by the names of its files.
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    /// The check before anything is waited for, and whether sending was agreed to.
    First(bool),
    New(Vec<String>, Option<f64>),
    Rest(String),
    Check,
}

fn new(files: &[&str]) -> Asked {
    Asked::New(files.iter().map(ToString::to_string).collect(), None)
}

/// Answers each reading with the next of its answers; every one after the last as a job read
/// whole, for a cent. Ctrl+C once it has been asked so many times.
struct StandIn {
    answers: RefCell<VecDeque<Turn>>,
    asked: RefCell<Vec<Asked>>,
    ends_after: usize,
    press: watch::Sender<u32>,
    /// Done while it reads.
    meanwhile: Box<dyn Fn(usize)>,
}

fn done(job: &str, files: u64) -> Turn {
    Turn {
        code: Some(Code::Done),
        job: Some(job.into()),
        files,
        cost_usd: 0.01,
        ..Turn::default()
    }
}

fn failed(code: Code, why: &str) -> Turn {
    Turn {
        code: Some(code),
        error: Some(why.into()),
        ..Turn::default()
    }
}

impl StandIn {
    fn new(
        answers: Vec<Turn>,
        ends_after: usize,
        meanwhile: impl Fn(usize) + 'static,
    ) -> (Self, Terminal) {
        let (press, stop) = watch::channel(0);
        let stand_in = Self {
            answers: RefCell::new(answers.into()),
            asked: RefCell::default(),
            ends_after,
            press,
            meanwhile: Box::new(meanwhile),
        };
        (stand_in, Terminal::hasty(OUT, stop))
    }

    fn answer(&self, asked: Asked, files: usize) -> Turn {
        self.asked.borrow_mut().push(asked);
        let times = self.asked.borrow().len();
        (self.meanwhile)(times);
        if times >= self.ends_after {
            self.press.send_modify(|pressed| *pressed += 1);
        }
        let next = self.answers.borrow_mut().pop_front();
        next.unwrap_or_else(|| done("later", files as u64))
    }
}

/// Reads letters with one model of a provider the researcher agreed to in Kalamu.
fn letters() -> Plan {
    Plan {
        pipeline: "pipeline-1".into(),
        name: "Letters".into(),
        task: kalamu_core::Task::TextExtraction,
        models: vec!["Gemini Helium".into()],
        results: None,
        sends_to: vec!["Google Gemini".into()],
        agreed: Vec::new(),
        asks: None,
        ceiling_usd: None,
        free: false,
    }
}

impl Reads for StandIn {
    /// The plan of [`letters`], when the check is answered as done, or as not agreed to yet.
    async fn check(&self, allow_send: bool) -> io::Result<(Option<Plan>, Turn)> {
        let turn = self.answer(Asked::First(allow_send), 0);
        let asks = (turn.code == Some(Code::Consent)).then(|| Asks {
            providers: vec![ProviderId::new("gemini")],
            names: "Google Gemini".into(),
        });
        let plan = matches!(turn.code, Some(Code::Done | Code::Consent))
            .then(|| Plan { asks, ..letters() });
        Ok((plan, turn))
    }

    async fn ask(&self, _: &Plan, ask: Ask<'_>) -> io::Result<Turn> {
        let name = |path: &String| {
            let name = Path::new(path).file_name().unwrap();
            name.to_string_lossy().into_owned()
        };
        let (asked, files) = match ask {
            Ask::New { files, ceiling_usd } => (
                Asked::New(files.iter().map(name).collect(), ceiling_usd),
                files.len(),
            ),
            Ask::Rest { job } => (Asked::Rest(job.into()), 0),
            Ask::Check => (Asked::Check, 0),
        };
        Ok(self.answer(asked, files))
    }
}

struct Scans {
    dir: tempfile::TempDir,
    answers: Vec<Turn>,
    ceiling_usd: Option<f64>,
}

const OUT: Out = Out {
    json: true,
    said: false,
};

impl Scans {
    fn new(answers: Vec<Turn>) -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
            answers,
            ceiling_usd: None,
        }
    }

    /// Lands `names`, each a second after the one before.
    fn land(&self, names: &[&str]) {
        land(self.dir.path(), names);
    }

    /// A watch that ends once it has asked for `ends_after` readings, and what is in the folder
    /// when it starts is read.
    fn watch(&self, ends_after: usize, meanwhile: impl Fn(usize) + 'static) -> Watch<StandIn> {
        let (reads, terminal) = StandIn::new(self.answers.clone(), ends_after, meanwhile);
        let plan = Plan {
            ceiling_usd: self.ceiling_usd,
            ..letters()
        };
        let mut watch = Watch {
            folder: Folder::new(self.dir.path(), None, plan.task, Duration::ZERO),
            reads,
            plan,
            terminal,
            look: Duration::from_millis(2),
            gone: false,
            done: Done::default(),
        };
        let folder = self.dir.path().display().to_string();
        watch.start(&folder, true).unwrap();
        watch
    }
}

fn land(folder: &Path, names: &[&str]) {
    let first = std::time::SystemTime::now() - Duration::from_secs(600);
    for (n, name) in names.iter().enumerate() {
        let path = folder.join(name);
        std::fs::write(&path, format!("the page of {name}")).unwrap();
        let date = first + Duration::from_secs(n as u64);
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_times(std::fs::FileTimes::new().set_modified(date))
            .unwrap();
    }
}

/// The watch run to its end: how it ended, what it asked for, and what it did.
async fn followed(mut watch: Watch<StandIn>) -> (Result<Code, String>, Vec<Asked>, Done) {
    let end = tokio::time::timeout(Duration::from_secs(20), watch.follow()).await;
    let end = end.expect("the watch did not end");
    let asked = watch.reads.asked.into_inner();
    (end.map_err(|e| e.to_string()), asked, watch.done)
}

/// A watch that has not started, its checks answered as `answers`: what it is to go by, and how
/// many times it checked. Ctrl+C at the check numbered `ends_after`.
async fn planned_by(
    answers: Vec<Turn>,
    ends_after: usize,
    allow_send: bool,
) -> (Result<Option<Plan>, CliError>, usize) {
    let (reads, mut terminal) = StandIn::new(answers, ends_after, |_| ());
    let plan = planned(&reads, &mut terminal, allow_send).await;
    let asked = reads.asked.into_inner();
    assert!(asked.iter().all(|asked| *asked == Asked::First(allow_send)));
    (plan, asked.len())
}

/// Two watches, or a watch and another command, may be started together when a session opens:
/// the one that finds the data folder in use is not lost for that.
#[tokio::test]
async fn a_watch_waits_to_start_while_another_command_uses_the_data_folder() {
    let held = failed(Code::InUse, "another kalamu-cli is using it");
    let answers = vec![held.clone(), held.clone(), held.clone(), done("", 0)];
    let (plan, times) = planned_by(answers, 9, true).await;
    assert_eq!(plan.unwrap(), Some(letters()));
    assert_eq!(times, 4);

    let (plan, times) = planned_by(vec![held.clone(), held], 2, true).await;
    assert_eq!((plan.unwrap(), times), (None, 2), "Ctrl+C ends the wait");
}

/// What waiting would not change is said at once, with the code a script goes by.
#[tokio::test]
async fn a_watch_that_cannot_read_does_not_start() {
    let (refused, times) = planned_by(
        vec![failed(Code::NotFound, "no saved pipeline “L”")],
        9,
        true,
    )
    .await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::NotFound);
    assert_eq!(refused.to_string(), "no saved pipeline “L”");
    assert_eq!(times, 1);

    // With nobody at the terminal to agree.
    let (refused, times) = planned_by(vec![failed(Code::Consent, "not agreed to")], 9, false).await;
    assert_eq!(refused.unwrap_err().code(), Code::Consent);
    assert_eq!(times, 1);
}

/// Ctrl+C reaches the reading and the watch at once: a reading that does not answer it yet is
/// stopped by it, and may be seen to end before the key is heard. Its job is not gone on with.
#[tokio::test]
async fn a_reading_that_ctrl_c_stops_is_not_gone_on_with() {
    let stopped = |job: Option<&str>| Turn {
        code: None,
        job: job.map(str::to_string),
        ..Turn::default()
    };
    for job in [Some("3f2a"), None] {
        let scans = Scans::new(vec![stopped(job)]);
        scans.land(&["a.pdf"]);
        let mut watch = scans.watch(9, |_| ());
        watch.terminal.heard = Duration::from_secs(30);
        let press = watch.reads.press.clone();
        let late = async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            press.send_modify(|times| *times += 1);
        };
        let (end, ()) = tokio::join!(watch.follow(), late);
        assert_eq!(end.unwrap(), Code::Interrupted);
        assert_eq!(watch.reads.asked.borrow().as_slice(), [new(&["a.pdf"])]);
        assert_eq!(watch.done.not_read, 0);
    }
}

/// Stopped by something else than Ctrl+C (the system, short of memory), a reading that had made
/// no job yet says nothing of why: its file is told as one that could not be read.
#[tokio::test]
async fn a_reading_the_system_stops_does_not_end_the_watch() {
    let scans = Scans::new(vec![Turn::default(), failed(Code::Done, "")]);
    scans.land(&["a.pdf"]);
    let folder = scans.dir.path().to_path_buf();
    let watch = scans.watch(3, move |times| {
        if times == 2 {
            land(&folder, &["b.pdf"]);
        }
    });
    let (end, asked, did) = followed(watch).await;
    assert_eq!(end, Ok(Code::Interrupted));
    assert_eq!(asked, [new(&["a.pdf"]), Asked::Check, new(&["b.pdf"])]);
    assert_eq!((did.jobs, did.not_read), (1, 1));
}

#[tokio::test]
async fn what_lands_is_read_together_then_what_landed_meanwhile() {
    let scans = Scans::new(vec![done("3f2a", 2)]);
    scans.land(&["b.pdf", "a.pdf"]);
    let folder = scans.dir.path().to_path_buf();
    let watch = scans.watch(2, move |times| {
        if times == 1 {
            land(&folder, &["c.pdf"]);
        }
    });
    let (end, asked, did) = followed(watch).await;
    assert_eq!(end, Ok(Code::Interrupted));
    assert_eq!(asked, [new(&["b.pdf", "a.pdf"]), new(&["c.pdf"])]);
    assert_eq!((did.jobs, did.files, did.not_read), (2, 3, 0));
    assert!((did.cost_usd - 0.02).abs() < 1e-9, "{}", did.cost_usd);
}

/// Some pages failed, or the job was cancelled in the app: said by its reading, counted for the
/// end, and no reason to leave the files that land next.
#[tokio::test]
async fn a_job_that_ends_unfinished_does_not_end_the_watch() {
    let unfinished = Turn {
        code: Some(Code::Unfinished),
        unfinished: true,
        ..done("3f2a", 1)
    };
    let scans = Scans::new(vec![unfinished]);
    scans.land(&["a.pdf"]);
    let folder = scans.dir.path().to_path_buf();
    let watch = scans.watch(2, move |_| land(&folder, &["b.pdf"]));
    let (end, asked, did) = followed(watch).await;
    assert_eq!(end, Ok(Code::Interrupted));
    assert_eq!(asked, [new(&["a.pdf"]), new(&["b.pdf"])]);
    assert_eq!((did.jobs, did.unfinished), (2, 1));
}

/// What Kalamu writes beside a scan lands in the folder too, and is not read in its turn.
#[tokio::test]
async fn results_beside_their_source_are_not_read() {
    let scans = Scans::new(Vec::new());
    scans.land(&["a.pdf"]);
    let folder = scans.dir.path().to_path_buf();
    let watch = scans.watch(2, move |times| {
        if times == 1 {
            let record = json!({ "source": { "file_name": "a.pdf", "sha256": "x" } });
            let at = folder.join("a.provenance.json");
            std::fs::write(at, record.to_string()).unwrap();
            land(&folder, &["a.searchable.pdf", "b.pdf"]);
        }
    });
    let (_, asked, _) = followed(watch).await;
    assert_eq!(asked, [new(&["a.pdf"]), new(&["b.pdf"])]);
}

/// The ceiling is the whole watch's: each reading is given what is left of it.
#[tokio::test]
async fn the_ceiling_holds_for_every_reading_together() {
    let mut scans = Scans::new(vec![Turn {
        cost_usd: 0.75,
        ..done("3f2a", 1)
    }]);
    scans.ceiling_usd = Some(1.0);
    scans.land(&["a.pdf"]);
    let folder = scans.dir.path().to_path_buf();
    let watch = scans.watch(2, move |_| land(&folder, &["b.pdf"]));
    let (_, asked, _) = followed(watch).await;
    let given = |files: &[&str], ceiling| {
        let files = files.iter().map(ToString::to_string).collect();
        Asked::New(files, Some(ceiling))
    };
    assert_eq!(asked, [given(&["a.pdf"], 1.0), given(&["b.pdf"], 0.25)]);
}

#[tokio::test]
async fn a_spent_ceiling_ends_the_watch_before_the_next_reading() {
    // A reading may pass its ceiling by the calls in flight.
    let mut scans = Scans::new(vec![Turn {
        cost_usd: 1.01,
        ..done("3f2a", 1)
    }]);
    scans.ceiling_usd = Some(1.0);
    scans.land(&["a.pdf"]);
    let folder = scans.dir.path().to_path_buf();
    let mut watch = scans.watch(9, move |_| land(&folder, &["b.pdf"]));
    assert_eq!(watch.follow().await.unwrap(), Code::Paused);
    assert_eq!(watch.reads.asked.borrow().len(), 1);
    assert_eq!(watch.folder.waiting(), 1);
}

#[tokio::test]
async fn a_paused_job_ends_the_watch() {
    for at_ceiling in [true, false] {
        let paused = Turn {
            code: Some(Code::Paused),
            at_ceiling,
            ..done("3f2a", 1)
        };
        let scans = Scans::new(vec![paused]);
        scans.land(&["a.pdf"]);
        let (end, asked, _) = followed(scans.watch(9, |_| ())).await;
        assert_eq!(end, Ok(Code::Paused));
        assert_eq!(asked.len(), 1);
    }
    // The month's ceiling: refused at its start, and said why.
    let month = Turn {
        error: Some("the month's ceiling is reached".into()),
        code: Some(Code::Paused),
        ..done("3f2a91c0-77", 1)
    };
    let scans = Scans::new(vec![month]);
    scans.land(&["a.pdf"]);
    let (end, _, _) = followed(scans.watch(9, |_| ())).await;
    let said = end.unwrap_err();
    assert!(said.starts_with("the month's ceiling is reached"), "{said}");
    assert!(said.contains("resume 3f2a91c0"), "{said}");
}

/// The open app that ran the job was closed: the job goes on, its files counted once.
#[tokio::test]
async fn a_job_cut_short_is_gone_on_with_once() {
    let cut = Turn {
        code: Some(Code::Error),
        error: Some("the running Kalamu app closed".into()),
        cost_usd: 0.0,
        ..done("3f2a", 3)
    };
    let rest = Turn {
        cost_usd: 0.3,
        files: 0,
        ..done("3f2a", 3)
    };
    let scans = Scans::new(vec![cut.clone(), rest]);
    scans.land(&["a.pdf"]);
    let (end, asked, did) = followed(scans.watch(2, |_| ())).await;
    assert_eq!(end, Ok(Code::Interrupted));
    assert_eq!(asked, [new(&["a.pdf"]), Asked::Rest("3f2a".into())]);
    assert_eq!((did.jobs, did.files), (1, 3));
    assert!((did.cost_usd - 0.3).abs() < 1e-9);

    // Cut short again: something is wrong that no later file would change.
    let again = Turn {
        error: Some("the database cannot be written".into()),
        ..cut.clone()
    };
    let scans = Scans::new(vec![cut, again]);
    scans.land(&["a.pdf"]);
    let (end, asked, _) = followed(scans.watch(9, |_| ())).await;
    assert!(end.unwrap_err().contains("cannot be written"));
    assert_eq!(asked.len(), 2);
}

/// Another command, or the app, holds the data folder: the files wait, none lost.
#[tokio::test]
async fn a_reading_waits_for_the_data_folder() {
    let held = failed(Code::InUse, "another kalamu-cli is using it");
    let scans = Scans::new(vec![held.clone(), held, done("3f2a", 1)]);
    scans.land(&["a.pdf"]);
    let (end, asked, did) = followed(scans.watch(3, |_| ())).await;
    assert_eq!(end, Ok(Code::Interrupted));
    assert_eq!(asked, vec![new(&["a.pdf"]); 3]);
    assert_eq!((did.jobs, did.not_read), (1, 0));
}

/// Refused as a whole, a group is tried by halves: only the file that is why is left out.
#[tokio::test]
async fn one_file_refused_does_not_keep_the_others_from_being_read() {
    let refused = || failed(Code::KeptHere, "“Interviews” is kept on this computer");
    let scans = Scans::new(vec![
        refused(),
        done("1", 1),
        refused(),
        refused(),
        failed(Code::Done, ""),
        done("2", 1),
    ]);
    scans.land(&["a.pdf", "b.pdf", "c.pdf"]);
    let mut watch = scans.watch(6, |_| ());
    assert_eq!(watch.follow().await.unwrap(), Code::Interrupted);
    assert_eq!(
        watch.reads.asked.borrow().as_slice(),
        [
            new(&["a.pdf", "b.pdf", "c.pdf"]),
            new(&["a.pdf"]),
            new(&["b.pdf", "c.pdf"]),
            new(&["b.pdf"]),
            Asked::Check,
            new(&["c.pdf"]),
        ]
    );
    assert_eq!((watch.done.files, watch.done.not_read), (2, 1));
    assert_eq!(
        watch.folder.waiting(),
        0,
        "not tried again until it changes"
    );
}

/// The file is not to blame when the pipeline cannot read at all any more: the watch ends
/// rather than leave out every file that lands.
#[tokio::test]
async fn a_pipeline_that_can_no_longer_read_ends_the_watch() {
    let scans = Scans::new(vec![
        failed(Code::Error, "Unknown model"),
        failed(Code::NotFound, "no saved pipeline “Letters”"),
    ]);
    scans.land(&["a.pdf"]);
    let mut watch = scans.watch(9, |_| ());
    let end = watch.follow().await.unwrap_err();
    assert_eq!(end.code(), Code::NotFound);
    assert_eq!(watch.folder.waiting(), 1, "still to be read");
}

#[tokio::test]
async fn what_the_researcher_must_put_right_ends_the_watch() {
    for code in [Code::Consent, Code::NotFound] {
        let scans = Scans::new(vec![failed(code, "refused")]);
        scans.land(&["a.pdf"]);
        let mut watch = scans.watch(9, |_| ());
        assert_eq!(watch.follow().await.unwrap_err().code(), code);
        assert_eq!(watch.reads.asked.borrow().len(), 1);
    }
}

/// A scan moved away between its landing and its reading: the others are read.
#[tokio::test]
async fn a_file_gone_since_it_landed_is_no_reason_to_end() {
    let scans = Scans::new(vec![failed(Code::NotFound, "a.pdf cannot be found")]);
    scans.land(&["a.pdf", "b.pdf"]);
    let gone = scans.dir.path().join("a.pdf");
    let watch = scans.watch(2, move |times| {
        if times == 1 {
            std::fs::remove_file(&gone).unwrap();
        }
    });
    let (end, asked, did) = followed(watch).await;
    assert_eq!(end, Ok(Code::Interrupted));
    assert_eq!(asked, [new(&["a.pdf", "b.pdf"]), new(&["b.pdf"])]);
    assert_eq!(did.not_read, 0);
}

/// A file its reading could not read is counted once and not handed over again.
#[tokio::test]
async fn a_file_that_cannot_be_read_is_counted_once() {
    let scans = Scans::new(Vec::new());
    scans.land(&["a.pdf", "b.pdf", "c.pdf"]);
    let broken = scans.dir.path().join("b.pdf").display().to_string();
    let refused = Turn {
        not_read: vec![broken],
        ..failed(Code::KeptHere, "kept")
    };
    let scans = Scans {
        answers: vec![refused, done("1", 1), done("2", 1)],
        ..scans
    };
    let (_, asked, did) = followed(scans.watch(3, |_| ())).await;
    assert_eq!(asked[1..], [new(&["a.pdf"]), new(&["c.pdf"])]);
    assert_eq!((did.files, did.not_read), (2, 1));
}

#[tokio::test]
async fn ctrl_c_ends_a_watch_that_waits() {
    let scans = Scans::new(Vec::new());
    let mut watch = scans.watch(9, |_| ());
    watch.look = Duration::from_secs(60);
    let press = watch.reads.press.clone();
    let pressed = async move {
        tokio::time::sleep(Duration::from_millis(20)).await;
        press.send_modify(|times| *times += 1);
    };
    let started = Instant::now();
    let (end, ()) = tokio::join!(watch.follow(), pressed);
    assert_eq!(end.unwrap(), Code::Interrupted);
    assert!(started.elapsed() < Duration::from_secs(30));
}

/// A folder on a drive taken out is waited for, and what lands on it once it is back is read.
#[tokio::test]
async fn a_folder_that_goes_is_waited_for() {
    let scans = Scans::new(Vec::new());
    let folder = scans.dir.path().to_path_buf();
    let away = folder.with_extension("away");
    let mut watch = scans.watch(1, |_| ());
    std::fs::rename(&folder, &away).unwrap();
    let back = async {
        tokio::time::sleep(Duration::from_millis(30)).await;
        std::fs::rename(&away, &folder).unwrap();
        land(&folder, &["a.pdf"]);
    };
    let (end, ()) = tokio::join!(watch.follow(), back);
    assert_eq!(end.unwrap(), Code::Interrupted);
    assert_eq!(watch.reads.asked.borrow().as_slice(), [new(&["a.pdf"])]);
}

#[test]
fn a_reading_names_as_many_files_as_a_command_takes() {
    let path = |n: usize| format!("{n:0>97}");
    let all: Vec<String> = (0..600).map(path).collect();
    let parts = groups(all.clone());
    let sizes: Vec<usize> = parts.iter().map(Vec::len).collect();
    assert_eq!(sizes, [240, 240, 120]);
    assert_eq!(parts.concat(), all);
    // One path is never too long to be tried.
    assert_eq!(groups(vec!["a".repeat(MOST * 2), "b".into()]).len(), 2);
}

/// How pages are prepared goes with every reading, and with the check, in words each takes.
#[test]
fn what_is_asked_of_the_pages_goes_with_every_reading() {
    use clap::Parser;
    use std::ffi::OsStr;
    let typed = ["--turn", "270", "--split-double-pages", "--fold", "47.25"];
    let parsed = |words: &[&OsStr]| {
        let named = [OsStr::new("kalamu-cli")].into_iter();
        crate::Cli::try_parse_from(named.chain(words.iter().copied()))
            .unwrap_or_else(|e| panic!("{e}"))
            .command
    };
    let watch = [&["watch", "scans", "-p", "Letters"][..], &typed[..]].concat();
    let watch: Vec<&OsStr> = watch.into_iter().map(OsStr::new).collect();
    let crate::Command::Watch(args) = parsed(&watch) else {
        panic!("not a watch");
    };
    let each = args.each(Some("results".into()));
    assert_eq!(each, [&typed[..], &["--out", "results"]].concat());

    let run = ["run", "a.png", "-p", "Letters"].map(OsStr::new);
    let run: Vec<_> = run
        .into_iter()
        .chain(each.iter().map(|w| w.as_os_str()))
        .collect();
    assert!(matches!(parsed(&run), crate::Command::Run(_)));
    let check = args.as_check("/scans", &each);
    let words: Vec<&OsStr> = check.iter().map(|w| w.as_os_str()).collect();
    let crate::Command::Watch(check) = parsed(&words) else {
        panic!("not a watch");
    };
    assert!(!check.waits());
    assert_eq!(check.each(Some("results".into())), each);
}
