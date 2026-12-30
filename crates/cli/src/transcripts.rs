//! `kalamu-cli transcripts`: SubRip and WebVTT files as timed transcripts (#674), looked at
//! before they are imported, imported as a finished job, and paired with the recording they were
//! made of, through the engine as the app's *Import a transcript* does
//! ([`Engine::look_at_captions`](kalamu_engine::Engine::look_at_captions),
//! [`import_captions`](kalamu_engine::Engine::import_captions),
//! [`pair_recording`](kalamu_engine::Engine::pair_recording)). No model is asked anything and
//! nothing is sent; what is asked of a transcript afterwards is a job like any other
//! (`run --text-of`).

mod args;
mod said;

use std::path::PathBuf;

use kalamu_core::LanguageChoice;
use kalamu_engine::{CaptionsFile, CaptionsFound, CaptionsImport, CaptionsLook};
use serde_json::json;

use args::{ImportArgs, TranscriptsAction};

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_source};
use crate::listed::Given;
use crate::output::{Out, short};
use crate::projects::chosen::{Place, entitle, tie, titles_need_a_project};
use crate::shell::Shell;

pub use args::TranscriptsArgs;
pub(crate) use said::recording as recording_words;

/// Runs `kalamu-cli transcripts`.
pub fn dispatch(shell: &Shell, asked: TranscriptsArgs, out: Out) -> Result<Code, CliError> {
    match asked.action {
        TranscriptsAction::Check { files, listed } => check(shell, &listed.with(files)?, out),
        TranscriptsAction::Import(asked) => import(shell, asked, out),
        TranscriptsAction::Pair {
            job,
            recording,
            source,
            none: _,
        } => pair(shell, &job, recording, source.as_deref(), out),
    }
}

/// The files named, as Kalamu keeps a path; a folder is refused, since each file is imported for
/// what its researcher says of it.
fn named(files: &[PathBuf]) -> Result<Vec<String>, CliError> {
    let paths = files.iter().map(|file| crate::kept_path(file));
    let paths: Vec<String> = paths.collect::<Result<_, _>>()?;
    crate::commands::all_there(&paths)?;
    if let Some(folder) = paths.iter().find(|p| std::path::Path::new(p).is_dir()) {
        return Err(CliError::Usage(format!(
            "{folder} is a folder: name the .srt and .vtt files themselves"
        )));
    }
    Ok(paths)
}

/// What each file holds, or where it cannot be read.
fn check(shell: &Shell, given: &Given, out: Out) -> Result<Code, CliError> {
    let looks = shell.engine.look_at_captions(&named(&given.files)?);
    let mut code = Code::Done;
    for look in &looks {
        if !said::look(look, out) {
            code = Code::Unfinished;
        }
    }
    Ok(code)
}

/// The files imported as one job, and tied to the project named.
fn import(shell: &Shell, asked: ImportArgs, out: Out) -> Result<Code, CliError> {
    let given = asked.listed.with(asked.files)?;
    let paths = named(&given.files)?;
    if asked.recording.is_some() && paths.len() > 1 {
        return Err(CliError::Usage(
            "--recording goes with one subtitle file: --recordings-beside pairs each with the \
             recording that lies beside it, and `transcripts pair` pairs them one by one"
                .into(),
        ));
    }
    let languages = crate::choose::languages(&asked.languages)?;
    let place = asked.project.as_deref();
    let place = place.map(|project| Place::named(shell, project, asked.collection.as_deref()));
    let place = place.transpose()?;
    let recording = asked.recording.as_deref().map(crate::kept_path);
    let recording = recording.transpose()?;
    let looks = shell.engine.look_at_captions(&paths);
    let files = looks.into_iter().map(|look| {
        let recording = match asked.recordings_beside {
            true => look.recording.as_ref().map(|r| r.path.clone()),
            false => recording.clone(),
        };
        CaptionsFile {
            speakers: match (asked.no_speakers, asked.speakers.as_slice()) {
                (true, _) => Vec::new(),
                (false, []) => names_found(&look),
                (false, named) => named.to_vec(),
            },
            path: look.path,
            recording,
        }
    });
    let of_the_list = given.list.filter(|_| paths.len() > 1);
    let job = shell.engine.import_captions(CaptionsImport {
        name: asked.name.or(of_the_list).unwrap_or_default(),
        files: files.collect(),
        languages: Some(languages).filter(|l| *l != LanguageChoice::Auto),
    })?;
    said::imported(&job, out);
    if let Some(place) = &place {
        let documents = tie(shell, place, job.id, out);
        let documents = documents.into_iter().zip(&job.sources);
        entitle(shell, place.project, documents, &given.titles, out)?;
    } else {
        titles_need_a_project(&given.titles, out);
    }
    out.note(format!(
        "`kalamu-cli run --text-of {}` translates or analyses it",
        short(job.id)
    ));
    Ok(Code::Done)
}

/// The names a file writes among its words that look like speakers'.
fn names_found(look: &CaptionsLook) -> Vec<String> {
    match &look.found {
        CaptionsFound::Subtitles { preview } => {
            preview.names.iter().map(|n| n.name.clone()).collect()
        }
        _ => Vec::new(),
    }
}

/// The recording put with a transcript, or taken away.
fn pair(
    shell: &Shell,
    job: &str,
    recording: Option<PathBuf>,
    source: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let job = shell.engine.job(find_job(&shell.engine, job)?)?;
    let source = match (source, job.sources.as_slice()) {
        (Some(name), _) => find_source(&job, name)?,
        (None, [only]) => only,
        (None, _) => {
            return Err(CliError::Usage(format!(
                "job {} has several files: name one with --source",
                short(job.id)
            )));
        }
    };
    let path = recording.as_deref().map(crate::kept_path).transpose()?;
    let path = path.as_deref().map(std::path::Path::new);
    if let Some(path) = path.filter(|p| !p.exists()) {
        return Err(CliError::NotFound(format!(
            "{} cannot be found",
            path.display()
        )));
    }
    let paired = shell.engine.pair_recording(job.id, source.id, path)?;
    let human = match &paired {
        Some(recording) => format!("{}: {}", source.file_name, said::recording(recording)),
        None => format!("{}: paired with no recording", source.file_name),
    };
    out.say(
        human,
        json!({
            "event": "paired",
            "job": job.id,
            "source": source.id,
            "file": source.file_name,
            "recording": paired,
        }),
    );
    Ok(Code::Done)
}
