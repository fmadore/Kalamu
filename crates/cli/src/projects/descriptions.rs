//! `kalamu-cli projects <project> describe` and `references`: a document's description, or the
//! one its project's documents share, written part by part as the document's page writes it
//! (`kalamu_projects`); and many filled at once from a bibliography file, as the *References*
//! dialog fills them (`crates/shell/src/references.rs`): the file read and matched first, nothing
//! written, then the matches filled, and taken back from the record the fill kept. Nothing is
//! sent anywhere; the provenance of results already written is written again to name the
//! documents as they now stand.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use kalamu_core::{DescriptionField, SourceDescription};
use kalamu_projects::Filled;
use serde_json::json;

use super::{Ctx, find};
use crate::exit::{CliError, Code};
use crate::output::Out;
use kalamu_shell::exports::write_whole;
use kalamu_shell::projects::rewrite_provenance;
use kalamu_shell::references::{self as shared, NotFilled, ReferenceMatch, ReferencesRead};

/// What `projects describe` takes.
#[derive(clap::Args)]
pub struct DescribeArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The document, by title or file name (any case) or the first characters of its id; none
    /// with --shared.
    #[arg(required_unless_present = "shared", conflicts_with = "shared")]
    document: Option<String>,
    /// The parts every document of the project shares, which a document's own replace.
    #[arg(long)]
    shared: bool,
    /// Write a part, repeated: repository, fonds, series, file, shelfmark, creator, date, url,
    /// citation, rights, interlocutor, interlocutor_role, site, setting, interview_languages,
    /// interpreter, consent, interview_number.
    #[arg(long = "set", value_name = "PART=VALUE")]
    set: Vec<String>,
    /// Empty a part, repeated.
    #[arg(long = "clear", value_name = "PART")]
    clear: Vec<String>,
}

#[derive(Subcommand)]
pub enum ReferencesAction {
    /// Read a bibliography file (BibTeX, RIS or CSL JSON, as Zotero exports them) against the
    /// project's documents and show what filling would change; nothing is written.
    Read {
        /// The bibliography file (BibTeX, RIS or CSL JSON).
        file: PathBuf,
    },
    /// Fill the descriptions of the documents the file matches, keeping every part a document
    /// already has; the record of what was written goes to --undo-file, for `unfill`.
    Fill {
        /// The bibliography file (BibTeX, RIS or CSL JSON).
        file: PathBuf,
        /// Where to keep what was written, to take it back with `unfill`.
        #[arg(long, value_name = "FILE")]
        undo_file: PathBuf,
        /// Only this document's match, by title or file name (any case) or the first characters
        /// of its id; repeated for several. Every match that changes something otherwise.
        #[arg(long = "document", value_name = "DOCUMENT")]
        documents: Vec<String>,
    },
    /// Take back what `fill` wrote, from its record, where it is still as written.
    Unfill {
        /// The record `fill --undo-file` wrote.
        #[arg(value_name = "FILE")]
        undo_file: PathBuf,
    },
    /// Forget the reference a document was given, its description left as it is.
    Forget {
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
    },
}

/// A part named on the command line: its key, with `-` for `_` and any case.
fn part(asked: &str) -> Result<DescriptionField, CliError> {
    let wanted = asked.trim().to_lowercase().replace('-', "_");
    DescriptionField::ALL
        .into_iter()
        .find(|f| f.as_str() == wanted)
        .ok_or_else(|| {
            CliError::Usage(format!(
                "no description part “{asked}”: {}",
                DescriptionField::ALL.map(|f| f.as_str()).join(", ")
            ))
        })
}

/// `description` with the parts set and cleared.
fn changed(
    mut description: SourceDescription,
    set: &[String],
    clear: &[String],
) -> Result<SourceDescription, CliError> {
    for asked in set {
        let (name, value) = asked
            .split_once('=')
            .ok_or_else(|| CliError::Usage(format!("“{asked}”: write a part as PART=VALUE")))?;
        description.insert(part(name)?, value.to_string());
    }
    for name in clear {
        description.remove(&part(name)?);
    }
    Ok(description)
}

fn said(out: Out, whose: &str, description: &SourceDescription) {
    if description.is_empty() {
        out.note(format!("{whose}: no description"));
    }
    for (field, value) in description {
        out.note(format!("  {}: {value}", field.as_str()));
    }
}

/// A document's description, or the project's shared one, shown, or written with the parts
/// asked.
pub fn describe(ctx: &Ctx, args: DescribeArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let p = view.project.id;
    let writes = !args.set.is_empty() || !args.clear.is_empty();
    let Some(asked) = args.document.filter(|_| !args.shared) else {
        let shared = view.project.source_defaults.clone();
        let shared = if writes {
            let new = changed(shared, &args.set, &args.clear)?;
            let project = ctx
                .projects
                .set_source_defaults(p, new)
                .map_err(find::refused)?;
            rewrite_provenance(
                &ctx.shell.engine,
                &ctx.projects.sources_of(p, None).map_err(find::refused)?,
            );
            project.source_defaults
        } else {
            shared
        };
        said(out, &view.project.name, &shared);
        out.say(
            format!("shared description of “{}”", view.project.name),
            json!({ "event": "description", "project": p, "shared": true, "description": shared }),
        );
        return Ok(Code::Done);
    };
    let id = find::document(&view, &asked)?;
    let row = view
        .documents
        .iter()
        .find(|r| r.document.id == id)
        .ok_or_else(|| CliError::NotFound(format!("no document “{asked}”")))?;
    let mut description = row.document.source_description.clone();
    if writes {
        description = changed(description, &args.set, &args.clear)?;
        ctx.projects
            .describe_document(p, id, description)
            .map_err(find::refused)?;
        rewrite_provenance(
            &ctx.shell.engine,
            &ctx.projects
                .sources_of(p, Some(&[id]))
                .map_err(find::refused)?,
        );
        description = ctx
            .projects
            .view(p)
            .map_err(find::refused)?
            .documents
            .into_iter()
            .find(|r| r.document.id == id)
            .map(|r| r.document.source_description)
            .unwrap_or_default();
    }
    said(out, &row.document.title, &description);
    let key = row.document.reference.as_ref().and_then(|r| r.key.clone());
    if let Some(key) = &key {
        out.note(format!("  citation key: {key}"));
    }
    out.say(
        format!("description of “{}”", row.document.title),
        json!({ "event": "description", "document": id, "shared": false, "description": description,
                "citation_key": key }),
    );
    Ok(Code::Done)
}

fn not_filled(e: NotFilled, file: &Path) -> CliError {
    match e {
        NotFilled::File(e) => CliError::Other(format!("{} cannot be read: {e}", file.display())),
        NotFilled::Reference(e) => CliError::Usage(e.to_string()),
        NotFilled::Project(e) => find::refused(e),
    }
}

/// Runs `kalamu-cli projects references <project> <action>`.
pub fn references(
    ctx: &Ctx,
    project: &str,
    action: ReferencesAction,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, project)?;
    let p = view.project.id;
    match action {
        ReferencesAction::Read { file } => {
            let file = crate::session::resolve(&file);
            let read = shared::read(&ctx.projects, p, &file).map_err(|e| not_filled(e, &file))?;
            preview(&read, out);
            Ok(Code::Done)
        }
        ReferencesAction::Fill {
            file,
            undo_file,
            documents,
        } => {
            let file = crate::session::resolve(&file);
            let only = (!documents.is_empty())
                .then(|| find::documents(&view, &documents))
                .transpose()?;
            let read = shared::read(&ctx.projects, p, &file).map_err(|e| not_filled(e, &file))?;
            if let Some(ids) = &only {
                for id in ids {
                    if !read.matches.iter().any(|m| m.document.id == *id) {
                        return Err(CliError::NotFound(format!(
                            "no reference of the file matches the document {}: `references \
                             read` shows what does",
                            crate::output::short(id)
                        )));
                    }
                }
            }
            let fills = shared::fills(&read.matches, only.as_deref());
            let (filled, sources) =
                shared::fill(&ctx.projects, p, &fills).map_err(find::refused)?;
            // The record first: what was written can always be taken back.
            let record = serde_json::to_string_pretty(&filled)
                .map_err(|e| CliError::Other(format!("the record cannot be written: {e}")))?;
            let undo_file = crate::session::resolve(&undo_file);
            let kept = write_whole(&undo_file, record.as_bytes());
            rewrite_provenance(&ctx.shell.engine, &sources);
            kept.map_err(|e| {
                CliError::Other(format!(
                    "{} description(s) filled, but their record cannot be written to {}: {e}",
                    filled.len(),
                    undo_file.display()
                ))
            })?;
            out.say(
                format!(
                    "{} description(s) filled; `references unfill {}` takes them back",
                    filled.len(),
                    undo_file.display()
                ),
                json!({ "event": "filled", "documents": filled.len(), "undo_file": undo_file, "filled": filled }),
            );
            Ok(Code::Done)
        }
        ReferencesAction::Unfill { undo_file } => {
            let undo_file = crate::session::resolve(&undo_file);
            let text = std::fs::read_to_string(&undo_file).map_err(|e| {
                CliError::Other(format!("{} cannot be read: {e}", undo_file.display()))
            })?;
            let filled: Vec<Filled> = serde_json::from_str(&text).map_err(|e| {
                CliError::Usage(format!(
                    "{} is not the record a fill kept: {e}",
                    undo_file.display()
                ))
            })?;
            let (changed, sources) =
                shared::unfill(&ctx.projects, p, &filled).map_err(find::refused)?;
            rewrite_provenance(&ctx.shell.engine, &sources);
            out.say(
                format!("{changed} description(s) put back as they were"),
                json!({ "event": "unfilled", "documents": changed }),
            );
            Ok(Code::Done)
        }
        ReferencesAction::Forget { document } => {
            let id = find::document(&view, &document)?;
            let (had, sources) = shared::forget(&ctx.projects, p, id).map_err(find::refused)?;
            rewrite_provenance(&ctx.shell.engine, &sources);
            out.say(
                if had {
                    "Reference forgotten; the description is as it was"
                } else {
                    "This document has no reference"
                },
                json!({ "event": "reference_forgotten", "document": id, "had": had }),
            );
            Ok(Code::Done)
        }
    }
}

/// A reference named as the dialog names it: its title, then its creator and year.
fn reference_words(r: &kalamu_references::ReferenceBrief) -> String {
    let by: Vec<&str> = [r.creator.as_deref(), r.year.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    let title = r.title.as_deref().unwrap_or("Untitled reference");
    if by.is_empty() {
        title.to_string()
    } else {
        format!("{title} — {}", by.join(", "))
    }
}

/// What a match would fill, part by part, the parts kept said.
fn match_lines(m: &ReferenceMatch, out: Out) {
    if let Some(title) = &m.plan.title {
        out.note(format!("    title: “{}” → “{}”", title.before, title.after));
    }
    if m.plan.reference {
        out.note("    reference: kept whole".to_string());
    }
    for part in &m.plan.parts {
        match &part.held {
            Some(held) => out.note(format!(
                "    {}: kept yours (“{held}”)",
                part.field.as_str()
            )),
            None => out.note(format!("    {}: {}", part.field.as_str(), part.value)),
        }
    }
}

/// The preview: the matches, then what was left on either side and what could not be read.
fn preview(read: &ReferencesRead, out: Out) {
    for m in &read.matches {
        let by = match m.by {
            kalamu_references::MatchedBy::FileName => "same file name",
            kalamu_references::MatchedBy::Title => "same title",
        };
        out.say(
            format!(
                "{} ← {} ({by}): {}",
                m.document.title,
                reference_words(&m.reference),
                if m.fillable() {
                    format!("{} change(s)", m.plan.changes)
                } else {
                    "nothing to fill".into()
                }
            ),
            json!({ "event": "match", "match": m, "fillable": m.fillable() }),
        );
        match_lines(m, out);
    }
    for s in &read.several {
        out.say(
            format!(
                "{} fits {} references: describe it on its own",
                s.document.title,
                s.references.len()
            ),
            json!({ "event": "several", "several": s }),
        );
    }
    for d in &read.documents_alone {
        out.say(
            format!("{}: no reference", d.title),
            json!({ "event": "document_alone", "document": d }),
        );
    }
    for r in &read.references_alone {
        out.say(
            format!("{}: no document", reference_words(r)),
            json!({ "event": "reference_alone", "reference": r }),
        );
    }
    for s in &read.set_aside {
        out.say(
            format!(
                "entry {}{}{} could not be read",
                s.place,
                s.line.map(|l| format!(", line {l}")).unwrap_or_default(),
                s.key
                    .as_deref()
                    .map(|k| format!(" ({k})"))
                    .unwrap_or_default()
            ),
            json!({ "event": "set_aside", "entry": s }),
        );
    }
    let fillable = read.matches.iter().filter(|m| m.fillable()).count();
    out.say(
        format!(
            "{} reference(s), {} match a document, {fillable} would change it. Nothing written.",
            read.references,
            read.matches.len()
        ),
        json!({
            "event": "references",
            "format": read.format,
            "references": read.references,
            "matches": read.matches.len(),
            "fillable": fillable,
        }),
    );
}
