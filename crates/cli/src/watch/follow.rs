//! The watch once it has started: looks at the folder, has what landed read, and goes by how each
//! reading ended. What concerns one file or one job is said and the next file waited for; what
//! no later file would change ends the watch, with how to go on.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::json;
use tokio::sync::watch;

use super::check::Plan;
use super::landed::Folder;
use super::{Ask, Reads, Turn};
use crate::commands::{own_result, say_not_read};
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};

/// The most characters of paths in one reading: Windows takes 32,767 in a command.
pub(super) const MOST: usize = 24_000;

/// What the watch has done so far.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Done {
    pub jobs: u32,
    pub files: u64,
    /// The jobs that did not read everything.
    pub unfinished: u32,
    pub not_read: usize,
    pub cost_usd: f64,
}

/// Why the watch ends.
#[derive(Debug, PartialEq)]
pub(super) enum End {
    /// Ctrl+C; the job it paused, if one ran.
    Interrupted(Option<String>),
    /// What it may spend is spent; the job that was paused there, if one was.
    Ceiling(Option<String>),
    /// A job paused for another reason, which waits for the researcher.
    Paused(Option<String>),
    /// What no later file would change.
    Failed(Code, String),
}

pub(super) struct Watch<R> {
    pub folder: Folder,
    pub reads: R,
    pub plan: Plan,
    pub out: Out,
    pub stop: watch::Receiver<u32>,
    pub look: Duration,
    pub again: Duration,
    /// The folder could not be read when it was last looked at.
    pub gone: bool,
    /// A reading waits for the data folder.
    pub held: bool,
    pub done: Done,
}

impl<R: Reads> Watch<R> {
    /// Says what is watched, how, and what it may do; the files there now left as they are,
    /// unless they are to be read too.
    pub fn start(&mut self, folder: &str, existing: bool) -> Result<(), CliError> {
        let unread = |e: io::Error| CliError::Other(format!("{folder} cannot be read: {e}"));
        let landed = self.folder.look(Instant::now()).map_err(unread)?;
        let there = if existing {
            self.folder.waiting()
        } else {
            self.folder.leave_all()
        };
        let plan = &self.plan;
        let mut words = vec![format!(
            "Watching {folder}: each new file is read with “{}” ({}).",
            plan.name,
            plan.models.join(", ")
        )];
        words.push(if plan.sends_to.is_empty() {
            "Nothing leaves this computer.".to_string()
        } else {
            format!("Each is sent to {}.", plan.sends_to.join(", "))
        });
        if let Some(results) = &plan.results {
            words.push(format!("Results go to {results}."));
        }
        match plan.ceiling_usd {
            Some(ceiling) => words.push(format!("It ends once {} are spent.", usd(Some(ceiling)))),
            None if !plan.free => {
                words.push("It has no ceiling: --ceiling gives it one.".to_string());
            }
            None => {}
        }
        if there > 0 {
            words.push(if existing {
                format!("{there} file(s) are there already: those it has not read come first.")
            } else {
                format!(
                    "{there} file(s) are there already, and left as they are: --existing reads \
                     them too."
                )
            });
        }
        words.push("Ctrl+C ends the watch.".to_string());
        self.out.say(
            words.join("\n"),
            json!({
                "event": "watching",
                "folder": folder,
                "pipeline": plan.pipeline,
                "name": plan.name,
                "task": plan.task,
                "models": plan.models,
                "sends_to": plan.sends_to,
                "results": plan.results,
                "ceiling_usd": plan.ceiling_usd,
                "already_there": there,
                "existing": existing,
            }),
        );
        self.unnamed(&landed.unnamed);
        Ok(())
    }

    /// Reads what lands until something ends the watch, then says what it did.
    pub async fn follow(&mut self) -> Result<Code, CliError> {
        let end = loop {
            if self.stopped() {
                break End::Interrupted(None);
            }
            let started = Instant::now();
            let ready = self.landed();
            if ready.is_empty() {
                // A folder slow to list is not listed all the time.
                let pause = self.look.max(started.elapsed() * 10);
                if self.interrupted(pause).await {
                    break End::Interrupted(None);
                }
                continue;
            }
            if let Err(end) = self.read(ready).await {
                break end;
            }
        };
        self.ended(end)
    }

    /// The files ready to be read, what Kalamu wrote beside them left out.
    fn landed(&mut self) -> Vec<String> {
        let landed = match self.folder.look(Instant::now()) {
            Ok(landed) => landed,
            Err(e) => {
                if !std::mem::replace(&mut self.gone, true) {
                    self.out.say(
                        format!("The folder cannot be read now ({e}): waiting for it."),
                        json!({ "event": "folder_gone", "message": e.to_string() }),
                    );
                }
                return Vec::new();
            }
        };
        if std::mem::take(&mut self.gone) {
            self.out
                .say("The folder is back.", json!({ "event": "folder_back" }));
        }
        self.unnamed(&landed.unnamed);
        let (mut ready, mut own) = (Vec::new(), Vec::new());
        for path in landed.ready {
            // Results beside their source land here too, and would be read in their turn.
            match kalamu_engine::written_from(Path::new(&path)).filter(|from| from.beside) {
                Some(from) => {
                    if self.out.json {
                        self.out.say("", own_result(&path, &from.file_name));
                    }
                    own.push(path);
                }
                None => ready.push(path),
            }
        }
        self.folder.take(&own);
        ready
    }

    fn unnamed(&mut self, paths: &[String]) {
        for path in paths {
            say_not_read(path, "its name is not UTF-8: rename it first", self.out);
            self.done.not_read += 1;
        }
    }

    /// Reads `files`, as many at a time as one command takes.
    async fn read(&mut self, files: Vec<String>) -> Result<(), End> {
        let mut groups = groups(files);
        groups.reverse();
        while let Some(files) = groups.pop() {
            if self.stopped() {
                return Err(End::Interrupted(None));
            }
            let left = self.plan.ceiling_usd.map(|most| most - self.done.cost_usd);
            if left.is_some_and(|left| left <= 0.0) {
                return Err(End::Ceiling(None));
            }
            let new = Ask::New {
                files: &files,
                ceiling_usd: left,
            };
            let mut turn = self.ask(new).await?;
            // Cut short once its job was made, as when the open app that ran it is closed: gone
            // on with, once.
            if let Some(job) = turn.job.clone()
                && !turn.has_ended()
            {
                let rest = self.ask(Ask::Rest { job: &job }).await?;
                turn = Turn {
                    job: Some(job),
                    files: turn.files,
                    not_read: turn.not_read,
                    ..rest
                };
            }
            self.count(&turn);
            if turn.job.is_some() {
                self.folder.take(&files);
            } else {
                self.folder.take(&turn.not_read);
            }
            if self.stopped() || turn.code == Some(Code::Interrupted) {
                // Its last piece may have ended the job as the key was pressed.
                let paused = matches!(turn.code, Some(Code::Interrupted | Code::Paused));
                return Err(End::Interrupted(turn.job.filter(|_| paused)));
            }
            match turn.code {
                // No job when nothing in them is new.
                Some(Code::Done | Code::Unfinished) => self.folder.take(&files),
                Some(Code::Paused) if turn.error.is_none() => {
                    return Err(if turn.at_ceiling {
                        End::Ceiling(turn.job)
                    } else {
                        End::Paused(turn.job)
                    });
                }
                Some(Code::NotFound) if files.iter().any(|file| !Path::new(file).exists()) => {
                    // Moved or deleted since: the others are read.
                    let there: Vec<String> = files
                        .into_iter()
                        .filter(|f| Path::new(f).exists())
                        .collect();
                    if !there.is_empty() {
                        groups.push(there);
                    }
                }
                Some(code @ (Code::Consent | Code::NotFound | Code::Paused)) => {
                    return Err(turn.failure(code));
                }
                code if turn.job.is_some() => {
                    return Err(turn.failure(code.unwrap_or(Code::Error)));
                }
                // One of them may be why (of a project kept on this computer, say): the halves
                // are tried, down to that one.
                _ if files.len() > 1 => {
                    let mut files = files;
                    files.retain(|file| !turn.not_read.contains(file));
                    let rest = files.split_off(files.len() / 2);
                    groups.extend([rest, files].into_iter().filter(|half| !half.is_empty()));
                }
                _ => {
                    // The file, or the pipeline?
                    let check = self.ask(Ask::Check).await?;
                    if check.code != Some(Code::Done) {
                        return Err(check.failure(check.code.unwrap_or(Code::Error)));
                    }
                    say_not_read(&files[0], &turn.why(), self.out);
                    self.folder.take(&files);
                    self.done.not_read += 1;
                }
            }
        }
        Ok(())
    }

    /// Asks until the data folder can be used: another command may hold it for a while. A
    /// reading's words are as good as they were when the watch started, so one refused for them
    /// waits too: `--no-keychain` cannot be asked of the open app.
    async fn ask(&mut self, ask: Ask<'_>) -> Result<Turn, End> {
        loop {
            let turn =
                self.reads.ask(&self.plan, ask).await.map_err(|e| {
                    End::Failed(Code::Error, format!("a reading cannot start: {e}"))
                })?;
            let held = match turn.code {
                Some(Code::InUse) => true,
                Some(Code::Usage) => !matches!(ask, Ask::Check),
                _ => false,
            } && turn.job.is_none();
            if !held {
                self.held = false;
                return Ok(turn);
            }
            if !std::mem::replace(&mut self.held, true) {
                let why = turn.why();
                self.out.say(
                    format!("What landed waits: {why}"),
                    json!({ "event": "waiting_for_kalamu", "message": why }),
                );
            }
            if self.interrupted(self.again).await {
                return Err(End::Interrupted(None));
            }
        }
    }

    fn count(&mut self, turn: &Turn) {
        self.done.jobs += u32::from(turn.job.is_some());
        self.done.files += turn.files;
        self.done.unfinished += u32::from(turn.unfinished);
        self.done.not_read += turn.not_read.len();
        self.done.cost_usd += turn.cost_usd;
    }

    fn stopped(&self) -> bool {
        *self.stop.borrow() > 0
    }

    /// Waits `pause`, or until Ctrl+C: true then.
    async fn interrupted(&mut self, pause: Duration) -> bool {
        if self.stopped() {
            return true;
        }
        tokio::select! {
            () = tokio::time::sleep(pause) => false,
            pressed = self.stop.changed() => match pressed {
                Ok(()) => true,
                // No Ctrl+C can be heard here: the watch ends when the system stops it.
                Err(_) => {
                    tokio::time::sleep(pause).await;
                    false
                }
            },
        }
    }

    /// Says what the watch did and why it ends, and how to go on.
    fn ended(&mut self, end: End) -> Result<Code, CliError> {
        // As the folder is now: what landed during the last reading was not looked at.
        let _ = self.folder.look(Instant::now());
        let waiting = self.folder.waiting();
        let done = &self.done;
        let mut words = vec![format!(
            "The watch has ended: {} file(s) in {} job(s), {}.",
            done.files,
            done.jobs,
            if self.plan.free {
                "nothing to pay".to_string()
            } else {
                usd(Some(done.cost_usd))
            }
        )];
        if done.unfinished > 0 {
            words.push(format!(
                "{} of these jobs did not read everything: `kalamu-cli jobs` names them, and \
                 `retry` reads again what failed.",
                done.unfinished
            ));
        }
        if done.not_read > 0 {
            words.push(format!("{} file(s) could not be read.", done.not_read));
        }
        if waiting > 0 {
            words.push(format!(
                "{waiting} new file(s) are still to be read: `watch --existing` reads them."
            ));
        }
        match &end {
            End::Ceiling(job) => {
                words.push("Its ceiling is reached.".to_string());
                if let Some(job) = job.as_deref().map(short) {
                    words.push(format!(
                        "Job {job} is paused there: `kalamu-cli resume {job} --ceiling USD` goes \
                         on with it."
                    ));
                }
            }
            End::Paused(Some(job)) | End::Interrupted(Some(job)) => {
                let job = short(job);
                words.push(format!(
                    "Job {job} is paused: `kalamu-cli resume {job}` goes on with it."
                ));
            }
            _ => {}
        }
        self.out.say(
            words.join("\n"),
            json!({
                "event": "watch_ended",
                "files": done.files,
                "jobs": done.jobs,
                "unfinished": done.unfinished,
                "not_read": done.not_read,
                "waiting": waiting,
                "cost_usd": done.cost_usd,
            }),
        );
        match end {
            End::Interrupted(_) => Ok(Code::Interrupted),
            End::Ceiling(_) | End::Paused(_) => Ok(Code::Paused),
            End::Failed(code, message) => Err(CliError::Reading { code, message }),
        }
    }
}

impl Turn {
    /// Whether it ended as it should, or in a way that going on with its job would not change.
    fn has_ended(&self) -> bool {
        !matches!(self.code, None | Some(Code::Error | Code::InUse))
    }

    fn why(&self) -> String {
        self.error
            .clone()
            .unwrap_or_else(|| "it stopped without saying why".to_string())
    }

    fn failure(&self, code: Code) -> End {
        let why = self.why();
        End::Failed(
            code,
            match &self.job {
                Some(job) => {
                    let job = short(job);
                    format!("{why} (job {job}: `kalamu-cli resume {job}` goes on with it)")
                }
                None => why,
            },
        )
    }
}

/// `files` in as many parts as commands are needed to name them.
pub(super) fn groups(files: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut long = 0;
    for file in files {
        long += file.len() + 3;
        match groups.last_mut() {
            Some(group) if long <= MOST => group.push(file),
            _ => {
                long = file.len() + 3;
                groups.push(vec![file]);
            }
        }
    }
    groups
}
