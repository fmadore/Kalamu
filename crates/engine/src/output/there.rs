//! The files already where a job would write. A file no job of Kalamu's wrote is the
//! researcher's, a transcription of their own beside the scan for one, and so is one of Kalamu's
//! they changed since: its name is taken, as another job's is ([`super::names`]). A job's files
//! are known by the record written with them, which lists each and its fingerprint
//! ([`Record::wrote`]), never by their dates: a file of the researcher's can be older than the
//! record beside it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use kalamu_core::file_names::folded;
use kalamu_core::{ExportFormat, Job, Setup, SourceFile, Task};

use super::OutputNames;
use super::written::Record;

/// The end of the name of the file every job writes with its results, the last of them.
pub(super) const PROVENANCE: &str = "provenance.json";

/// How the names of the tables written beside a table end, before its own extension: an
/// analysis's quotations and the answers none shows, and records' entries joined over the page
/// breaks.
const QUOTATIONS: &str = "quotations";
const EXCEPTIONS: &str = "exceptions";
const JOINED: &str = "joined";
pub(super) const BESIDE: [&str; 3] = [QUOTATIONS, EXCEPTIONS, JOINED];

/// The ends of the names of the files a format writes under a set-up, after the base and a dot:
/// its own, and those a table writes beside it (its quotations and the answers none shows, when
/// the analysis cites the text; its entries joined over the page breaks, when records are read
/// with the page before).
/// A format written page by page has a file for each ([`ExportFormat::page_suffix`]).
pub(super) fn ends(format: ExportFormat, setup: &Setup) -> Vec<String> {
    let own = format.extension();
    let mut ends = vec![own.to_string()];
    let cites = crate::cited::cites(setup);
    for (beside, written) in [
        (QUOTATIONS, cites),
        (EXCEPTIONS, cites),
        (
            JOINED,
            // A bibliography's table has its entries joined already.
            setup.options.page_before && !crate::references::of_bibliography(&setup.prompt),
        ),
    ] {
        if format.is_table() && written {
            ends.push(format!("{beside}.{own}"));
        }
    }
    ends
}

/// The formats a job writes, those its task has.
pub(super) fn formats(job: &Job) -> impl Iterator<Item = ExportFormat> + '_ {
    let has = |format: &ExportFormat, task: Task| {
        kalamu_export::exporter(*format).is_some_and(|e| e.supports(task))
    };
    let formats = job.output.formats.iter().copied();
    formats.filter(move |format| has(format, job.task))
}

/// Whether the job writes, under this set-up, a file whose name ends so after its base and a
/// dot.
fn writes(job: &Job, setup: &Setup, end: &str) -> bool {
    // The name a result takes when the plain one is its own source's.
    let end = end.strip_prefix("kalamu.").unwrap_or(end);
    formats(job).any(|format| {
        if format.per_page() {
            format.page_of_suffix(end).is_some()
        } else {
            ends(format, setup).iter().any(|e| e == end)
        }
    })
}

/// What stands in a folder under the names of a job's files.
#[derive(Default)]
struct Standing<'a> {
    /// Under those of its results.
    results: Vec<&'a Path>,
    /// Under that of the record written with them.
    record: Option<&'a Path>,
}

/// The files of the folders jobs write into. Each folder is read once, when it is first asked
/// about, rather than the system asked for every name of every source; one that is not there, or
/// cannot be read, holds nothing.
#[derive(Debug, Default)]
pub(super) struct There {
    /// Each folder's files by their names, folded: several of one name where a system tells
    /// `Scan.txt` from `scan.txt`.
    folders: HashMap<PathBuf, BTreeMap<String, Vec<PathBuf>>>,
}

impl There {
    /// Whether a file of the researcher's has a name the job would write. Another source of the
    /// job is always one; the source read never is, as its results take another name beside it
    /// ([`super::result_path`]).
    pub fn keeps(&mut self, job: &Job, names: &OutputNames) -> bool {
        let sources = sources_of(job);
        job.sources.iter().any(|source| {
            job.setups.iter().any(|setup| {
                let standing = self.under(job, names, source, setup);
                // Read only when something stands there, and its files only up to the first that
                // is not the job's: most new jobs find nothing.
                let record = standing.record.map(Record::read);
                // Under the record's own name, a file that is no record: another document's
                // result (`scan.provenance.pdf`'s, for a job on `scan.pdf`), or the researcher's.
                matches!(record, Some(None))
                    || standing.results.iter().any(|file| {
                        sources.contains(&key(file))
                            || !record.iter().flatten().any(|record| record.wrote(file))
                    })
            })
        })
    }

    /// The files standing under a name the job would write for `source` under `setup`, by their
    /// paths: what a copy of its results would replace ([`Engine::export_to`]).
    ///
    /// [`Engine::export_to`]: crate::Engine::export_to
    pub fn standing(
        &mut self,
        job: &Job,
        names: &OutputNames,
        source: &SourceFile,
        setup: &Setup,
    ) -> Vec<PathBuf> {
        let standing = self.under(job, names, source, setup);
        standing
            .results
            .into_iter()
            .map(Path::to_path_buf)
            .collect()
    }

    /// The files standing under a name the job would write for `source` under `setup`, but the
    /// source itself.
    fn under(
        &mut self,
        job: &Job,
        names: &OutputNames,
        source: &SourceFile,
        setup: &Setup,
    ) -> Standing<'_> {
        let (dir, base) = names.base(job, source, &setup.label);
        let folder = self.folders.entry(dir).or_insert_with_key(|dir| read(dir));
        let base = format!("{}.", folded(&base));
        let mut standing = Standing::default();
        for (name, files) in folder.range(base.clone()..) {
            let Some(end) = name.strip_prefix(&base) else {
                break;
            };
            if end == PROVENANCE {
                standing.record = files.first().map(PathBuf::as_path);
            } else if writes(job, setup, end) {
                let others = files.iter().filter(|f| key(f) != folded(&source.path));
                standing.results.extend(others.map(PathBuf::as_path));
            }
        }
        standing
    }
}

/// The files the job reads, each as [`key`] gives it.
pub(super) fn sources_of(job: &Job) -> HashSet<String> {
    job.sources.iter().map(|s| folded(&s.path)).collect()
}

/// A path as two are set against each other: the same but for case.
pub(super) fn key(path: &Path) -> String {
    folded(&path.to_string_lossy())
}

fn read(dir: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    let mut files: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = folded(&entry.file_name().to_string_lossy());
        files.entry(name).or_default().push(entry.path());
    }
    files
}
