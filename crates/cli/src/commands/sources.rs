//! What a job reads: files, folders and YouTube links read as New job reads them, or a finished
//! job's text frozen.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use kalamu_core::youtube::video_id;
use kalamu_core::{InputKind, InputWarning, SourceFile, Task, WarningKind};
use kalamu_engine::{Engine, EngineError};
use kalamu_prompts::Pipeline;
use serde_json::json;

use super::given::{file_name, only_new};
use super::run::RunAsked;
use super::{Prepared, TextOf, UnitsOf};
use crate::exit::CliError;
use crate::jobs::{find_job, find_setup, find_source};
use crate::output::{Out, short};
use crate::shell::Shell;

/// A YouTube link named among the files (`https://…`), read as New job reads a pasted link: the
/// video is not fetched, and its title is not asked of YouTube (#476).
fn youtube_link(file: &Path) -> Option<&str> {
    file.to_str()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
}

/// A finished job's corrected text frozen as the app's *Use this text* freezes it
/// ([`Engine::snapshot_sources`]), for a new job to read.
pub(crate) fn frozen(shell: &Shell, of: &TextOf, out: Out) -> Result<Vec<SourceFile>, CliError> {
    let id = find_job(&shell.engine, &of.job)?;
    let job = shell.engine.job(id)?;
    let setup = find_setup(&job, of.setup.as_deref())?;
    let only = of
        .source
        .as_deref()
        .map(|s| find_source(&job, s).map(|s| s.id))
        .transpose()?;
    let sources = shell.engine.snapshot_sources(id, setup.id, only)?;
    if sources.is_empty() {
        return Err(CliError::Usage(format!(
            "job {} has no text read yet to freeze",
            short(id)
        )));
    }
    for source in &sources {
        out.say(
            format!(
                "{}: the text of job {} as corrected, frozen",
                source.file_name,
                short(id)
            ),
            json!({
                "event": "frozen",
                "file": source.file_name,
                "path": source.path,
                "from_job": id,
                "setup": setup.label,
            }),
        );
    }
    Ok(sources)
}

/// A table of contents' analytic units frozen as PDFs ([`Engine::unit_sources`]), as *Items ›
/// Extract the text / Analyse* freezes them (#345), their double pages split if asked.
pub(crate) fn frozen_units(
    shell: &Shell,
    of: &UnitsOf,
    pages: &mut Prepared<'_>,
    out: Out,
) -> Result<Vec<SourceFile>, CliError> {
    let id = find_job(&shell.engine, &of.job)?;
    let job = shell.engine.job(id)?;
    let setup = find_setup(&job, of.setup.as_deref())?;
    let source = match (of.source.as_deref(), job.sources.as_slice()) {
        (Some(name), _) => find_source(&job, name)?,
        (None, [only]) => only,
        (None, _) => {
            return Err(CliError::Usage(format!(
                "job {} read several files: name one with --source",
                short(id)
            )));
        }
    };
    let view = shell.engine.units_view(id, setup.id, source.id)?;
    let typed = |action| crate::units::typed(&job, setup.id, source.id, action);
    if view.units.is_empty() {
        let how = if view.entries > 0 {
            format!("no items yet: run `{}` first", typed("seed"))
        } else {
            "no items, and no entries to make them from: its pages are not combined yet".into()
        };
        return Err(CliError::Usage(format!("job {} has {how}", short(id))));
    }
    let ids = crate::units::chosen(&view, &of.units, &typed(""))?;
    let mut sources = shell.engine.unit_sources(&ids)?;
    for source in &mut sources {
        pages.pages(source, Vec::new())?;
        out.say(
            format!("{}: item of job {}, frozen", source.file_name, short(id)),
            json!({
                "event": "frozen",
                "file": source.file_name,
                "path": source.path,
                "from_job": id,
                "setup": setup.label,
            }),
        );
    }
    Ok(sources)
}

/// The files read as New job reads them, folders walked as it walks a folder dropped on it
/// ([`kalamu_media::expand`]), and YouTube links as its *Read a YouTube video* does, the videos
/// first; one that cannot be found or read stops the command before any job is made. What a
/// folder or a file gave the pipeline's task nothing to read is set aside and said, as New job
/// sets it aside; each file's `pages` are prepared as asked, and its warnings (a page too small,
/// a recording too quiet) said.
pub(crate) fn inspect(
    engine: &Engine,
    files: &[PathBuf],
    task: Task,
    pages: &mut Prepared<'_>,
    out: Out,
) -> Result<Vec<SourceFile>, CliError> {
    let found = found(files, task, out)?;
    if found.is_empty() {
        return Err(CliError::Usage(format!(
            "nothing named holds a file a {} job reads",
            task.as_str()
        )));
    }
    let mut sources = Vec::new();
    for (path, read) in read(engine, &found, pages, out) {
        sources.push(read.map_err(|e| CliError::Other(format!("{path} cannot be read: {e}")))?);
    }
    pages.sides(&sources, out);
    Ok(sources)
}

/// The images among `sources` made one document, named and its leaves labelled as `asked`, its
/// pages prepared as theirs were.
pub(super) fn one_document(
    engine: &Engine,
    sources: Vec<SourceFile>,
    task: Task,
    asked: &RunAsked,
    pages: &Prepared<'_>,
) -> Result<Vec<SourceFile>, CliError> {
    let name = asked.document_name.as_deref();
    let first_label = asked.first_label.as_deref();
    let mut grouped = engine.group_image_sources(sources, task, name, first_label)?;
    for source in &mut grouped {
        pages.grouped(source)?;
    }
    Ok(grouped)
}

/// Those of the files `pipeline` has not been given yet ([`only_new`]), as [`inspect`] reads
/// them: none when there is nothing new, a folder where nothing landed yet included. One that
/// cannot be read is said and left out, and counted: it must not keep the others of a folder
/// from being read, today and every time the folder is.
pub(crate) fn inspect_new(
    engine: &Engine,
    pipeline: &Pipeline,
    files: &[PathBuf],
    pages: &mut Prepared<'_>,
    out: Out,
) -> Result<(Vec<SourceFile>, usize), CliError> {
    let found = found(files, pipeline.task, out)?;
    let new = only_new(engine, pipeline, found, out)?;
    let (mut sources, mut not_read) = (Vec::new(), 0);
    for (path, read) in read(engine, &new, pages, out) {
        match read {
            Ok(source) => sources.push(source),
            Err(e) => {
                not_read += 1;
                say_not_read(path, &e.to_string(), out);
            }
        }
    }
    pages.sides(&sources, out);
    Ok((sources, not_read))
}

/// A new file that no job was given, and why.
pub(crate) fn say_not_read(path: &str, why: &str, out: Out) {
    let file = file_name(path);
    out.say(
        format!("{file}: not read, {why}"),
        json!({ "event": "not_read", "file": file, "path": path, "message": why }),
    );
}

/// Whether a file met in a folder has a name that is not UTF-8: it comes with its bytes replaced,
/// and no file has the name it is given.
pub(crate) fn lost_its_name(path: &str) -> bool {
    path.contains(char::REPLACEMENT_CHARACTER) && !Path::new(path).exists()
}

/// What was named, as the paths of the files a `task` job reads and the videos' links, these
/// first; what gave it nothing is set aside and said.
fn found(files: &[PathBuf], task: Task, out: Out) -> Result<Vec<String>, CliError> {
    if files.is_empty() {
        return Err(CliError::Usage("name at least one file to read".into()));
    }
    let (links, files): (Vec<&PathBuf>, Vec<&PathBuf>) =
        files.iter().partition(|f| youtube_link(f).is_some());
    // A video is read once, whatever the forms its link is given in.
    let mut seen = HashSet::new();
    let mut found: Vec<String> = links
        .iter()
        .filter_map(|link| youtube_link(link))
        .filter(|link| seen.insert(video_id(link).unwrap_or_else(|| (*link).to_string())))
        .map(str::to_string)
        .collect();
    // Resolve relative paths to absolute before storing in SQLite so `resume` from another
    // working directory, `BesideSources`, and the desktop app always find the files.
    let named = files.into_iter().map(|path| crate::kept_path(path));
    let named: Vec<String> = named.collect::<Result<_, _>>()?;
    all_there(&named)?;
    let given: HashSet<String> = named.iter().cloned().collect();
    let expanded = kalamu_media::expand(named, Some(task));
    if let Some(path) = expanded.paths.iter().find(|p| lost_its_name(p)) {
        return Err(CliError::Usage(crate::name_not_utf8(path)));
    }
    for refused in &expanded.refused {
        set_aside(refused, task, out);
    }
    // Those met in a folder are what they were beside: a recording's own subtitles, most often.
    for path in expanded.captions.iter().filter(|p| given.contains(*p)) {
        say_subtitles(path, out);
    }
    for path in expanded.ocr_xml.iter().filter(|p| given.contains(*p)) {
        say_ocr_xml(path, out);
    }
    found.extend(expanded.paths);
    Ok(found)
}

/// Refuses files named that are not there, all of them at once: a list may name hundreds.
pub(crate) fn all_there(named: &[String]) -> Result<(), CliError> {
    /// How many are named.
    const NAMED: usize = 10;
    let gone: Vec<&str> = named
        .iter()
        .map(String::as_str)
        .filter(|path| !Path::new(path).exists())
        .collect();
    match gone.as_slice() {
        [] => Ok(()),
        [one] => Err(CliError::NotFound(format!("{one} cannot be found"))),
        many => {
            let named = many[..many.len().min(NAMED)].join("\n  ");
            let more = match many.len().saturating_sub(NAMED) {
                0 => String::new(),
                n => format!("\n  and {n} more"),
            };
            Err(CliError::NotFound(format!(
                "{} files cannot be found:\n  {named}{more}",
                many.len()
            )))
        }
    }
}

/// Each file or link [`found`] gave, links first, with what New job reads of it, its `pages`
/// prepared as asked; what is worth a warning said.
fn read<'a>(
    engine: &Engine,
    found: &'a [String],
    pages: &mut Prepared<'_>,
    out: Out,
) -> Vec<(&'a str, Result<SourceFile, EngineError>)> {
    let (links, paths): (Vec<&String>, Vec<&String>) = found
        .iter()
        .partition(|f| youtube_link(Path::new(f)).is_some());
    let videos = engine.inspect_links(&links);
    let files = engine.inspect(&paths).into_iter().map(|inspected| {
        let (mut source, warnings) = inspected?;
        for warning in &pages.pages(&mut source, warnings)? {
            say_warning(&source.file_name, warning, out);
        }
        Ok(source)
    });
    links
        .iter()
        .chain(&paths)
        .map(|named| named.as_str())
        .zip(videos.into_iter().chain(files))
        .collect()
}

/// One warning about a file. The interface words each in the researcher's language; here, its
/// kind, and the first of the pages it is about or what was not read.
pub(crate) fn say_warning(file: &str, warning: &InputWarning, out: Out) {
    let value = serde_json::to_value(&warning.kind).unwrap_or_default();
    let kind = value["kind"]
        .as_str()
        .unwrap_or("warning")
        .replace('_', " ");
    let pages: Vec<String> = value["pages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(ToString::to_string)
        .collect();
    let about = match (&warning.kind, pages.as_slice()) {
        (WarningKind::OnlyWords { pictures, comments }, _) => {
            let not_read: Vec<String> = [(pictures, "picture"), (comments, "comment")]
                .into_iter()
                .filter(|(count, _)| **count > 0)
                .map(|(count, what)| format!("{count} {what}(s)"))
                .collect();
            format!(" ({} not read)", not_read.join(" and "))
        }
        (_, []) => String::new(),
        (_, [one]) => format!(" (page {one})"),
        (_, some) if some.len() <= 6 => format!(" (pages {})", some.join(", ")),
        (_, many) => format!(" (pages {}…)", many[..6].join(", ")),
    };
    out.say(
        format!("{file}: warning, {kind}{about}"),
        json!({ "event": "warning", "file": file, "warning": warning }),
    );
}

/// A subtitle file named where files to read are: it is imported, not read.
pub(crate) fn say_subtitles(path: &str, out: Out) {
    let file = file_name(path);
    out.say(
        format!("{file}: set aside, a subtitle file: `kalamu-cli transcripts import` imports it"),
        json!({
            "event": "set_aside",
            "path": path,
            "file": file,
            "folder": false,
            "kind": InputKind::Captions,
        }),
    );
}

/// A PAGE/ALTO XML file named where files to read are: it is imported, not read.
pub(crate) fn say_ocr_xml(path: &str, out: Out) {
    let file = file_name(path);
    out.say(
        format!("{file}: set aside, an XML extraction: `kalamu-cli ocr import` imports it"),
        json!({
            "event": "set_aside",
            "path": path,
            "file": file,
            "folder": false,
            "kind": InputKind::OcrXml,
        }),
    );
}

/// A file or folder named that gave the task nothing to read, said as New job sets it aside:
/// a file of a kind another task reads, a file Kalamu does not read, or a folder with nothing
/// the task reads inside.
fn set_aside(refused: &kalamu_media::Refused, task: Task, out: Out) {
    let kind = refused
        .kind
        .and_then(|k| serde_json::to_value(k).ok())
        .and_then(|v| v.as_str().map(str::to_string));
    let why = match (&kind, refused.folder) {
        (_, true) => format!("nothing inside that a {} job reads", task.as_str()),
        (Some(kind), false) => {
            format!("a {kind} file, which a {} job does not read", task.as_str())
        }
        (None, false) => "a kind of file Kalamu does not read".to_string(),
    };
    out.say(
        format!("{}: set aside, {why}", refused.file_name),
        json!({
            "event": "set_aside",
            "path": refused.path,
            "file": refused.file_name,
            "folder": refused.folder,
            "kind": kind,
        }),
    );
}
