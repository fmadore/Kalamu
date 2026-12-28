//! `kalamu-cli references`: the works a job's publications cite (#664), as its review lists
//! them: each with the words printed, the pages they are on and what there is to check;
//! corrected through the engine's one way to (`Engine::edit_reference`), and written as one file
//! for a reference manager with the table that says where each was read
//! (`kalamu_shell::bibliographies`). A reference is named by its citation key, which is its own
//! in the whole job. Nothing is sent, and nothing looked up.

mod args;
mod said;

use std::path::Path;

use kalamu_core::bibliography::{self, ReferenceAt, ReferenceEdit, ReferenceEditError};
use kalamu_core::bibliography::{DocumentReferences, ReferencePart, ReferenceRow};
use kalamu_core::records::columns;
use kalamu_core::{AnalysisSchema, CitedReference, Field, FieldKind, Job, SetupId, SourceId};
use kalamu_engine::EngineError;
use kalamu_shell::bibliographies as shared;

use args::ReferencesAction;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup, find_source};
use crate::output::{Out, short};
use crate::shell::Shell;

pub use args::ReferencesArgs;

/// The references a command works on: those a job read under one set-up, in all of its files or
/// in one.
struct Read<'a> {
    shell: &'a Shell,
    job: Job,
    setup: SetupId,
    schema: AnalysisSchema,
    only: Option<SourceId>,
}

/// A change to make, and where.
type Change = (SourceId, ReferenceAt, ReferenceEdit);

/// Runs `kalamu-cli references`.
pub fn dispatch(shell: &Shell, asked: ReferencesArgs, out: Out) -> Result<Code, CliError> {
    let job = shell.engine.job(find_job(&shell.engine, &asked.job)?)?;
    let setup = find_setup(&job, asked.setup.as_deref())?;
    let schema = setup.prompt.schema.clone();
    let schema = schema.filter(bibliography::is_bibliography);
    let only = asked.source.as_deref().map(|s| find_source(&job, s));
    let read = Read {
        shell,
        setup: setup.id,
        schema: schema.ok_or_else(|| refused(NO_BIBLIOGRAPHY))?,
        only: only.transpose()?.map(|source| source.id),
        job,
    };
    let documents = read.documents()?;
    let Some(action) = asked.action else {
        let shown =
            |r: &CitedReference| (!asked.to_check || r.to_check) && (!asked.left_out || r.left_out);
        said::list(&read, &documents, shown, out);
        return Ok(Code::Done);
    };
    if asked.to_check || asked.left_out {
        return Err(CliError::Usage(
            "--to-check and --left-out say which references to list, not which to change".into(),
        ));
    }
    if let ReferencesAction::Export { file } = &action {
        return export(&read, &documents, file, out);
    }
    let done = match &action {
        ReferencesAction::Join { .. } => "joined to the one before",
        _ => "taken out",
    };
    let changes = read.changes(&documents, action)?;
    for (source, at, change) in &changes {
        let engine = &shell.engine;
        engine
            .edit_reference(read.job.id, read.setup, *source, *at, change)
            .map_err(refused)?;
    }
    said::changed(&read, &documents, &read.documents()?, done, out);
    Ok(Code::Done)
}

const NO_BIBLIOGRAPHY: EngineError = EngineError::Reference(ReferenceEditError::NotABibliography);

/// A refusal of the engine's that what was typed caused, said as a usage error.
fn refused(e: EngineError) -> CliError {
    match e {
        EngineError::Reference(ReferenceEditError::NotABibliography) => CliError::Usage(
            "this job read no bibliography: `run --prompt references` reads the works a \
             publication cites"
                .into(),
        ),
        EngineError::Reference(e) => CliError::Usage(e.to_string()),
        e => e.into(),
    }
}

/// Every document's references in one file, by its ending, with the table beside it.
fn export(
    read: &Read<'_>,
    documents: &[DocumentReferences],
    file: &Path,
    out: Out,
) -> Result<Code, CliError> {
    let format = shared::format_of(file).ok_or_else(|| {
        CliError::Usage(format!(
            "{}: its ending says the format: .bib (BibTeX), .ris (RIS), .json (CSL JSON) or .xlsx",
            file.display()
        ))
    })?;
    let file = crate::session::resolve(file);
    let ledger = &read.shell.exports;
    let written = shared::write(&file, format, documents, &read.schema, ledger);
    said::written(read, &file, written, out)?;
    Ok(Code::Done)
}

impl Read<'_> {
    fn documents(&self) -> Result<Vec<DocumentReferences>, CliError> {
        shared::read(&self.shell.engine, &self.job, self.setup, self.only).map_err(refused)
    }

    /// The command that lists them, as it is typed.
    fn lists(&self) -> String {
        format!("kalamu-cli references {}", short(self.job.id))
    }

    /// The reference with this key, whatever its case, and the document it is in.
    fn find<'d>(
        &self,
        documents: &'d [DocumentReferences],
        key: &str,
    ) -> Result<(SourceId, &'d CitedReference), CliError> {
        let key = key.trim();
        let mut all = documents
            .iter()
            .flat_map(|d| d.references.iter().map(|r| (d.source.id, r)));
        let named = |(_, r): &(SourceId, &CitedReference)| r.key == key;
        let alike = |(_, r): &(SourceId, &CitedReference)| r.key.eq_ignore_ascii_case(key);
        let found = all.clone().find(named).or_else(|| all.find(alike));
        found.ok_or_else(|| {
            CliError::NotFound(format!(
                "no reference “{key}”: `{}` lists them by their keys",
                self.lists()
            ))
        })
    }

    /// What an action changes, every reference and every part it names found before any is
    /// changed.
    fn changes(
        &self,
        documents: &[DocumentReferences],
        action: ReferencesAction,
    ) -> Result<Vec<Change>, CliError> {
        let one = |key: &str, change: ReferenceEdit| {
            let (source, reference) = self.find(documents, key)?;
            Ok(vec![(source, first(reference)?, change)])
        };
        let each = |keys: &[String], change: ReferenceEdit| {
            let changes = keys.iter().map(|key| one(key, change.clone()));
            let changes: Result<Vec<Vec<Change>>, CliError> = changes.collect();
            Ok(changes?.concat())
        };
        match action {
            // Not a change (`dispatch` writes the file).
            ReferencesAction::Export { .. } => Ok(Vec::new()),
            ReferencesAction::Set { key, values, piece } => {
                let (source, reference) = self.find(documents, &key)?;
                let change = |typed: &String| {
                    let (part, value) = typed.split_once('=').ok_or_else(|| {
                        CliError::Usage(format!(
                            "“{typed}”: a part and its value, such as title=\"Le fleuve\""
                        ))
                    })?;
                    let column = self.column(part)?;
                    let at = place(reference, column, piece)?;
                    let change = ReferenceEdit::Set {
                        key: column.key.clone(),
                        value: choice(column, value)?,
                    };
                    Ok((source, at, change))
                };
                values.iter().map(change).collect()
            }
            ReferencesAction::PutBack { key, parts, piece } => {
                let (source, reference) = self.find(documents, &key)?;
                let change = |part: &String| {
                    let column = self.column(part)?;
                    let key = column.key.clone();
                    let at = place(reference, column, piece)?;
                    Ok((source, at, ReferenceEdit::PutBack { key }))
                };
                parts.iter().map(change).collect()
            }
            ReferencesAction::LeaveOut { keys } => {
                each(&keys, ReferenceEdit::LeaveOut { value: true })
            }
            ReferencesAction::Include { keys } => {
                each(&keys, ReferenceEdit::LeaveOut { value: false })
            }
            ReferencesAction::Check { keys } => each(&keys, ReferenceEdit::Check { value: true }),
            ReferencesAction::Uncheck { keys } => {
                each(&keys, ReferenceEdit::Check { value: false })
            }
            ReferencesAction::Join { key } => one(&key, ReferenceEdit::Join),
            ReferencesAction::Remove { key } => one(&key, ReferenceEdit::Remove),
            ReferencesAction::Separate { key, piece } => {
                let (source, reference) = self.find(documents, &key)?;
                let row = match (piece, reference.rows.as_slice()) {
                    (_, [] | [_]) => {
                        return Err(CliError::Usage(format!(
                            "{} was read in one piece: `split` cuts one in two",
                            reference.key
                        )));
                    }
                    (Some(piece), rows) => numbered(reference, rows, piece)?,
                    (None, [_, second]) => second,
                    (None, rows) => return Err(which(reference, rows, "begins another reference")),
                };
                Ok(vec![(source, at(row), ReferenceEdit::Separate)])
            }
            ReferencesAction::Split { key, at: words } => {
                let (source, reference) = self.find(documents, &key)?;
                let holds = |row: &&ReferenceRow| row.printed.contains(words.trim());
                let row = reference.rows.iter().find(holds).ok_or_else(|| {
                    CliError::Usage(format!(
                        "“{}” is not among the printed words of {}: “{}”",
                        words.trim(),
                        reference.key,
                        reference.printed()
                    ))
                })?;
                Ok(vec![(
                    source,
                    at(row),
                    ReferenceEdit::Split { second: words },
                )])
            }
            ReferencesAction::Add {
                printed,
                after,
                page,
            } => {
                let (source, at) = match (after, page) {
                    (Some(key), _) => {
                        let (source, reference) = self.find(documents, &key)?;
                        let last = reference.rows.last().ok_or_else(|| no_rows(reference))?;
                        let row = last.row + 1;
                        let index = last.index;
                        (source, ReferenceAt { index, row })
                    }
                    (None, page) => self.end_of(documents, &page.unwrap_or_default())?,
                };
                Ok(vec![(source, at, ReferenceEdit::Add { printed })])
            }
        }
    }

    /// The place after every reference of a page.
    fn end_of(
        &self,
        documents: &[DocumentReferences],
        page: &str,
    ) -> Result<(SourceId, ReferenceAt), CliError> {
        let [document] = documents else {
            return Err(CliError::Usage(format!(
                "job {} read several files: say which one's page with --source",
                short(self.job.id)
            )));
        };
        let source = document.source.id;
        let pieces = self.shell.engine.source_pieces(self.job.id, source)?;
        let named = pieces.into_iter().find(|piece| {
            piece.setup_id == self.setup && piece.piece.label().eq_ignore_ascii_case(page.trim())
        });
        let named = named.ok_or_else(|| {
            CliError::NotFound(format!(
                "page {} is not one this job reads of {}",
                page.trim(),
                document.source.file_name
            ))
        })?;
        let index = named.index;
        Ok((
            source,
            ReferenceAt {
                index,
                row: u32::MAX,
            },
        ))
    }

    /// The column that holds a part, by Kalamu's name for it, or a column by its own name or
    /// its key.
    fn column(&self, asked: &str) -> Result<&Field, CliError> {
        let asked = asked.trim();
        let columns = columns(&self.schema);
        let of_part = |c: &&Field| {
            c.part
                .is_some_and(|p| p.as_str().eq_ignore_ascii_case(asked))
        };
        let named =
            |c: &&Field| c.key == asked || c.label.trim().to_lowercase() == asked.to_lowercase();
        let mut all = columns.iter();
        let found = all.clone().find(of_part).or_else(|| all.find(named));
        found.ok_or_else(|| {
            let names = columns.iter().map(|c| match c.part {
                Some(part) => part.as_str().to_string(),
                None => format!("“{}”", c.label.trim()),
            });
            let names: Vec<String> = names.collect();
            CliError::Usage(format!("no part “{asked}”: {}", names.join(", ")))
        })
    }
}

fn at(row: &ReferenceRow) -> ReferenceAt {
    ReferenceAt {
        index: row.index,
        row: row.row,
    }
}

/// A reference goes by its first row.
fn first(reference: &CitedReference) -> Result<ReferenceAt, CliError> {
    let first = reference.rows.first().map(at);
    first.ok_or_else(|| no_rows(reference))
}

fn no_rows(reference: &CitedReference) -> CliError {
    CliError::Other(format!("{} has no row", reference.key))
}

/// Where a value is changed: the reference's own place, or for its printed words, which each
/// piece has its own of, the piece asked for.
fn place(
    reference: &CitedReference,
    column: &Field,
    piece: Option<u32>,
) -> Result<ReferenceAt, CliError> {
    if column.part != Some(ReferencePart::Printed) {
        return first(reference);
    }
    match (piece, reference.rows.as_slice()) {
        (Some(piece), rows) => numbered(reference, rows, piece).map(at),
        (None, [_]) => first(reference),
        (None, rows) => Err(which(reference, rows, "to change")),
    }
}

/// The piece with this number, from 1.
fn numbered<'r>(
    reference: &CitedReference,
    rows: &'r [ReferenceRow],
    piece: u32,
) -> Result<&'r ReferenceRow, CliError> {
    let row = (piece as usize).checked_sub(1).and_then(|at| rows.get(at));
    row.ok_or_else(|| which(reference, rows, "you mean"))
}

/// Asks for the piece meant, each named by its number, its page and its words.
fn which(reference: &CitedReference, rows: &[ReferenceRow], what: &str) -> CliError {
    let pieces = rows.iter().enumerate().map(|(n, row)| {
        let page = row.piece.label();
        format!("{} (page {page}) “{}”", n + 1, row.printed.trim())
    });
    let pieces: Vec<String> = pieces.collect();
    CliError::Usage(format!(
        "{} was read in {} pieces: say with --piece the one {what}: {}",
        reference.key,
        rows.len(),
        pieces.join("; ")
    ))
}

/// A value as typed, checked against the choices its column offers before anything changes.
fn choice(column: &Field, value: &str) -> Result<String, CliError> {
    let value = value.trim();
    if let FieldKind::Choice { values } = &column.kind
        && !value.is_empty()
        && !values
            .iter()
            .any(|v| v.trim().to_lowercase() == value.to_lowercase())
    {
        return Err(CliError::Usage(format!(
            "“{value}” is not one of the choices for {}: {}",
            column.label.trim(),
            values.join(", ")
        )));
    }
    Ok(value.to_string())
}
