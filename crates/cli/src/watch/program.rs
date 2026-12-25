//! The `kalamu-cli` a watch starts for each reading, and what it learns from its lines. A
//! program of its own takes the data folder, or hands its command to the open app, for as long
//! as it reads and no longer: Kalamu can be opened and closed while the watch waits. It shares
//! the watch's terminal, so Ctrl+C pauses the job it follows as it pauses `run`'s.

use std::collections::HashSet;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use super::check::Plan;
use super::{Ask, Reads, Turn};
use crate::exit::Code;
use crate::output::Out;
use crate::session;

/// How the watch was asked to run, for every `kalamu-cli` it starts.
pub(crate) struct Program {
    exe: PathBuf,
    /// The options every command takes, as the watch was given them.
    shared: Vec<OsString>,
    /// `watch`'s own words, for its check.
    watch: Vec<OsString>,
    out: Out,
    /// Where results go, when the watch was told.
    to: Option<String>,
    /// The notes said on the standard error, each once: a reading says again what the one
    /// before did.
    told: Mutex<HashSet<String>>,
}

/// One line a reading wrote.
enum Line {
    Out(String),
    Err(String),
}

impl Program {
    /// This very program, started again: found once, as an update may replace it meanwhile.
    pub fn new(
        shared: Vec<OsString>,
        watch: Vec<OsString>,
        to: Option<String>,
        out: Out,
    ) -> io::Result<Self> {
        Ok(Self {
            exe: std::env::current_exe()?,
            shared,
            watch,
            out,
            to,
            told: Mutex::default(),
        })
    }

    fn command(&self, args: impl IntoIterator<Item = OsString>) -> Command {
        let mut command = Command::new(&self.exe);
        command.args(&self.shared).args(args);
        command
    }

    /// The check made before anything is waited for, at the watch's own terminal: it asks for
    /// consent there, and says there why it refuses. What it found, and how it ended.
    pub async fn first_check(&self, allow_send: bool) -> io::Result<(Option<Plan>, Turn)> {
        let mut args = self.watch.clone();
        if self.out.json {
            args.insert(0, "--json".into());
        }
        if allow_send {
            args.push("--allow-send".into());
        }
        let mut command = self.command(args);
        command.stdout(Stdio::piped());
        let mut plan = None;
        let turn = self
            .follow(command, |line| match serde_json::from_str(line) {
                Ok(found) => plan = Some(found),
                // Only the error a script reads, with `--json`.
                Err(_) => session::write_stdout_line(line),
            })
            .await?;
        Ok((plan, turn))
    }

    /// Runs `command` to its end, each line of its output handed to `said`.
    async fn follow(&self, mut command: Command, mut said: impl FnMut(&str)) -> io::Result<Turn> {
        let mut child = command.spawn()?;
        let (tell, mut lines) = mpsc::channel(256);
        if let Some(stdout) = child.stdout.take() {
            tokio::spawn(read(stdout, tell.clone(), Line::Out));
        }
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(read(stderr, tell.clone(), Line::Err));
        }
        drop(tell);
        let mut turn = Turn::default();
        // Its own error, said again on the standard error: the watch says it once.
        let mut errors = Vec::new();
        let mut hear = |line: Line| match line {
            Line::Out(line) => {
                turn.hear(&line);
                said(&line);
            }
            Line::Err(line) => match line.strip_prefix("kalamu-cli: ") {
                Some(error) => errors.push(error.to_string()),
                None => session::write_stderr_line(&line),
            },
        };
        let ended = loop {
            tokio::select! {
                biased;
                Some(line) = lines.recv() => hear(line),
                ended = child.wait() => break ended?,
            }
        };
        // What it wrote last, still on its way. Not waited for long: a helper program that
        // outlives it may hold its output open.
        while let Ok(Some(line)) = tokio::time::timeout(LAST_WORDS, lines.recv()).await {
            hear(line);
        }
        turn.code = ended.code().and_then(Code::from_number);
        if turn.error.is_none() && !matches!(turn.code, Some(Code::Done)) {
            turn.error = errors.pop();
        }
        for note in errors {
            if turn.error.as_ref() != Some(&note) {
                self.note(note);
            }
        }
        Ok(turn)
    }

    fn note(&self, note: String) {
        let mut told = self
            .told
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !told.contains(&note) {
            session::write_stderr_line(&format!("kalamu-cli: {note}"));
            told.insert(note);
        }
    }
}

/// How long the last lines of a program that ended are waited for.
const LAST_WORDS: Duration = Duration::from_secs(1);

/// Hands over each line of `from` until it ends.
async fn read(from: impl AsyncRead + Unpin, tell: mpsc::Sender<Line>, as_line: fn(String) -> Line) {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    while from.read_until(b'\n', &mut line).await.is_ok_and(|n| n > 0) {
        let text = String::from_utf8_lossy(&line);
        let text = text.trim_end_matches(['\n', '\r']).to_string();
        if tell.send(as_line(text)).await.is_err() {
            return;
        }
        line.clear();
    }
}

impl Reads for Program {
    async fn ask(&self, plan: &Plan, ask: Ask<'_>) -> io::Result<Turn> {
        let mut args: Vec<OsString> = vec!["--json".into()];
        let agreed = plan
            .agreed
            .iter()
            .flat_map(|provider| ["--agreed".into(), provider.as_str().into()]);
        match ask {
            Ask::New { files, ceiling_usd } => {
                args.extend(["run", "--only-new", "--wait-for-connection"].map(OsString::from));
                args.extend(["--pipeline".into(), plan.pipeline.clone().into()]);
                if let Some(to) = &self.to {
                    args.extend(["--out".into(), to.into()]);
                }
                if let Some(ceiling) = ceiling_usd {
                    args.extend(["--ceiling".into(), ceiling.to_string().into()]);
                }
                args.extend(agreed);
                args.extend(files.iter().map(OsString::from));
            }
            Ask::Rest { job } => {
                args.extend(["resume", "--wait-for-connection", job].map(OsString::from));
                args.extend(agreed);
            }
            Ask::Check => {
                args.extend(self.watch.iter().cloned());
                args.extend(agreed);
            }
        }
        if !self.out.json {
            args.insert(0, "--said".into());
        }
        let mut command = self.command(args);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // The check only answers: what it found is known.
        let says = !matches!(ask, Ask::Check);
        self.follow(command, |line| {
            if says && let Some(line) = shown(line, self.out) {
                session::write_stdout_line(&line);
            }
        })
        .await
    }
}

/// What the watch shows of a reading's line: all of it to a script; to a person, its words. Not
/// its error, which the watch says with what it does about it.
fn shown(line: &str, out: Out) -> Option<String> {
    let Ok(event) = serde_json::from_str::<Value>(line) else {
        // A note for a person.
        return (!out.json).then(|| line.to_string());
    };
    if event["event"] == "error" {
        return None;
    }
    if out.json {
        return Some(line.to_string());
    }
    let said = event["said"].as_str()?;
    (!said.is_empty()).then(|| said.to_string())
}

impl Turn {
    /// Takes from a reading's line what the watch goes by.
    fn hear(&mut self, line: &str) {
        let Ok(line) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let text = |value: &Value| value.as_str().map(str::to_string);
        match line["event"].as_str() {
            Some("job_created") => {
                self.job = text(&line["job"]);
                self.files = line["files"].as_u64().unwrap_or_default();
            }
            Some("job_finished") => {
                let job = &line["job"];
                self.job = text(&job["id"]);
                self.unfinished = matches!(
                    job["status"].as_str(),
                    Some("completed_with_errors" | "cancelled")
                );
                self.cost_usd = job["cost_usd"].as_f64().unwrap_or_default();
                self.at_ceiling = job["hold"]["kind"] == "ceiling";
            }
            Some("not_read") => self.not_read.extend(text(&line["path"])),
            Some("error") => self.error = text(&line["message"]),
            _ => {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    const PERSON: Out = Out {
        json: false,
        said: false,
    };
    const SCRIPT: Out = Out {
        json: true,
        said: false,
    };

    #[test]
    fn a_reading_is_told_by_its_lines() {
        let mut turn = Turn::default();
        for line in [
            json!({ "event": "not_read", "file": "b.pdf", "path": "/scans/b.pdf" }).to_string(),
            json!({ "event": "job_created", "job": "3f2a", "files": 2 }).to_string(),
            "[1/2] a.pdf: done".to_string(),
            json!({ "event": "job_finished",
                "job": { "id": "3f2a", "status": "completed_with_errors", "cost_usd": 0.25,
                    "hold": { "kind": "ceiling" } } })
            .to_string(),
            json!({ "event": "error", "message": "no room" }).to_string(),
        ] {
            turn.hear(&line);
        }
        let expected = Turn {
            code: None,
            job: Some("3f2a".into()),
            files: 2,
            not_read: vec!["/scans/b.pdf".into()],
            unfinished: true,
            cost_usd: 0.25,
            at_ceiling: true,
            error: Some("no room".into()),
        };
        assert_eq!(turn, expected);
    }

    #[test]
    fn a_person_reads_its_words_and_a_script_its_lines() {
        let made = json!({ "event": "job_created", "job": "3f2a", "said": "Job 3f2a" }).to_string();
        assert_eq!(shown(&made, PERSON).unwrap(), "Job 3f2a");
        assert_eq!(shown(&made, SCRIPT).unwrap(), made);
        let silent = json!({ "event": "progress", "said": "" }).to_string();
        assert_eq!(shown(&silent, PERSON), None);
        assert_eq!(
            shown("[1/2] a.pdf: done", PERSON).unwrap(),
            "[1/2] a.pdf: done"
        );
        assert_eq!(shown("[1/2] a.pdf: done", SCRIPT), None);
        let error = json!({ "event": "error", "message": "m", "said": "m" }).to_string();
        assert_eq!((shown(&error, PERSON), shown(&error, SCRIPT)), (None, None));
    }
}
