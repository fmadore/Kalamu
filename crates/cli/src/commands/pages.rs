//! `--turn`, `--split-double-pages` and `--fold` (#607): every image of a job turned, and its
//! double pages read as two, as New job's *Turn or crop…* and *Split double pages* do page by
//! page and file by file ([`Engine::prepare_every_page`]).

use std::ffi::OsString;

use clap::{Args, ValueEnum};
use kalamu_core::prepared::{FOLD_MARGIN, WHOLE};
use kalamu_core::{InputKind, InputWarning, SourceFile, StopSignal, Task, WarningKind};
use kalamu_engine::{Engine, EngineError, EveryPage, NewJob, PageChange};
use serde_json::json;

use crate::exit::CliError;
use crate::output::Out;

/// What is done to every page before it is read.
#[derive(Args, Debug, Clone, Default)]
pub struct Pages {
    /// Turn every image clockwise by so many degrees before it is read, as *Turn or crop…* does;
    /// 0 puts back images turned by mistake. Remembered with each image, for later jobs too. The
    /// pages of a PDF cannot be turned yet.
    #[arg(long, value_name = "DEGREES")]
    turn: Option<Turn>,
    /// Read each double page (an open book: wider than a page, once turned) as two, as *Split
    /// double pages* does.
    #[arg(long)]
    split_double_pages: bool,
    /// With --split-double-pages: where the two pages of an image meet, in percent of its width
    /// from the left; in the middle otherwise.
    #[arg(long, value_name = "PERCENT", requires = "split_double_pages", value_parser = fold)]
    fold: Option<u16>,
}

/// How far an image is turned, clockwise from how it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Turn {
    #[value(name = "0")]
    Not,
    #[value(name = "90")]
    Quarter,
    #[value(name = "180")]
    Half,
    #[value(name = "270")]
    ThreeQuarters,
}

impl Turn {
    fn degrees(self) -> u32 {
        90 * self as u32
    }
}

/// `--fold`'s percent of the width, in the engine's ten-thousandths.
fn fold(typed: &str) -> Result<u16, String> {
    let percent = |units: u16| f64::from(units) * 100.0 / f64::from(WHOLE);
    let asked: f64 = typed
        .trim()
        .trim_end_matches('%')
        .parse()
        .map_err(|_| "a percentage of the width, such as 48.5".to_string())?;
    let (from, to) = (percent(FOLD_MARGIN), percent(WHOLE - FOLD_MARGIN));
    if !(from..=to).contains(&asked) {
        return Err(format!(
            "the two pages meet between {from} and {to} percent of the width"
        ));
    }
    Ok((asked * f64::from(WHOLE) / 100.0).round() as u16)
}

impl Pages {
    /// What is asked of the engine.
    fn asked(&self) -> EveryPage {
        EveryPage {
            turns: self.turn.map(|turn| turn as u8),
            split: self.split_double_pages,
            fold: self.fold,
        }
    }

    /// The words that ask the same of the `kalamu-cli` a `watch` starts for each reading.
    pub(crate) fn words(&self) -> Vec<OsString> {
        let mut words: Vec<OsString> = Vec::new();
        if let Some(turn) = self.turn {
            words.extend(["--turn".into(), turn.degrees().to_string().into()]);
        }
        if self.split_double_pages {
            words.push("--split-double-pages".into());
        }
        if let Some(fold) = self.fold {
            let percent = f64::from(fold) * 100.0 / f64::from(WHOLE);
            words.extend(["--fold".into(), percent.to_string().into()]);
        }
        words
    }

    /// Refused when none of `jobs`, which all read the files (a run's one job, or a workflow's
    /// steps), has a use for what is asked.
    pub(crate) fn check<'a>(
        &self,
        engine: &Engine,
        jobs: impl IntoIterator<Item = &'a NewJob>,
    ) -> Result<(), CliError> {
        let mut refused = Ok(());
        for new in jobs {
            match self.of_use(engine, new) {
                Ok(()) => return Ok(()),
                Err(e) => refused = refused.and(Err(e)),
            }
        }
        refused
    }

    /// Refused for a job that reads no image to turn, or reads a double page whole.
    fn of_use(&self, engine: &Engine, new: &NewJob) -> Result<(), CliError> {
        let task = new.task;
        if self.turn.is_some() && !task.reads_source(InputKind::Image) {
            return Err(CliError::Usage(format!(
                "a {} job reads no images: --turn has nothing to turn",
                task.as_str()
            )));
        }
        if self.split_double_pages && !task.splits_spreads() && !engine.reads_by_page(new)? {
            return Err(CliError::Usage(format!(
                "--split-double-pages is for a job that reads page by page (a text extraction, a \
                 table of contents, records), not for this {} job",
                task.as_str()
            )));
        }
        Ok(())
    }

    /// The pages of a `task` job's files, as they come to be read.
    pub(crate) fn of<'a>(&self, engine: &'a Engine, task: Task) -> Prepared<'a> {
        Prepared {
            engine,
            task,
            asked: self.asked(),
            changed: Vec::new(),
            done: Vec::new(),
            double: false,
            lying: Vec::new(),
        }
    }
}

/// The pages prepared for a job not made yet. What this changes of an image is put back when no
/// job is made of it: a dry run, a refusal, a stop.
pub(crate) struct Prepared<'a> {
    engine: &'a Engine,
    task: Task,
    asked: EveryPage,
    /// What the pages changed had before, in the order they were changed.
    changed: Vec<(SourceFile, Vec<PageChange>)>,
    done: Vec<Done>,
    /// A double page was warned of, and is read as one.
    double: bool,
    /// The kinds of the files with pages lying on their side.
    lying: Vec<InputKind>,
}

/// What was done to one file.
struct Done {
    file: String,
    path: String,
    /// By how much its pages are turned, when they are.
    turned: Option<u32>,
    pages: u32,
    split: Vec<u32>,
}

impl Prepared<'_> {
    /// Prepares the pages of `source` as asked, and gives back what is worth a warning once they
    /// are, of the `warnings` it had before.
    pub fn pages(
        &mut self,
        source: &mut SourceFile,
        mut warnings: Vec<InputWarning>,
    ) -> Result<Vec<InputWarning>, EngineError> {
        if self.asked != EveryPage::default() {
            let done = self.engine.prepare_every_page(source, &self.asked)?;
            if !done.before.is_empty() {
                self.changed.push((source.clone(), done.before));
                warnings = self.engine.source_warnings(source.clone())?;
            }
            // Read as two, a double page is none any more.
            warnings.retain_mut(|warning| match &mut warning.kind {
                WarningKind::DoublePageSpread { pages } => {
                    pages.retain(|page| !done.split.contains(page));
                    !pages.is_empty()
                }
                _ => true,
            });
            // What is not an image has no page to turn: a PDF was refused.
            let image = source.kind == InputKind::Image;
            self.done.push(Done {
                file: source.file_name.clone(),
                path: source.path.clone(),
                turned: self.degrees().filter(|_| image),
                pages: source.page_count.unwrap_or(1),
                split: done.split,
            });
        }
        self.double |= warnings
            .iter()
            .any(|w| matches!(w.kind, WarningKind::DoublePageSpread { .. }));
        Ok(warnings)
    }

    /// Says which pages of `sources`, prepared, lie on their side (#607), for a job that looks at
    /// pages and not at their text. A look that cannot be taken stops nothing.
    pub fn sides(&mut self, sources: &[SourceFile], out: Out) {
        if self.task.reads_text_layer() {
            return;
        }
        match self.engine.check_sides(sources, &StopSignal::default()) {
            Ok(warnings) => {
                for warning in &warnings {
                    let about = sources.iter().find(|s| s.id == warning.source_id);
                    if let Some(source) = about {
                        super::say_warning(&source.file_name, warning, out);
                        self.lying.push(source.kind);
                    }
                }
            }
            Err(e) => tracing::warn!(error = %e, "pages not looked at for those on their side"),
        }
    }

    /// The same for the document its images, prepared one by one, were made into.
    pub fn grouped(&self, source: &mut SourceFile) -> Result<(), EngineError> {
        if self.asked != EveryPage::default() {
            self.engine.prepare_every_page(source, &self.asked)?;
        }
        Ok(())
    }

    /// By how much the images are turned, clockwise.
    fn degrees(&self) -> Option<u32> {
        self.asked.turns.map(|turns| 90 * u32::from(turns))
    }

    /// Says what was done to the files' pages: file by file with `--json`, all together for a
    /// person, or that a double page can be read as two.
    pub fn say(&self, out: Out) {
        if out.json {
            for done in &self.done {
                out.say(
                    "",
                    json!({
                        "event": "pages_prepared",
                        "file": done.file,
                        "path": done.path,
                        "turn": done.turned,
                        "split": done.split,
                    }),
                );
            }
        }
        let mut words = Vec::new();
        let turned = self.done.iter().filter(|done| done.turned.is_some());
        let turned: u32 = turned.map(|done| done.pages).sum();
        match self.degrees().filter(|_| turned > 0) {
            None => {}
            Some(0) => words.push(format!("{turned} as photographed")),
            Some(degrees) => words.push(format!("{turned} turned {degrees}° clockwise")),
        }
        if self.asked.split && !self.done.is_empty() {
            words.push(match self.done.iter().map(|done| done.split.len()).sum() {
                0usize => "no double page to split".to_string(),
                split => format!("{split} double page(s) read as two"),
            });
        }
        if !words.is_empty() {
            out.note(format!("Pages: {}.", words.join(", ")));
        } else if self.double && !self.asked.split && self.task.splits_spreads() {
            out.note("--split-double-pages reads each double page as two.");
        }
        if !self.lying.is_empty() {
            let mut how = Vec::new();
            if self.lying.contains(&InputKind::Image) {
                how.push("--turn 90 or --turn 270 turns every image of a job");
            }
            if self.lying.contains(&InputKind::Pdf) {
                how.push("a PDF's pages are turned in a PDF editor");
            }
            out.note(format!(
                "Sideways: the lines run from top to bottom, and models misread such a page unless \
                 it is written so. To turn it, {}.",
                how.join("; ")
            ));
        }
    }

    /// A job was made of the pages as they are now: they stay so.
    pub fn keep(&mut self) {
        self.changed.clear();
    }
}

impl Drop for Prepared<'_> {
    fn drop(&mut self) {
        // The last first: a page changed twice had what it has to be given back the first time.
        for (source, before) in self.changed.drain(..).rev() {
            if let Err(e) = self.engine.save_preparations(&source, &before) {
                tracing::warn!(error = %e, "pages not put back as they were");
            }
        }
    }
}
