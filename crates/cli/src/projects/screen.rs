//! `kalamu-cli projects screen`: *Which of these speak of my question?* on a project's
//! documents, as the app's dialog asks it. Each document is read in the text the app freezes
//! for it (`crates/shell/src/starts.rs`'s `document_sources`): one with no text yet, or read more than
//! once with no reading preferred, is left out and said; the job itself is made, refused and
//! started by `crate::starts`, and tied to the project.

use clap::Args;
use serde_json::json;

use super::{Ctx, find, search::wait};
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::starts::Go;
use kalamu_shell::projects::NotRead;

/// What `projects screen` takes.
#[derive(Args)]
pub struct ScreenArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The documents to screen, by title or file name (any case) or the first characters of
    /// their ids; every document of the project otherwise.
    #[arg(value_name = "DOCUMENT")]
    documents: Vec<String>,
    /// What you are looking for: each document is answered relevant, not relevant or unsure,
    /// with the passages that show it.
    #[arg(long)]
    question: String,
    #[command(flatten)]
    go: Go,
}

/// Runs `kalamu-cli projects screen`.
pub fn screen(ctx: &Ctx, asked: ScreenArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &asked.project)?;
    let documents = if asked.documents.is_empty() {
        view.documents.iter().map(|d| d.document.id).collect()
    } else {
        find::documents(&view, &asked.documents)?
    };
    let found = kalamu_shell::starts::document_sources(
        &ctx.projects,
        &ctx.shell.engine,
        view.project.id,
        &documents,
    )
    .map_err(|e| match e {
        NotRead::Project(e) => find::refused(e),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => CliError::Other(e.to_string()),
    })?;
    for title in &found.no_text {
        out.say(
            format!("“{title}” has no text yet: left out"),
            json!({ "event": "left_out", "document": title, "why": "no_text" }),
        );
    }
    for title in &found.undecided {
        out.say(
            format!(
                "“{title}” was read more than once with no reading preferred: left out (prefer \
                 one in Kalamu's review)"
            ),
            json!({ "event": "left_out", "document": title, "why": "undecided" }),
        );
    }
    if found.sources.is_empty() {
        return Err(CliError::Usage(
            "none of these documents has a text to screen".into(),
        ));
    }
    wait(crate::starts::screening(
        ctx.shell,
        found.sources,
        &asked.question,
        asked.go,
        view.project.id,
        out,
    ))
}
