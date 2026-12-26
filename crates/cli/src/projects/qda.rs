//! `kalamu-cli qda` and `projects export qda`: a project for qualitative analysis software
//! (REFI-QDA, `.qdpx`, which NVivo, MAXQDA and ATLAS.ti import), as the app's *Export for QDA
//! software* and the Themes tab's *Export project (.qdpx)…* write it (`crates/shell/src/qda.rs`): one
//! analysis of a job that quotes the text, each quotation a coded passage; or a whole project,
//! its themes under the dictionary's labels, its descriptions as variables, its memos and its
//! collections and tags. From what is stored; nothing is sent. A document the file cannot hold
//! is said, with why.

use std::path::{Path, PathBuf};

use kalamu_core::qda::{QdaLeftOut, QdaLeftOutWhy, QdaProject};
use serde_json::json;

use super::files::{absolute, not_read, room};
use super::{Ctx, find};
use crate::exit::{CliError, Code};
use crate::output::{Out, short};
use crate::shell::Shell;
use kalamu_shell::qda::{self as shared, QdaNotWritten};

/// What `kalamu-cli qda` takes.
#[derive(clap::Args)]
pub struct QdaArgs {
    /// The analysis job, by its id or its first characters as `jobs` lists them.
    job: String,
    /// The file to write (.qdpx is added when it has another extension).
    file: PathBuf,
    /// The job's set-up, by label or id, when it ran several that quote.
    #[arg(long)]
    setup: Option<String>,
}

/// `file` with the `.qdpx` extension, absolute.
fn qdpx(file: &Path) -> PathBuf {
    let file = absolute(file);
    let is_qdpx = file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("qdpx"));
    if is_qdpx {
        file
    } else {
        let mut name = file.clone().into_os_string();
        name.push(".qdpx");
        PathBuf::from(name)
    }
}

/// Why a document is not in the file, after its name.
fn why(left: &QdaLeftOut) -> &'static str {
    match left.why {
        QdaLeftOutWhy::NoAnswer => "has no answer in this analysis: left out",
        QdaLeftOutWhy::NoText => "has no text yet: left out",
        QdaLeftOutWhy::Undecided => {
            "was read more than once with no reading preferred: left out (prefer one in Kalamu's \
             review)"
        }
        QdaLeftOutWhy::Changed => {
            "has changed since it was read: left out (start a new job with it to read it as it is \
             now)"
        }
        QdaLeftOutWhy::Unreadable => "can no longer be read, moved or deleted perhaps: left out",
    }
}

/// `project` written at `file`, and said, after the documents it does not hold. With none it
/// could hold, nothing is written, which is an error.
fn written(project: &QdaProject, file: &Path, out: Out) -> Result<Code, CliError> {
    let exported = shared::write(file, project).map_err(|e| match e {
        QdaNotWritten::Made(m) => CliError::Other(format!("the .qdpx file cannot be made: {m}")),
        QdaNotWritten::Room(r) => room(r),
        QdaNotWritten::File(e) => {
            CliError::Other(format!("{} cannot be written: {e}", file.display()))
        }
    })?;
    for left in &exported.left_out {
        out.say(
            format!("“{}” {}", left.name, why(left)),
            json!({ "event": "left_out", "document": left.name, "why": left.why }),
        );
    }
    if !exported.written {
        return Err(CliError::Other(
            "nothing was written: there is no document the file could hold".into(),
        ));
    }
    let passages: usize = project.documents.iter().map(|d| d.passages.len()).sum();
    out.say(
        format!(
            "wrote {} ({} document(s), {passages} coded passage(s))",
            file.display(),
            project.documents.len()
        ),
        json!({
            "event": "written",
            "file": file,
            "documents": project.documents.len(),
            "passages": passages,
        }),
    );
    Ok(Code::Done)
}

/// A job's analysis that quotes the text, written as a REFI-QDA project. A job of another task,
/// or a set-up whose fields quote nothing, is refused: the app offers no export for them.
pub fn job(shell: &Shell, asked: QdaArgs, out: Out) -> Result<Code, CliError> {
    let id = crate::jobs::find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    let quoting: Vec<&kalamu_core::Setup> = job
        .setups
        .iter()
        .filter(|s| shared::quotes(&job, s))
        .collect();
    if quoting.is_empty() {
        return Err(CliError::Usage(format!(
            "job {} is not an analysis whose fields quote the text: only such an analysis is \
             written for QDA software",
            short(id)
        )));
    }
    let setup = match (asked.setup.as_deref(), quoting.as_slice()) {
        (None, [one]) => *one,
        (asked_setup, _) => {
            let setup = crate::jobs::find_setup(&job, asked_setup)?;
            if !shared::quotes(&job, setup) {
                return Err(CliError::Usage(format!(
                    "the set-up “{}” quotes nothing: name one that does with --setup",
                    setup.label
                )));
            }
            setup
        }
    };
    let project = shared::job(&shell.engine, id, setup.id)?;
    written(&project, &qdpx(&asked.file), out)
}

/// A whole project written as a REFI-QDA project.
pub fn project(ctx: &Ctx, asked: &str, file: &Path, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, asked)?;
    let store = ctx.shell.store.clone();
    let dictionary = kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store);
    let project = shared::project(
        &ctx.projects,
        &dictionary,
        &ctx.shell.engine,
        view.project.id,
    )
    .map_err(not_read)?;
    written(&project, &qdpx(file), out)
}
