//! `kalamu-cli units`: a table of contents' items (#50), each article, letter or item as pages
//! of the document, as the review's *Items* list keeps them through the engine
//! (`Engine::units_view`, `seed_units`, `save_unit`, `delete_unit`, `join_units`, `split_unit`,
//! `export_units`): listed, made once from the corrected entries, then changed one by one, and
//! each one's pages written as a PDF with the list of them. Pages are written as the engine
//! reads them: `1, 3-5, 8 (left)`. Nothing is sent.

use std::path::PathBuf;

use clap::Subcommand;
use kalamu_core::{Job, JobId, PieceRef, SetupId, SourceId, UnitError, UnitId};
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
        /// The item, by its number in the list, its title or the first characters of its id
        /// (`title:1957`, `id:3012` for one made of figures).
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
        /// The item, by its number in the list, its title or the first characters of its id
        /// (`title:1957`, `id:3012` for one made of figures).
        unit: String,
    },
    /// Join an item and the one after it: an article and its continuation.
    Join {
        /// The first of the two items, by its number in the list, its title or the first
        /// characters of its id (`title:1957`, `id:3012` for one made of figures).
        unit: String,
    },
    /// Split an item in two, its first pages kept and the rest a new item after it.
    Split {
        /// The item, by its number in the list, its title or the first characters of its id
        /// (`title:1957`, `id:3012` for one made of figures).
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
        /// Only this item, by its number in the list, its title or the first characters of its
        /// id (`title:1957`, `id:3012` for one made of figures); repeated for several. Every
        /// item otherwise.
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
    let lists = typed(&job, setup, source, "");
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
            let seed = typed(&job, setup, source, "seed");
            list(&units_of(engine, &c)?, &seed, out);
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
            let shown = &view.units[position(&view, &unit, &lists)?];
            let title = title.unwrap_or_else(|| shown.unit.title.clone());
            let pages = pages.unwrap_or_else(|| shown.pages.clone());
            let unit = engine
                .save_unit(edit(Some(shown.unit.id), title, pages))
                .map_err(refused)?;
            changed(&units_of(engine, &c)?, &[unit.id], "changed", out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Delete { unit }) => {
            let view = units_of(engine, &c)?;
            let shown = &view.units[position(&view, &unit, &lists)?];
            engine.delete_unit(shown.unit.id).map_err(refused)?;
            out.say(
                format!("removed “{}”", title(shown)),
                json!({ "event": "unit_removed", "id": shown.unit.id }),
            );
            Ok(Code::Done)
        }
        Some(UnitsAction::Join { unit }) => {
            let view = units_of(engine, &c)?;
            let at = position(&view, &unit, &lists)?;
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
            let view = units_of(engine, &c)?;
            let shown = &view.units[position(&view, &unit, &lists)?];
            let [first, second] = engine.split_unit(shown.unit.id, at).map_err(refused)?;
            changed(&units_of(engine, &c)?, &[first.id, second.id], "split", out);
            Ok(Code::Done)
        }
        Some(UnitsAction::Export { folder, units }) => {
            let ids = chosen(&units_of(engine, &c)?, &units, &lists)?;
            let folder = crate::session::resolve(&folder);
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

/// `kalamu-cli units` on a table of contents, as it is typed: its job, `action` if any, then the
/// set-up and the file when the job has several. They are named by the start of their ids, which
/// no shell takes apart, as it would a file name with a space.
pub(crate) fn typed(job: &Job, setup: SetupId, source: SourceId, action: &str) -> String {
    let mut line = format!("kalamu-cli units {}", short(job.id));
    if !action.is_empty() {
        line.push_str(&format!(" {action}"));
    }
    if job.setups.len() > 1 {
        line.push_str(&format!(" --setup {}", short(setup)));
    }
    if job.sources.len() > 1 {
        line.push_str(&format!(" --source {}", short(source)));
    }
    line
}

/// The place in the list of the item `asked`: its number there, the start of its id or its whole
/// title, whatever the case. `lists` is the command that lists them ([`typed`]).
///
/// Figures alone are a number and nothing else. One the list does not reach names no item,
/// whatever the ids start with: a script's `delete 3` would otherwise remove another item once
/// the list is shorter (#645). An id or a title made of figures is asked for by `id:` or
/// `title:`.
fn position(view: &UnitsView, asked: &str, lists: &str) -> Result<usize, CliError> {
    let asked = asked.trim();
    let wanted = asked.to_lowercase();
    let (id, title) = match (wanted.strip_prefix("id:"), wanted.strip_prefix("title:")) {
        (Some(id), _) => (id.trim(), ""),
        (_, Some(title)) => ("", title.trim()),
        _ => (wanted.as_str(), wanted.as_str()),
    };
    let found: Vec<usize> = view
        .units
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            (!id.is_empty() && v.unit.id.to_string().starts_with(id))
                || (!title.is_empty() && v.unit.title.trim().to_lowercase() == title)
        })
        .map(|(i, _)| i)
        .collect();
    if !asked.is_empty() && asked.bytes().all(|b| b.is_ascii_digit()) {
        let place = asked.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
        return place.filter(|i| *i < view.units.len()).ok_or_else(|| {
            let meant = if found.is_empty() {
                String::new()
            } else {
                format!(
                    "; an id or a title made of figures is written `id:{asked}` or `title:{asked}`"
                )
            };
            let count = view.units.len();
            CliError::NotFound(format!(
                "no item {asked}: the list has {count} (`{lists}`){meant}"
            ))
        });
    }
    match found.as_slice() {
        [i] => Ok(*i),
        [] => Err(CliError::NotFound(format!(
            "no item “{asked}”: `{lists}` lists them, numbered"
        ))),
        _ => Err(CliError::Usage(format!(
            "several items answer to “{asked}”: give its number, as `{lists}` lists them"
        ))),
    }
}

/// The items `asked`, each once however often it is named; every one when none is.
pub(crate) fn chosen(
    view: &UnitsView,
    asked: &[String],
    lists: &str,
) -> Result<Vec<UnitId>, CliError> {
    if asked.is_empty() {
        return Ok(view.units.iter().map(|v| v.unit.id).collect());
    }
    let mut ids = Vec::new();
    for asked in asked {
        let id = view.units[position(view, asked, lists)?].unit.id;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// A page as the engine reads it back.
fn page_words(page: &PieceRef) -> String {
    kalamu_engine::format_pages(std::slice::from_ref(page))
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

/// Every item, then how many; with none yet, `seed`, the command that makes them.
fn list(view: &UnitsView, seed: &str, out: Out) {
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
            "no items yet: `{seed}` makes one from each of the {} entries",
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
