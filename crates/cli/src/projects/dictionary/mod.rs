//! `kalamu-cli projects <project> dictionary`: the project's dictionary, as its *Dictionary* tab
//! shows it, by the same code (`kalamu_dictionary`): the names its analyses listed, field by
//! field, with the documents that name them; merged, split, renamed, marked reviewed and kept
//! apart; the results that listed a row; the dictionary written as files. A model's proposals
//! of merges (`proposals`) are asked as the app asks them, through the engine. Nothing here
//! changes a result.

mod proposals;
pub(crate) mod rows;

use std::path::PathBuf;

use clap::Subcommand;
use kalamu_core::ProjectId;
use kalamu_dictionary::{Dictionary, DictionaryRow, DictionaryView, Item};
use serde_json::json;

use super::{Ctx, find};
use crate::exit::{CliError, Code};
use crate::output::{Out, short};
use crate::shell::Shell;
use kalamu_shell::exports::Asked;
pub use proposals::ProposeArgs;
use rows::refused;

#[derive(Subcommand)]
pub enum DictionaryAction {
    /// List the fields and their rows: each entry or form, the documents that name it, whether
    /// it is reviewed, its replacement.
    List {
        /// Only the rows of this field, by its key or its label.
        #[arg(long)]
        field: Option<String>,
        /// Count only this collection's documents.
        #[arg(long)]
        collection: Option<String>,
        /// Only the rows not yet reviewed.
        #[arg(long)]
        to_review: bool,
    },
    /// The results that listed a row's forms, document by document.
    Evidence {
        /// The row: an entry by its label, one of its forms, or the first characters of its id.
        row: String,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Make rows of one field one entry under a label, marked reviewed.
    Merge {
        /// The rows to merge, two or more, each an entry by its label, one of its forms, or
        /// the first characters of its id.
        #[arg(required = true, num_args = 2.., value_name = "ROW")]
        rows: Vec<String>,
        /// The entry's label; the first row's when not given.
        #[arg(long)]
        label: Option<String>,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Take forms out of an entry: each is its own row again. All of them undoes a merge.
    Split {
        /// The entry, by its label, one of its forms, or the first characters of its id.
        entry: String,
        /// The forms to take out, as `list` shows them (any case).
        #[arg(required = true, value_name = "FORM")]
        forms: Vec<String>,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Give an entry the label you prefer.
    Relabel {
        /// The entry, by its label, one of its forms, or the first characters of its id.
        entry: String,
        /// Its new label.
        label: String,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Mark rows reviewed; with --undo, not reviewed.
    Reviewed {
        /// The rows, each an entry by its label, one of its forms, or the first characters of its id.
        #[arg(required = true, value_name = "ROW")]
        rows: Vec<String>,
        /// Mark them not reviewed.
        #[arg(long)]
        undo: bool,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Record that two rows are not the same, however alike they look; with --undo, withdraw
    /// that decision.
    Apart {
        /// One row: an entry by its label, one of its forms, or the first characters of its id.
        #[arg(value_name = "ROW")]
        a: String,
        /// The other row, named the same way.
        #[arg(value_name = "ROW")]
        b: String,
        /// Withdraw the decision that they are not the same.
        #[arg(long)]
        undo: bool,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// Give a row its translation into a language, for a translation's glossary; with --none,
    /// take it away.
    Translate {
        /// The row: an entry by its label, one of its forms, or the first characters of its id.
        row: String,
        /// The translation to use.
        #[arg(required_unless_present = "none", conflicts_with = "none")]
        translation: Option<String>,
        /// The language it is translated into, by its code (`fr`, `en`).
        #[arg(long, value_name = "CODE")]
        into: String,
        /// Take the translation away.
        #[arg(long)]
        none: bool,
        /// The field, by its key or its label; needed only when the analyses list several.
        #[arg(long)]
        field: Option<String>,
    },
    /// The glossary the translations into a language make, one term a line, as `run --glossary`
    /// reads it: printed, or written to a file.
    Glossary {
        /// The language translated into, by its code (`fr`, `en`).
        #[arg(long, value_name = "CODE")]
        into: String,
        /// The text file to write.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
    },
    /// Write the entries as JSON, with every listed form and its entry as a workbook and a CSV
    /// beside it. The replacements are not in it.
    Export {
        /// The JSON file to write (.json is added); the workbook and the CSV go beside it.
        file: PathBuf,
    },
    /// Ask a model to propose merges among a field's rows: a job of its own, with its estimate
    /// first; with --estimate, only say what it would send and cost.
    Propose(Box<ProposeArgs>),
    /// The model's proposals and the requests that made them; or one accepted, turned down,
    /// or a request forgotten.
    Proposals {
        #[command(subcommand)]
        action: Option<proposals::ProposalAction>,
    },
}

/// The project's dictionary, from the job database the shell opened.
pub(crate) fn dictionary(shell: &Shell) -> Dictionary {
    let store = shell.store.clone();
    Dictionary::new(store.clone(), store.clone(), store)
}

/// What the dictionary's commands work on: the project, its dictionary, and its rows as the
/// tab shows them over the whole project.
pub(crate) struct Opened {
    pub project: ProjectId,
    pub name: String,
    pub dictionary: Dictionary,
    pub view: DictionaryView,
}

impl Opened {
    pub fn new(ctx: &Ctx, asked: &str) -> Result<Self, CliError> {
        let project = find::project(ctx, asked)?;
        let dictionary = dictionary(ctx.shell);
        let view = dictionary.view(project.id, None).map_err(refused)?;
        Ok(Self {
            project: project.id,
            name: project.name,
            dictionary,
            view,
        })
    }

    /// The command that lists the rows, to name in a refusal.
    pub fn listed_by(&self) -> String {
        format!("kalamu-cli projects dictionary \"{}\"", self.name)
    }

    /// The field asked, by its key.
    pub fn field(&self, asked: Option<&str>) -> Result<String, CliError> {
        rows::field(&self.view, asked, &self.listed_by()).map(|n| n.key.clone())
    }

    pub fn row(&self, namespace: &str, asked: &str) -> Result<&DictionaryRow, CliError> {
        rows::row(&self.view, namespace, asked, &self.listed_by())
    }

    fn items(&self, namespace: &str, asked: &[String]) -> Result<Vec<Item>, CliError> {
        asked
            .iter()
            .map(|a| self.row(namespace, a).map(rows::item))
            .collect()
    }
}

/// Runs `kalamu-cli projects dictionary <project> [action]`.
pub fn dispatch(
    ctx: &Ctx,
    project: &str,
    action: Option<DictionaryAction>,
    out: Out,
) -> Result<Code, CliError> {
    let d = Opened::new(ctx, project)?;
    let p = d.project;
    match action.unwrap_or(DictionaryAction::List {
        field: None,
        collection: None,
        to_review: false,
    }) {
        DictionaryAction::List {
            field,
            collection,
            to_review,
        } => {
            let view = match collection {
                Some(c) => {
                    let projects = ctx.projects.view(p).map_err(find::refused)?;
                    let id = find::collection(&projects, &c)?;
                    d.dictionary.view(p, Some(id)).map_err(refused)?
                }
                None => d.view.clone(),
            };
            let namespace = field.map(|f| d.field(Some(&f))).transpose()?;
            list(&view, namespace.as_deref(), to_review, out)
        }
        DictionaryAction::Evidence { row, field } => {
            let namespace = d.field(field.as_deref())?;
            let row = d.row(&namespace, &row)?;
            let forms: Vec<String> = row.forms.iter().map(|f| f.form.clone()).collect();
            let evidence = d
                .dictionary
                .evidence(p, &namespace, &forms)
                .map_err(refused)?;
            if evidence.is_empty() {
                out.note("No result lists it any longer.");
            }
            for e in evidence {
                out.say(
                    format!(
                        "{}: job {} “{}” ({}), listed {}",
                        e.document,
                        short(e.job_id),
                        e.job_name,
                        e.setup_label,
                        e.forms.join(", ")
                    ),
                    json!({ "event": "evidence", "evidence": e }),
                );
            }
            Ok(Code::Done)
        }
        DictionaryAction::Merge { rows, label, field } => {
            let namespace = d.field(field.as_deref())?;
            let items = d.items(&namespace, &rows)?;
            let label = match label {
                Some(label) => label,
                None => d.row(&namespace, &rows[0])?.label.clone(),
            };
            let entry = d
                .dictionary
                .merge(p, &namespace, &items, &label)
                .map_err(refused)?;
            out.say(
                format!(
                    "merged into “{}” ({}): {}",
                    entry.label,
                    short(entry.id),
                    entry.forms.join(", ")
                ),
                json!({ "event": "entry", "entry": entry }),
            );
            Ok(Code::Done)
        }
        DictionaryAction::Split {
            entry,
            forms,
            field,
        } => {
            let namespace = d.field(field.as_deref())?;
            let row = d.row(&namespace, &entry)?;
            let id = rows::entry(row)?;
            // Each form as the entry holds it, whatever its capitals here.
            let forms = forms
                .iter()
                .map(|asked| {
                    row.forms
                        .iter()
                        .find(|f| f.form == *asked)
                        .or_else(|| {
                            row.forms
                                .iter()
                                .find(|f| f.form.to_lowercase() == asked.trim().to_lowercase())
                        })
                        .map(|f| f.form.clone())
                        .ok_or_else(|| {
                            CliError::NotFound(format!("“{}” holds no form “{asked}”", row.label))
                        })
                })
                .collect::<Result<Vec<_>, _>>()?;
            d.dictionary.split(p, id, &forms).map_err(refused)?;
            out.say(
                format!("took {} out of “{}”", forms.join(", "), row.label),
                json!({ "event": "split", "entry": id, "forms": forms }),
            );
            Ok(Code::Done)
        }
        DictionaryAction::Relabel {
            entry,
            label,
            field,
        } => {
            let namespace = d.field(field.as_deref())?;
            let id = rows::entry(d.row(&namespace, &entry)?)?;
            let entry = d.dictionary.relabel(p, id, &label).map_err(refused)?;
            out.say(
                format!("entry {} is now “{}”", short(entry.id), entry.label),
                json!({ "event": "entry", "entry": entry }),
            );
            Ok(Code::Done)
        }
        DictionaryAction::Reviewed { rows, undo, field } => {
            let namespace = d.field(field.as_deref())?;
            let items = d.items(&namespace, &rows)?;
            d.dictionary
                .set_reviewed(p, &namespace, &items, !undo)
                .map_err(refused)?;
            out.say(
                format!(
                    "{} row(s) marked {}",
                    items.len(),
                    if undo { "not reviewed" } else { "reviewed" }
                ),
                json!({ "event": "reviewed", "rows": items.len(), "reviewed": !undo }),
            );
            Ok(Code::Done)
        }
        DictionaryAction::Apart { a, b, undo, field } => {
            let namespace = d.field(field.as_deref())?;
            let (ra, rb) = (d.row(&namespace, &a)?, d.row(&namespace, &b)?);
            if undo {
                let (ea, eb) = (rows::entry(ra)?, rows::entry(rb)?);
                d.dictionary.undo_apart(p, ea, eb).map_err(refused)?;
            } else {
                d.dictionary
                    .keep_apart(p, &namespace, &rows::item(ra), &rows::item(rb))
                    .map_err(refused)?;
            }
            out.say(
                format!(
                    "“{}” and “{}” {}",
                    ra.label,
                    rb.label,
                    if undo {
                        "are no longer kept apart"
                    } else {
                        "kept apart"
                    }
                ),
                json!({ "event": "apart", "a": ra.label, "b": rb.label, "apart": !undo }),
            );
            Ok(Code::Done)
        }
        DictionaryAction::Translate {
            row,
            translation,
            into,
            none: _,
            field,
        } => {
            let into = language(ctx, &into)?;
            let namespace = d.field(field.as_deref())?;
            let row = d.row(&namespace, &row)?;
            d.dictionary
                .set_translation(
                    p,
                    &namespace,
                    &rows::item(row),
                    &into,
                    translation.as_deref(),
                )
                .map_err(refused)?;
            out.say(
                match &translation {
                    Some(text) => format!("“{}” is “{}” in {into}", row.label, text.trim()),
                    None => format!("“{}” has no translation into {into}", row.label),
                },
                json!({
                    "event": "term_translated",
                    "row": row.label,
                    "language": into,
                    "translation": translation.as_deref().map(str::trim),
                }),
            );
            Ok(Code::Done)
        }
        DictionaryAction::Glossary { into, out: file } => {
            let into = language(ctx, &into)?;
            let glossary = d.dictionary.glossary(p, &into).map_err(refused)?;
            let terms = glossary.lines().count();
            if terms == 0 {
                out.note(format!(
                    "No row has a translation into {into}: `kalamu-cli projects dictionary \"{}\" \
                     translate <ROW> <TRANSLATION> --into {into}` gives one",
                    d.name
                ));
            }
            match file {
                Some(file) => {
                    let path = crate::session::resolve(&file);
                    std::fs::write(&path, format!("{glossary}\n")).map_err(|e| {
                        CliError::Other(format!("{} could not be written: {e}", path.display()))
                    })?;
                    out.say(
                        format!("{terms} term(s) written to {}", path.display()),
                        json!({ "event": "glossary", "terms": terms, "language": into, "file": path }),
                    );
                }
                None => out.say(
                    &glossary,
                    json!({
                        "event": "glossary",
                        "terms": terms,
                        "language": into,
                        "glossary": glossary,
                    }),
                ),
            }
            Ok(Code::Done)
        }
        DictionaryAction::Export { file } => {
            let json = d.dictionary.export_json(p).map_err(refused)?;
            let forms = d.dictionary.forms_table(p).map_err(refused)?;
            super::files::table(ctx, &file, Asked::Json(json), &forms, out)
        }
        DictionaryAction::Propose(args) => proposals::propose(ctx, &d, *args, out),
        DictionaryAction::Proposals { action } => proposals::dispatch(&d, action, out),
    }
}

/// A language's code, refused when the catalogue does not list it.
fn language(ctx: &Ctx, asked: &str) -> Result<String, CliError> {
    let asked = asked.trim();
    ctx.shell
        .engine
        .catalog()
        .languages
        .iter()
        .find(|l| l.code.0.eq_ignore_ascii_case(asked) || l.name.eq_ignore_ascii_case(asked))
        .map(|l| l.code.0.clone())
        .ok_or_else(|| CliError::Usage(format!("no language has the code “{asked}”")))
}

/// The fields, then each row with its documents, whether reviewed, kept apart or alike.
fn list(
    view: &DictionaryView,
    namespace: Option<&str>,
    to_review: bool,
    out: Out,
) -> Result<Code, CliError> {
    if view.namespaces.is_empty() {
        out.note(
            "No names to sort yet: an analysis whose prompt has a list field, tied to the \
             project's documents, fills the dictionary",
        );
    }
    for n in view
        .namespaces
        .iter()
        .filter(|n| namespace.is_none_or(|k| n.key == k))
    {
        out.say(
            format!(
                "{} ({}): {} row(s), {} to review",
                n.label, n.key, n.rows, n.to_review
            ),
            json!({ "event": "field", "field": n }),
        );
        for row in view
            .rows
            .iter()
            .filter(|r| r.namespace == n.key && (!to_review || !r.reviewed))
        {
            out.say(row_line(row), json!({ "event": "row", "row": row }));
        }
    }
    out.say(
        format!(
            "{} of {} document(s) read by an analysis",
            view.documents_read, view.documents
        ),
        json!({
            "event": "dictionary",
            "documents": view.documents,
            "documents_read": view.documents_read,
        }),
    );
    Ok(Code::Done)
}

/// A row in one line: its label, its entry's id, its forms when several, what it is.
fn row_line(row: &DictionaryRow) -> String {
    let mut line = format!("  {}", row.label);
    if let Some(id) = row.entry {
        line.push_str(&format!(" [{}]", short(id)));
    }
    if row.forms.len() > 1 || row.forms.first().is_some_and(|f| f.form != row.label) {
        let forms: Vec<&str> = row.forms.iter().map(|f| f.form.as_str()).collect();
        line.push_str(&format!(" = {}", forms.join(" | ")));
    }
    line.push_str(&format!(
        ": {} document(s), listed by {} of {} result(s)",
        row.documents, row.listed, row.read
    ));
    if row.reviewed {
        line.push_str(", reviewed");
    }
    for (language, translation) in &row.translations {
        line.push_str(&format!(", {language}: “{translation}”"));
    }
    if row.unseen {
        line.push_str(", no longer listed");
    }
    if let Some(r) = &row.replacement {
        line.push_str(&format!(", replaced by “{r}”"));
    }
    if !row.similar.is_empty() {
        line.push_str(&format!(", {} alike", row.similar.len()));
    }
    if !row.apart.is_empty() {
        line.push_str(&format!(", kept apart from {}", row.apart.len()));
    }
    line
}
