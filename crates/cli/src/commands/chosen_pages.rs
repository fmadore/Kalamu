//! `run --pages` and `--bibliography-pages` (#664): the pages a job reads of each file, as New
//! job's *Pages* chooses them, and those of its bibliography, looked for in the text it has.

use std::ffi::OsString;
use std::path::Path;

use clap::Args;
use kalamu_core::{InputKind, PageRange, SourceFile, Task, page_ranges};
use kalamu_engine::{Engine, EngineError, NewJob};
use serde_json::json;

use crate::exit::CliError;
use crate::output::Out;

/// The pages to read of a run's files; of a library's volume, the pages to fetch.
#[derive(Args, Debug, Clone, Default)]
pub struct ChosenPages {
    /// Read only these pages: `24-31, 60`, of every file; or of one of them,
    /// `article.pdf=24-31`, and `article.pdf=all` for all of its pages; repeated for several
    /// files. With --library, fetch only these, by their place in the manifest.
    #[arg(long = "pages", value_name = "[FILE=]PAGES")]
    pages: Vec<String>,
    #[command(flatten)]
    bibliography: BibliographyPages,
}

/// The pages each publication prints its bibliography on, looked for.
#[derive(Args, Debug, Clone, Copy, Default)]
pub struct BibliographyPages {
    /// Read only the pages each file prints its bibliography on, looked for in the text it has:
    /// nothing is sent to find them, and --dry-run says which they are. A file where none is
    /// found, such as a scan without a text, is not read unless --pages gives its own.
    #[arg(long)]
    bibliography_pages: bool,
}

/// A file whose bibliography was not found, and why.
struct NotFound {
    path: String,
    why: &'static str,
}

/// `--pages` as typed: one choice for the files not named, and those named each with its own.
struct Typed<'t> {
    every: Option<&'t str>,
    each: Vec<(&'t str, &'t str)>,
}

impl BibliographyPages {
    /// Refused for a job that reads its files whole, whatever they are.
    pub(crate) fn check(self, engine: &Engine, new: &NewJob) -> Result<(), CliError> {
        let by_page = match new.task {
            Task::Analysis => engine.reads_by_page(new)?,
            task => task.reads_source(InputKind::Pdf) || task.reads_source(InputKind::Text),
        };
        if self.bibliography_pages && !by_page {
            return Err(CliError::Usage(format!(
                "--bibliography-pages is for a job that reads page by page (the references a \
                 publication cites, one row per entry, a text extraction), not for this {} job",
                new.task.as_str()
            )));
        }
        Ok(())
    }

    /// The words that ask the same of the `kalamu-cli` a `watch` starts for each reading.
    pub(crate) fn words(self) -> Option<OsString> {
        self.bibliography_pages
            .then(|| "--bibliography-pages".into())
    }
}

impl ChosenPages {
    /// The pages of a library's volume to fetch: a choice of files' pages names none here.
    pub(crate) fn of_volume(&self) -> Result<Option<&str>, CliError> {
        let typed = self.typed()?;
        match typed.each.first() {
            Some((file, _)) => Err(CliError::Usage(format!(
                "--pages {file}=…: with --library there is one volume: give its pages alone"
            ))),
            None => Ok(typed.every),
        }
    }

    fn typed(&self) -> Result<Typed<'_>, CliError> {
        let mut typed = Typed {
            every: None,
            each: Vec::new(),
        };
        for choice in &self.pages {
            // The last `=`: a file's name may hold one, a list of pages never does.
            match choice.rsplit_once('=') {
                Some((file, pages)) => typed.each.push((file.trim(), pages.trim())),
                None if typed.every.is_some() => {
                    return Err(CliError::Usage(
                        "--pages was given twice with no file: write the pages together, `3-5, \
                         8`, or name the file each is of, `article.pdf=3-5`"
                            .into(),
                    ));
                }
                None => typed.every = Some(choice.trim()),
            }
        }
        if typed.every.is_some() && self.bibliography.bibliography_pages {
            return Err(CliError::Usage(
                "--bibliography-pages looks for the pages, and --pages gives them for every \
                 file: name the file yours are of, `article.pdf=24-31`"
                    .into(),
            ));
        }
        Ok(typed)
    }

    /// Chooses the pages the files of `new` are read on, and says which. A file whose
    /// bibliography was looked for and not found is not read whole without a word: the job is
    /// refused; or, `leaving_out` those as a folder read again for what is new in it leaves out a
    /// file that cannot be read, it is taken out and said. How many were.
    pub(crate) fn apply(
        &self,
        engine: &Engine,
        new: &mut NewJob,
        leaving_out: bool,
        out: Out,
    ) -> Result<usize, CliError> {
        self.bibliography.check(engine, new)?;
        let not_found = self.choose(engine, &mut new.sources, out)?;
        if !leaving_out && let Some(refused) = NotFound::refused(&not_found) {
            return Err(refused);
        }
        for file in &not_found {
            super::say_not_read(&file.path, file.why, out);
        }
        let found = |source: &SourceFile| !not_found.iter().any(|file| file.path == source.path);
        new.sources.retain(found);
        Ok(not_found.len())
    }

    /// Chooses the pages of `sources`, those named first, then says which are read of each; the
    /// files whose bibliography was looked for and not found are left as they are and given back.
    fn choose(
        &self,
        engine: &Engine,
        sources: &mut [SourceFile],
        out: Out,
    ) -> Result<Vec<NotFound>, CliError> {
        let typed = self.typed()?;
        let mut given = vec![typed.every; sources.len()];
        for (file, pages) in &typed.each {
            given[named(sources, file)?] = Some(pages);
        }
        let mut not_found = Vec::new();
        for (source, given) in sources.iter_mut().zip(given) {
            match given {
                Some(pages) => {
                    source.chosen_pages = read(source, pages)?;
                    say(source, None, out);
                }
                None if self.bibliography.bibliography_pages => {
                    let printed = engine.bibliography_pages(source)?;
                    if printed.pages.is_empty() {
                        not_found.push(NotFound {
                            path: source.path.clone(),
                            why: if printed.without_text {
                                "it has no text to look for its bibliography in"
                            } else {
                                "no bibliography was found in its text"
                            },
                        });
                        continue;
                    }
                    source.chosen_pages = printed.pages;
                    say(source, Some(&printed.headings), out);
                }
                None => {}
            }
        }
        Ok(not_found)
    }
}

impl NotFound {
    /// Refused for a run told its files one by one: nothing is made until each has its pages.
    fn refused(files: &[Self]) -> Option<CliError> {
        let first = files.first()?;
        let named: Vec<String> = files
            .iter()
            .map(|file| format!("{}: {}", file.name(), file.why))
            .collect();
        Some(CliError::Usage(format!(
            "{}. Give the pages of each with --pages \"{}=24-31\", or \"{1}=all\" for all of them",
            named.join("; "),
            first.name()
        )))
    }

    fn name(&self) -> String {
        super::given::file_name(&self.path)
    }
}

/// Which of the sources is called `asked`, by its name (any case) or its path.
fn named(sources: &[SourceFile], asked: &str) -> Result<usize, CliError> {
    let path = crate::session::resolve(Path::new(asked));
    let wanted = asked.to_lowercase();
    let is = |source: &SourceFile| {
        source.file_name.to_lowercase() == wanted || Path::new(&source.path) == path
    };
    let found: Vec<usize> = (0..sources.len()).filter(|at| is(&sources[*at])).collect();
    match found.as_slice() {
        [at] => Ok(*at),
        [] => Err(CliError::NotFound(format!(
            "--pages {asked}=…: no file of this name is read"
        ))),
        _ => Err(CliError::Usage(format!(
            "--pages {asked}=…: several files have this name: give its whole path"
        ))),
    }
}

/// The pages typed for a file; none, for every page, from `all`.
fn read(source: &SourceFile, pages: &str) -> Result<Vec<PageRange>, CliError> {
    if pages.eq_ignore_ascii_case("all") {
        return Ok(Vec::new());
    }
    page_ranges::read(pages, source.page_count).map_err(|pages| {
        let file = source.file_name.clone();
        CliError::Usage(EngineError::ChosenPages { file, pages }.to_string())
    })
}

/// Which pages of a file are read, and the headings its bibliography was found by.
fn say(source: &SourceFile, headings: Option<&[String]>, out: Out) {
    if source.chosen_pages.is_empty() && headings.is_none() {
        return;
    }
    let pages = page_ranges::written(&source.chosen_pages);
    let of = source.page_count.map(|count| format!(" of {count}"));
    let under = headings.map(|headings| match headings {
        [] => ", its bibliography".to_string(),
        some => format!(", its bibliography (“{}”)", some.join("”, “")),
    });
    out.say(
        format!(
            "{}: pages {pages}{}{}",
            source.file_name,
            of.unwrap_or_default(),
            under.unwrap_or_default()
        ),
        json!({
            "event": "pages_chosen",
            "file": source.file_name,
            "path": source.path,
            "pages": pages,
            "of": source.page_count,
            "bibliography": headings.is_some(),
            "headings": headings.unwrap_or_default(),
        }),
    );
}
