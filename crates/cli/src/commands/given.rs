//! `run --only-new`: the files a saved pipeline has been given already left out and said
//! ([`Engine::already_given`], #589), so that a folder can be read again for what is new in it.

use std::collections::BTreeMap;
use std::path::Path;

use kalamu_core::{JobId, JobStatus};
use kalamu_engine::Engine;
use kalamu_prompts::Pipeline;
use serde_json::json;

use crate::exit::CliError;
use crate::jobs::status_words;
use crate::output::{Out, short};

/// Those of `paths` (files, and links to videos) new to `pipeline`; for the others, why they
/// are left out: each with `--json`; for a person, the first of a few and the count of many,
/// then the jobs that have them and did not finish, with the command that goes on with each.
pub(crate) fn only_new(
    engine: &Engine,
    pipeline: &Pipeline,
    paths: Vec<String>,
    out: Out,
) -> Result<Vec<String>, CliError> {
    let given = engine.already_given(pipeline, &paths)?;
    let mut new = Vec::new();
    let mut left = Vec::new();
    for (path, given) in paths.into_iter().zip(given) {
        match given {
            None => new.push(path),
            Some(given) => left.push((path, given)),
        }
    }
    // Said file by file while they are few enough to read.
    let each = left.len() <= FEW;
    if !each {
        let results = left.iter().filter(|(_, g)| g.written_from.is_some());
        let results = results.count();
        let read = left.len() - results;
        if read > 0 {
            out.note(format!(
                "{read} file(s) left out: a job of “{}” has them already",
                pipeline.name
            ));
        }
        if results > 0 {
            out.note(format!(
                "{results} file(s) left out: Kalamu wrote them from files “{}” has read",
                pipeline.name
            ));
        }
    }
    let mut unfinished: BTreeMap<JobId, JobStatus> = BTreeMap::new();
    for (path, given) in &left {
        let file = file_name(path);
        let (words, event) = match &given.written_from {
            Some(from) => (
                format!("{file}: left out, Kalamu wrote it from {from}"),
                own_result(path, from),
            ),
            None => (
                format!("{file}: left out, job {} has it already", short(given.job)),
                json!({
                    "event": "already_in_job",
                    "file": file,
                    "path": path,
                    "job": given.job,
                    "status": given.status,
                }),
            ),
        };
        if each {
            out.say(words, event);
        } else if out.json {
            out.say("", event);
        }
        if given.status != JobStatus::Completed && given.written_from.is_none() {
            unfinished.insert(given.job, given.status);
        }
    }
    for (job, status) in unfinished {
        if let Some(command) = goes_on(status) {
            let id = short(job);
            out.note(format!(
                "Job {id} is {}: `kalamu-cli {command} {id}` goes on with it",
                status_words(status, None)
            ));
        }
    }
    Ok(new)
}

/// How many files left out are still said one by one to a person.
const FEW: usize = 5;

/// The command that goes on with a job that ended so; none for one that runs, or is done.
fn goes_on(status: JobStatus) -> Option<&'static str> {
    match status {
        JobStatus::Completed | JobStatus::Running => None,
        JobStatus::CompletedWithErrors => Some("retry"),
        JobStatus::Pending | JobStatus::Paused | JobStatus::Interrupted | JobStatus::Cancelled => {
            Some("resume")
        }
    }
}

/// The line for a file left out as Kalamu wrote it itself.
pub(crate) fn own_result(path: &str, from: &str) -> serde_json::Value {
    json!({
        "event": "own_result",
        "file": file_name(path),
        "path": path,
        "written_from": from,
    })
}

pub(crate) fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}
