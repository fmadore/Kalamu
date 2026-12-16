//! `kalamu-cli units`: a table of contents' items (#50), each article, letter or item as pages
//! of the document, as the review's *Items* list keeps them through the engine
//! (`Engine::units_view`, `seed_units`, `save_unit`, `delete_unit`, `join_units`, `split_unit`,
//! `export_units`): listed, made once from the corrected entries, then changed one by one, and
//! each one's pages written as a PDF with the list of them. Pages are written as the engine
//! reads them: `1, 3-5, 8 (left)`. Nothing is sent.

use std::path::PathBuf;

use clap::Subcommand;
use kalamu_core::{JobId, PieceRef, SetupId, SourceId, UnitError, UnitId};
use kalamu_engine::{EngineError, UnitEdit, UnitView, UnitsView};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup, find_source};
use crate::output::{Out, short};
use crate::shell::Shell;

/// What `kalamu-cli units` takes: a table of contents' job, and an action, or none to list its
/// items.
#[derive(clap::Args)]
pub struct UnitsArgs {
    /// The table of contents' job, by its id or its first characters as `jobs` lists them.
    job: String,
    /// The job's set-up, by label or id, when it ran several.
    #[arg(long, global = true)]
    setup: Option<String>,
    /// The job's file, by its name as `status` lists it, when it read several.
    #[arg(long, global = true, value_name = "FILE")]
    source: Option<String>,
    #[command(subcommand)]
    action: Option<UnitsAction>,
}

#[derive(Subcommand)]
pub enum UnitsAction {
    /// Make one item per entry of the corrected table of contents, once: afterwards the items
    /// are yours, and correcting the entries does not make them again.
    Seed,
    /// Add an item at the end of the list.
    Add {
        /// Its title; none by default.
        #[arg(long, default_value = "")]
        title: String,
        /// Its pages: `1, 3-5, 8 (left)`.
        #[arg(long)]
        pages: String,
    },
    /// Change an item's title or pages.
    Edit {
        /// The item, by its number in the list or the first characters of its id.
        unit: String,
        /// Its new title.
        #[arg(long)]
        title: Option<String>,
        /// Its pages: `1, 3-5, 8 (left)`.
        #[arg(long)]
        pages: Option<String>,
    },
    /// Remove an item; the table of contents stays as it is.
    Delete {
        /// The item, by its number in the list or the first characters of its id.
        unit: String,
    },
    /// Join an item and the one after it: an article and its continuation.
    Join {
        /// The first of the two items, by its number in the list or the first characters of its
        /// id.
        unit: String,
    },
    /// Split an item in two, its first pages kept and the rest a new item after it.
    Split {
        /// The item, by its number in the list or the first characters of its id.
        unit: String,
        /// How many of its pages the first item keeps.
        #[arg(long)]
        at: u32,
    },
    /// Write each item's pages as a PDF into a folder, with the list of them as a workbook, a
    /// CSV and JSON; files already there are kept and the new ones numbered.
    Export {
        /// The folder to write into.
        folder: PathBuf,
        /// Only this item, by its number in the list or the first characters of its id;
        /// repeated for several. Every item otherwise.
        #[arg(long = "unit", value_name = "UNIT")]
        units: Vec<String>,
    },
}

/// The table of contents a command works on: one source of the job under one set-up.
struct Contents {
    job: JobId,
    setup: SetupId,
    source: SourceId,
}

/// A refusal of the engine's that the researcher's words caused, said as a usage error.
fn refused(e: EngineError) -> CliError {
    match e {
        EngineError::Unit(UnitError::NotContents) => CliError::Usage(
            "this job is not a table of contents: items are made from one's entries".into(),
        ),
        EngineError::Unit(e) => CliError::Usage(e.to_string()),
        EngineError::NothingRead => CliError::Usage(
            "no entries to make items from: the table of contents' pages are not combined yet"
                .into(),
        ),
        e => e.into(),
    }
}

/// Runs `kalamu-cli units`.
pub fn dispatch(shell: &Shell, asked: UnitsArgs, out: Out) -> Result<Code, CliError> {
    let id = find_job(&shell.engine, &asked.job)?;
    let job = shell.engine.job(id)?;
    let setup = find_setup(&job, asked.setup.as_deref())?.id;
    let source = match (asked.source.as_deref(), job.sources.as_slice()) {
        (None, [one]) => one.id,
        (None, _) => {
            return Err(CliError::Usage(format!(
                "job {} read several files: name one with --source (`kalamu-cli status {}` \
                 lists them)",
                short(id),
                short(id)
            )));
        }
        (Some(asked), _) => find_source(&job, asked)?.id,
    };
    let c = Contents {
        job: id,
        setup,
        source,
    };
    let engine = &shell.engine;
    let edit = |id: Option<UnitId>, title: String, pages: String| UnitEdit {
        id,
        job_id: c.job,
        setup_id: c.setup,
        source_id: c.source,
        title,
        pages,
        fields: None,
    };
    match asked.action {
        None => {
            list(&units_of(engine, &c)?, out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Seed) => {
            let report = engine
                .seed_units(c.job, c.setup, c.source)
                .map_err(refused)?;
            for p in &report.problems {
                let why = if p.unknown.is_empty() {
                    "its pages could not be read".to_string()
                } else {
                    format!("the document has no page {}", p.unknown.join(", "))
                };
                out.say(
                    format!("entry {} (pages “{}”): {why}", p.entry, p.pages),
                    json!({ "event": "seed_problem", "problem": p }),
                );
            }
            out.say(
                format!("{} item(s) made", report.made),
                json!({ "event": "units_made", "made": report.made, "problems": report.problems.len() }),
            );
            Ok(Code::Done)
        }
        Some(UnitsAction::Add { title, pages }) => {
            let unit = engine
                .save_unit(edit(None, title, pages))
                .map_err(refused)?;
            changed(&units_of(engine, &c)?, &[unit.id], "added", out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Edit { unit, title, pages }) => {
            let view = units_of(engine, &c)?;
            let shown = one(&view, &unit)?;
            let title = title.unwrap_or_else(|| shown.unit.title.clone());
            let pages = pages.unwrap_or_else(|| shown.pages.clone());
            let unit = engine
                .save_unit(edit(Some(shown.unit.id), title, pages))
                .map_err(refused)?;
            changed(&units_of(engine, &c)?, &[unit.id], "changed", out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Delete { unit }) => {
            let shown = one(&units_of(engine, &c)?, &unit)?.clone();
            engine.delete_unit(shown.unit.id).map_err(refused)?;
            out.say(
                format!("removed “{}”", title(&shown)),
                json!({ "event": "unit_removed", "id": shown.unit.id }),
            );
            Ok(Code::Done)
        }
        Some(UnitsAction::Join { unit }) => {
            let view = units_of(engine, &c)?;
            let at = position(&view, &unit)?;
            let next = view.units.get(at + 1).ok_or_else(|| {
                CliError::Usage(format!("item {} is the last: nothing follows it", at + 1))
            })?;
            let kept = engine
                .join_units(view.units[at].unit.id, next.unit.id)
                .map_err(refused)?;
            changed(&units_of(engine, &c)?, &[kept.id], "joined", out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Split { unit, at }) => {
            let shown = one(&units_of(engine, &c)?, &unit)?.clone();
            let [first, second] = engine.split_unit(shown.unit.id, at).map_err(refused)?;
            changed(&units_of(engine, &c)?, &[first.id, second.id], "split", out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Export { folder, units }) => {
            let view = units_of(engine, &c)?;
            let ids: Vec<UnitId> = if units.is_empty() {
                view.units.iter().map(|v| v.unit.id).collect()
            } else {
                units
                    .iter()
                    .map(|u| one(&view, u).map(|v| v.unit.id))
                    .collect::<Result<_, _>>()?
            };
            let folder = std::path::absolute(&folder).unwrap_or(folder);
            let written = engine.export_units(&ids, &folder).map_err(refused)?;
            for file in written {
                out.say(
                    format!("wrote {file}"),
                    json!({ "event": "written", "file": file }),
                );
            }
            Ok(Code::Done)
        }
    }
}

fn units_of(engine: &kalamu_engine::Engine, c: &Contents) -> Result<UnitsView, CliError> {
    engine.units_view(c.job, c.setup, c.source).map_err(refused)
}

/// An item's title, or what the list calls one without.
fn title(view: &UnitView) -> &str {
    if view.unit.title.is_empty() {
        "Untitled item"
    } else {
        &view.unit.title
    }
}

/// The place in the list of the item `asked`: its number there, or the start of its id.
fn position(view: &UnitsView, asked: &str) -> Result<usize, CliError> {
    let wanted = asked.trim().to_lowercase();
    if let Ok(n) = wanted.parse::<usize>()
        && (1..=view.units.len()).contains(&n)
    {
        return Ok(n - 1);
    }
    let found: Vec<usize> = view
        .units
        .iter()
        .enumerate()
        .filter(|(_, v)| !wanted.is_empty() && v.unit.id.to_string().starts_with(&wanted))
        .map(|(i, _)| i)
        .collect();
    match found.as_slice() {
        [i] => Ok(*i),
        [] => Err(CliError::NotFound(format!(
            "no item “{asked}”: `kalamu-cli units` lists them, numbered"
        ))),
        _ => Err(CliError::Usage(format!(
            "several items start with “{asked}”: give more of the id"
        ))),
    }
}

fn one<'a>(view: &'a UnitsView, asked: &str) -> Result<&'a UnitView, CliError> {
    position(view, asked).map(|i| &view.units[i])
}

/// A page as the engine reads it back.
fn page_words(page: &PieceRef) -> String {
    kalamu_core::units::format_pages(std::slice::from_ref(page))
}

/// One item as the list shows it.
fn line(n: usize, v: &UnitView) -> String {
    let pages = if v.pages.is_empty() {
        "no pages".to_string()
    } else {
        format!("pages {}", v.pages)
    };
    let mut line = format!("{n:>3}. {}  ({pages})", title(v));
    for s in &v.shared {
        line.push_str(&format!(
            "; page {} shared with {} other item(s)",
            page_words(&s.page),
            s.with.len()
        ));
    }
    line
}

fn list(view: &UnitsView, out: Out) {
    for (i, v) in view.units.iter().enumerate() {
        out.say(
            line(i + 1, v),
            json!({ "event": "unit", "number": i + 1, "unit": v }),
        );
    }
    let state = if !view.units.is_empty() {
        format!("{} item(s)", view.units.len())
    } else if view.entries > 0 {
        format!(
            "no items yet: `units seed` makes one from each of the {} entries",
            view.entries
        )
    } else {
        "no items, and no entries to make them from: the pages are not combined yet".into()
    };
    let pdf = if view.readable {
        ""
    } else {
        "; only a PDF's items can be exported or read"
    };
    out.say(
        format!("{state}{pdf}"),
        json!({
            "event": "units",
            "units": view.units.len(),
            "entries": view.entries,
            "readable": view.readable,
        }),
    );
}

/// The items `ids` as they now stand, said with what was done to them.
fn changed(view: &UnitsView, ids: &[UnitId], done: &str, out: Out) {
    for (i, v) in view.units.iter().enumerate() {
        if ids.contains(&v.unit.id) {
            out.say(
                format!("{done}: {}", line(i + 1, v)),
                json!({ "event": "unit", "done": done, "number": i + 1, "unit": v }),
            );
        }
    }
}
