//! `kalamu-cli projects <project> pseudonyms`: the replacements set in a project's dictionary,
//! and a document's pseudonymised copy made from them, by the same code as the app
//! (`kalamu_dictionary`, `crates/shell/src/pseudonyms.rs`). The copy is made each time it is asked for
//! and never stored: only the replacements and the names left as written are kept, in the job
//! database's dictionary tables, which no project file carries. The replacement table and a
//! copy are written to a file only when asked, the copy's file holding its text alone. A copy
//! analysed (`analyse`) is frozen as a text of its own, as the app's *Analyse this
//! pseudonymised copy…* freezes it, and read by the interview's analysis (`crate::starts`).
//! Replacement is not anonymisation: only the spellings an entry holds are found.

use std::path::PathBuf;

use clap::Subcommand;
use kalamu_core::pseudonym::{Applied, Piece, Remain};
use kalamu_dictionary::PseudonymisedCopy;
use serde_json::json;

use super::dictionary::{Opened, rows};
use super::{Ctx, find};
use crate::exit::{CliError, Code};
use crate::output::Out;
use kalamu_shell::exports::{Asked, write_whole};
use kalamu_shell::projects::NotRead;
use kalamu_shell::pseudonyms::{self as shared, PseudonymisedDocument};

#[derive(Subcommand)]
pub enum PseudonymsAction {
    /// Give a row of the dictionary a replacement; with --none, take it away.
    Set {
        /// The row: an entry by its label, one of its forms, or the first characters of its id.
        row: String,
        /// What the row's names are replaced by (Person 3, Village A…).
        #[arg(required_unless_present = "none", conflicts_with = "none")]
        replacement: Option<String>,
        /// Take the row's replacement away: its names are left as written.
        #[arg(long)]
        none: bool,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Replace a word of a row's name too, wherever it stands on its own: a surname, a first
    /// name. `copy` lists those a copy still holds. It becomes a spelling of the row, which
    /// `dictionary split` takes out again.
    Also {
        /// The row, which has a replacement: an entry by its label, one of its forms, or the
        /// first characters of its id.
        row: String,
        /// The word, as the copy writes it.
        word: String,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Suggest a replacement: the kind given and the next number no replacement uses with it.
    Suggest {
        /// The kind of name the replacement starts with (Person, Village…).
        kind: String,
    },
    /// Write the replacement table (each name and what replaces it) as a workbook with a CSV
    /// beside it. It undoes every pseudonym: keep it apart from the copies.
    Table {
        /// The workbook to write (.xlsx is added); the CSV goes beside it.
        file: PathBuf,
    },
    /// Show a document's pseudonymised copy, and the words of a replaced name still in it; with
    /// --names, each name found and where.
    Copy {
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// List each name found in the copy, numbered, and where it is, rather than the text.
        #[arg(long)]
        names: bool,
    },
    /// Leave names of a document's copy as written, by their numbers as `copy --names` lists
    /// them; with --undo, replace them again.
    Leave {
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// The names' numbers, as `copy --names` lists them.
        #[arg(required = true, value_name = "NAME")]
        names: Vec<u32>,
        /// Replace them again.
        #[arg(long)]
        undo: bool,
        /// The fingerprint of the text the copy was shown from (`text_sha256` in `copy
        /// --json`): refused if the text changed since.
        #[arg(long)]
        shown: Option<String>,
    },
    /// Analyse a document's pseudonymised copy as an interview, or check it for what could
    /// still identify someone (--check-identifiers): the copy is frozen as a text of its own,
    /// and only that text is sent.
    Analyse {
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// Look for what could still identify someone (the quasi_identifiers prompt) rather
        /// than analyse the interview.
        #[arg(long, conflicts_with = "prompt")]
        check_identifiers: bool,
        /// The fingerprint of the text the copy was shown from (`text_sha256` in `copy
        /// --json`): refused if the text changed since.
        #[arg(long)]
        shown: Option<String>,
        /// The fingerprint of what made the copy shown (`made_with` in `copy --json`): refused
        /// if the dictionary or the names left as written changed since.
        #[arg(long)]
        made_with: Option<String>,
        #[command(flatten)]
        how: crate::starts::InterviewHow,
    },
    /// Write a document's pseudonymised copy to a text file, its text alone.
    Export {
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
        /// The text file to write.
        file: PathBuf,
        /// The fingerprint of the text the copy was shown from (`text_sha256` in `copy
        /// --json`): refused if the text changed since.
        #[arg(long)]
        shown: Option<String>,
        /// The fingerprint of what made the copy shown (`made_with` in `copy --json`): refused
        /// if the dictionary or the names left as written changed since.
        #[arg(long)]
        made_with: Option<String>,
    },
}

fn not_read(e: NotRead) -> CliError {
    match e {
        NotRead::Project(e) => find::refused(e),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => rows::refused(e),
    }
}

/// Runs `kalamu-cli projects pseudonyms <project> [action]`.
pub fn dispatch(
    ctx: &Ctx,
    project: &str,
    action: Option<PseudonymsAction>,
    out: Out,
) -> Result<Code, CliError> {
    let d = Opened::new(ctx, project)?;
    let p = d.project;
    match action {
        None => {
            let count = d.dictionary.replacement_count(p).map_err(rows::refused)?;
            for row in d.view.rows.iter().filter(|r| r.replacement.is_some()) {
                let replacement = row.replacement.as_deref().unwrap_or_default();
                out.say(
                    format!("{} ({}): “{}”", row.label, row.namespace, replacement),
                    json!({
                        "event": "replacement",
                        "field": row.namespace,
                        "row": row.label,
                        "entry": row.entry,
                        "replacement": replacement,
                    }),
                );
            }
            out.say(
                format!("{count} entr(ies) with a replacement"),
                json!({ "event": "replacements", "count": count }),
            );
            Ok(Code::Done)
        }
        Some(PseudonymsAction::Set {
            row,
            replacement,
            none,
            field,
        }) => {
            let namespace = d.field(field.as_deref())?;
            let r = d.row(&namespace, &row)?;
            let replacement = replacement.filter(|_| !none);
            d.dictionary
                .set_replacement(p, &namespace, &rows::item(r), replacement.as_deref())
                .map_err(rows::refused)?;
            out.say(
                match &replacement {
                    Some(text) => format!("“{}” is replaced by “{}”", r.label, text.trim()),
                    None => format!("“{}” is no longer replaced", r.label),
                },
                json!({
                    "event": "replacement",
                    "field": namespace,
                    "row": r.label,
                    "replacement": replacement.as_deref().map(str::trim),
                }),
            );
            Ok(Code::Done)
        }
        Some(PseudonymsAction::Also { row, word, field }) => {
            let namespace = d.field(field.as_deref())?;
            let r = d.row(&namespace, &row)?;
            let (Some(entry), Some(replacement)) = (r.entry, &r.replacement) else {
                return Err(CliError::Usage(format!(
                    "“{}” has no replacement: give it one with `pseudonyms … set`",
                    r.label
                )));
            };
            d.dictionary
                .replace_too(p, entry, &word)
                .map_err(rows::refused)?;
            let word = word.trim();
            out.say(
                format!("“{word}” is replaced by “{replacement}” too"),
                json!({
                    "event": "replacement",
                    "field": namespace,
                    "row": r.label,
                    "word": word,
                    "replacement": replacement,
                }),
            );
            Ok(Code::Done)
        }
        Some(PseudonymsAction::Suggest { kind }) => {
            let suggested = d
                .dictionary
                .suggest_replacement(p, &kind)
                .map_err(rows::refused)?;
            out.say(
                &suggested,
                json!({ "event": "suggested", "replacement": suggested }),
            );
            Ok(Code::Done)
        }
        Some(PseudonymsAction::Table { file }) => {
            let table = d.dictionary.replacement_table(p).map_err(rows::refused)?;
            out.note(
                "The replacement table undoes every pseudonym: keep it apart from the copies.",
            );
            super::files::table(ctx, &file, Asked::Workbook, &table, out)
        }
        Some(PseudonymsAction::Copy { document, names }) => {
            let (title, copy) = copy(ctx, &d, &document)?;
            if names {
                for piece in &copy.pieces {
                    if let Some(line) = name_line(piece) {
                        out.note(line);
                    }
                }
            } else {
                out.note(text_of(&copy));
            }
            for line in copy.remains.iter().map(remains_line) {
                out.note(line);
            }
            out.say(
                format!(
                    "Copy of “{title}” as “{}”: {} name(s) found, {} replacement(s) in the \
                     dictionary{}",
                    copy.title,
                    names_found(&copy),
                    copy.replacements,
                    if copy.set_aside > 0 {
                        format!(
                            ", {} name(s) left as written earlier replaced again",
                            copy.set_aside
                        )
                    } else {
                        String::new()
                    }
                ),
                json!({
                    "event": "pseudonymised_copy",
                    "document": title,
                    "title": copy.title,
                    "text": text_of(&copy),
                    "text_sha256": copy.sha256,
                    "made_with": copy.made_with,
                    "copy": copy,
                }),
            );
            Ok(Code::Done)
        }
        Some(PseudonymsAction::Leave {
            document,
            names,
            undo,
            shown,
        }) => {
            let id = document_id(ctx, &d, &document)?;
            let (_, copy) = copy(ctx, &d, &document)?;
            let shown = shown.unwrap_or_else(|| copy.sha256.clone());
            for number in &names {
                let Some(Piece::Name {
                    at, entry, written, ..
                }) = copy.pieces.iter().find(
                    |piece| matches!(piece, Piece::Name { occurrence, .. } if occurrence == number),
                )
                else {
                    return Err(CliError::NotFound(format!(
                        "the copy has no name {number}: `pseudonyms copy --names` lists them"
                    )));
                };
                shared::leave_as_written(
                    &ctx.projects,
                    &ctx.shell.engine,
                    &d.dictionary,
                    p,
                    id,
                    &shown,
                    (*at, *entry, written),
                    !undo,
                )
                .map_err(not_read)?;
                out.say(
                    format!(
                        "name {number} “{written}” {}",
                        if undo {
                            "replaced again"
                        } else {
                            "left as written"
                        }
                    ),
                    json!({
                        "event": "left_as_written",
                        "name": number,
                        "written": written,
                        "left": !undo,
                    }),
                );
            }
            Ok(Code::Done)
        }
        Some(PseudonymsAction::Analyse {
            document,
            check_identifiers,
            shown,
            made_with,
            how,
        }) => {
            let id = document_id(ctx, &d, &document)?;
            let (_, copy) = copy(ctx, &d, &document)?;
            let source = shared::snapshot(
                &ctx.projects,
                &ctx.shell.engine,
                &d.dictionary,
                p,
                id,
                shown.as_deref().unwrap_or(&copy.sha256),
                made_with.as_deref().unwrap_or(&copy.made_with),
            )
            .map_err(not_read)?;
            let prompt = if check_identifiers {
                kalamu_core::QUASI_IDENTIFIERS_PRESET
            } else {
                kalamu_core::INTERVIEW_PRESET
            };
            super::search::wait(crate::starts::interview(
                ctx.shell,
                vec![source],
                how,
                Some(p),
                prompt,
                out,
            ))
        }
        Some(PseudonymsAction::Export {
            document,
            file,
            shown,
            made_with,
        }) => {
            let id = document_id(ctx, &d, &document)?;
            let (_, copy) = copy(ctx, &d, &document)?;
            let text = shared::exported_text(
                &ctx.projects,
                &ctx.shell.engine,
                &d.dictionary,
                p,
                id,
                shown.as_deref().unwrap_or(&copy.sha256),
                made_with.as_deref().unwrap_or(&copy.made_with),
            )
            .map_err(not_read)?;
            let file = crate::session::resolve(&file);
            write_whole(&file, text.as_bytes()).map_err(|e| {
                CliError::Other(format!("{} cannot be written: {e}", file.display()))
            })?;
            out.say(
                format!("wrote {}", file.display()),
                json!({ "event": "written", "file": file }),
            );
            Ok(Code::Done)
        }
    }
}

fn document_id(ctx: &Ctx, d: &Opened, asked: &str) -> Result<kalamu_core::DocumentId, CliError> {
    let view = ctx.projects.view(d.project).map_err(find::refused)?;
    find::document(&view, asked)
}

/// The document's title and its pseudonymised copy as made now; refused, saying why, when it
/// has no text to make one from.
fn copy(ctx: &Ctx, d: &Opened, asked: &str) -> Result<(String, PseudonymisedCopy), CliError> {
    let view = ctx.projects.view(d.project).map_err(find::refused)?;
    let id = find::document(&view, asked)?;
    let title = view
        .documents
        .iter()
        .find(|r| r.document.id == id)
        .map_or_else(|| asked.to_string(), |r| r.document.title.clone());
    match shared::document(
        &ctx.projects,
        &ctx.shell.engine,
        &d.dictionary,
        d.project,
        id,
    )
    .map_err(not_read)?
    {
        PseudonymisedDocument::Ready { copy } => Ok((title, copy)),
        PseudonymisedDocument::Undecided => Err(CliError::Usage(format!(
            "“{title}” was read more than once and no reading is preferred: choose one with \
             `kalamu-cli projects prefer`"
        ))),
        PseudonymisedDocument::NoText => Err(CliError::Usage(format!(
            "nothing has been read into text from “{title}” yet"
        ))),
    }
}

/// The copy as the dictionary applied it, to read its text and count its names by the core's
/// own rules.
fn applied(copy: &PseudonymisedCopy) -> Applied {
    Applied {
        pieces: copy.pieces.clone(),
        found: copy.found.clone(),
    }
}

/// The copy's text: each name replaced, or as written where the researcher left it.
fn text_of(copy: &PseudonymisedCopy) -> String {
    applied(copy).text()
}

fn names_found(copy: &PseudonymisedCopy) -> u32 {
    applied(copy).names()
}

/// A word still in the copy that is part of a replaced name: how often, of which names, and
/// what replaces each.
fn remains_line(r: &Remain) -> String {
    let of: Vec<String> =
        r.of.iter()
            .map(|o| format!("“{}” ({})", o.name, o.replacement))
            .collect();
    format!(
        "still in the copy: “{}”, {} time(s), part of {}",
        r.written,
        r.times,
        of.join(" and ")
    )
}

/// A name found, as `leave` takes it: its number, where it stands, and what it became.
fn name_line(piece: &Piece) -> Option<String> {
    let Piece::Name {
        occurrence,
        at,
        written,
        replacement,
        kept,
        ..
    } = piece
    else {
        return None;
    };
    Some(format!(
        "{occurrence}: “{written}” at byte {at} → {}",
        if *kept {
            "left as written".to_string()
        } else {
            format!("“{replacement}”")
        }
    ))
}
