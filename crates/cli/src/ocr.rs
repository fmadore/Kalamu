//! `kalamu-cli ocr`: PAGE XML and ALTO XML files as placed extractions (#699), looked at
//! offline before importing, imported as a finished job, and paired with scans or a PDF now or
//! later through the engine, sharing the same parser and import path as the desktop app.

mod args;
mod said;

use std::path::PathBuf;

use kalamu_core::LanguageChoice;
use kalamu_engine::{OcrXmlDocumentImport, OcrXmlImport};
use serde_json::json;

use args::{ImportArgs, OcrAction};

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_source};
use crate::listed::Given;
use crate::output::{Out, short};
use crate::projects::chosen::{Place, entitle, tie, titles_need_a_project};
use crate::shell::Shell;

pub use args::OcrArgs;
pub(crate) use said::scan as scan_words;

/// Runs `kalamu-cli ocr`.
pub fn dispatch(shell: &Shell, asked: OcrArgs, out: Out) -> Result<Code, CliError> {
    match asked.action {
        OcrAction::Check { files, listed } => check(shell, &listed.with(files)?, out),
        OcrAction::Import(asked) => import(shell, asked, out),
        OcrAction::Pair {
            job,
            scans,
            source,
            none: _,
        } => pair(shell, &job, scans, source.as_deref(), out),
    }
}

fn named(files: &[PathBuf]) -> Result<Vec<String>, CliError> {
    let paths: Vec<String> = files
        .iter()
        .map(|file| crate::kept_path(file))
        .collect::<Result<_, _>>()?;
    crate::commands::all_there(&paths)?;
    if let Some(folder) = paths.iter().find(|p| std::path::Path::new(p).is_dir()) {
        return Err(CliError::Usage(format!(
            "{folder} is a folder: name the PAGE XML or ALTO XML files themselves"
        )));
    }
    Ok(paths)
}

fn check(shell: &Shell, given: &Given, out: Out) -> Result<Code, CliError> {
    let looks = shell.engine.look_at_ocr_xml(&named(&given.files)?);
    let mut code = Code::Done;
    for look in &looks {
        if !said::look(look, out) {
            code = Code::Unfinished;
        }
    }
    Ok(code)
}

fn import(shell: &Shell, asked: ImportArgs, out: Out) -> Result<Code, CliError> {
    let given = asked.listed.with(asked.files)?;
    let paths = named(&given.files)?;
    let languages = crate::choose::languages(&asked.languages)?;
    let place = asked
        .project
        .as_deref()
        .map(|project| Place::named(shell, project, asked.collection.as_deref()))
        .transpose()?;
    let explicit_scans: Vec<String> = asked
        .scans
        .iter()
        .map(|p| crate::kept_path(p))
        .collect::<Result<_, _>>()?;
    if !explicit_scans.is_empty() {
        crate::commands::all_there(&explicit_scans)?;
    }

    let looks = shell.engine.look_at_ocr_xml(&paths);
    let combine =
        asked.as_one || (!asked.separate && paths.len() > 1 && looks.iter().all(is_single_page));
    if !explicit_scans.is_empty() && !combine && paths.len() > 1 {
        return Err(CliError::Usage(
            "--scan goes with one document (pass --as-one to combine single-page XML files, \
             --scans-beside to auto-match each file, or `ocr pair` afterwards)"
                .into(),
        ));
    }

    let documents = if combine {
        let mut scan_paths = explicit_scans;
        if scan_paths.is_empty() && asked.scans_beside {
            for look in &looks {
                if let Some(scan) = &look.scan {
                    for p in &scan.paths {
                        if !scan_paths.contains(p) {
                            scan_paths.push(p.clone());
                        }
                    }
                }
            }
        }
        vec![OcrXmlDocumentImport {
            name: asked.name.clone(),
            files: looks.into_iter().map(|l| l.path).collect(),
            scan_paths,
        }]
    } else {
        looks
            .into_iter()
            .map(|look| {
                let scan_paths = if !explicit_scans.is_empty() {
                    explicit_scans.clone()
                } else if asked.scans_beside {
                    look.scan.map(|s| s.paths).unwrap_or_default()
                } else {
                    Vec::new()
                };
                OcrXmlDocumentImport {
                    name: None,
                    files: vec![look.path],
                    scan_paths,
                }
            })
            .collect()
    };

    let of_the_list = given.list.filter(|_| paths.len() > 1);
    let job = shell.engine.import_ocr_xml(OcrXmlImport {
        name: asked.name.or(of_the_list).unwrap_or_default(),
        documents,
        languages: Some(languages).filter(|l| *l != LanguageChoice::Auto),
    })?;
    said::imported(&job, out);
    if let Some(place) = &place {
        let docs = tie(shell, place, job.id, out);
        let docs = docs.into_iter().zip(&job.sources);
        entitle(shell, place.project, docs, &given.titles, out)?;
    } else {
        titles_need_a_project(&given.titles, out);
    }
    out.note(format!(
        "`kalamu-cli run --text-of {}` corrects, translates or analyses it",
        short(job.id)
    ));
    Ok(Code::Done)
}

fn is_single_page(look: &kalamu_engine::OcrXmlLook) -> bool {
    matches!(
        &look.found,
        kalamu_engine::OcrXmlFound::Parsed { preview } if preview.pages == 1
    )
}

fn pair(
    shell: &Shell,
    job: &str,
    scans: Vec<PathBuf>,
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
    let paths: Vec<PathBuf> = scans
        .iter()
        .map(|p| crate::kept_path(p).map(PathBuf::from))
        .collect::<Result<_, _>>()?;
    for p in &paths {
        if !p.exists() {
            return Err(CliError::NotFound(format!(
                "{} cannot be found",
                p.display()
            )));
        }
    }
    let slice = (!paths.is_empty()).then_some(paths.as_slice());
    let paired = shell.engine.pair_scan(job.id, source.id, slice)?;
    let human = match &paired {
        Some(scan) => format!("{}: {}", source.file_name, said::scan(scan)),
        None => format!("{}: paired with no scan", source.file_name),
    };
    out.say(
        human,
        json!({
            "event": "paired",
            "job": job.id,
            "source": source.id,
            "file": source.file_name,
            "scan": paired,
        }),
    );
    Ok(Code::Done)
}
