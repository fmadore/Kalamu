//! The files already where a job would write. A file no job of Kalamu's wrote is the
//! researcher's, a transcription of their own beside the scan for one, and so is one of Kalamu's
//! they changed since: its name is taken, as another job's is ([`super::names`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use kalamu_core::file_names::folded;
use kalamu_core::{ExportFormat, Job, Setup, SourceFile};

use super::OutputNames;

/// The end of the name of the file every job writes with its results, the last of them.
pub(super) const PROVENANCE: &str = "provenance.json";

/// How the names of the tables written beside a table end, before its own extension: an
/// analysis's quotations, and its entries joined over the page breaks.
pub(super) const QUOTATIONS: &str = "quotations";
pub(super) const JOINED: &str = "joined";

/// How much later than its `provenance.json` a file may say it was last changed and still be as
/// the job wrote it: some disks keep the time to two seconds, and a copy may round one file's up.
const ROUNDED: Duration = Duration::from_secs(2);

/// The ends of the names of the files a format writes under a set-up, after the base and a dot:
/// its own, and those a table writes beside it (its quotations, when the analysis cites the
/// text; its entries joined over the page breaks, when records are read with the page before).
/// A format written page by page has a file for each ([`ExportFormat::page_suffix`]).
pub(super) fn ends(format: ExportFormat, setup: &Setup) -> Vec<String> {
    let own = format.extension();
    let mut ends = vec![own.to_string()];
    for (beside, written) in [
        (QUOTATIONS, crate::cited::cites(setup)),
        (JOINED, setup.options.page_before),
    ] {
        if format.is_table() && written {
            ends.push(format!("{beside}.{own}"));
        }
    }
    ends
}

/// Whether the job writes, under this set-up, a file whose name ends so after its base and a
/// dot.
fn writes(job: &Job, setup: &Setup, end: &str) -> bool {
    // The name a result takes when the plain one is its own source's.
    let end = end.strip_prefix("kalamu.").unwrap_or(end);
    job.output.formats.iter().any(|format| {
        kalamu_export::exporter(*format).is_some_and(|e| e.supports(job.task))
            && if format.per_page() {
                format.page_of_suffix(end).is_some()
            } else {
                ends(*format, setup).iter().any(|e| e == end)
            }
    })
}

/// A file that stands in a folder.
#[derive(Debug)]
struct Standing {
    path: PathBuf,
    /// When it was last changed; `None` for what is not a file, or does not say.
    changed: Option<SystemTime>,
}

/// The files of the folders jobs write into. Each folder is read once, when it is first asked
/// about, rather than the system asked for every name of every source; one that is not there, or
/// cannot be read, holds nothing.
#[derive(Debug, Default)]
pub(super) struct There {
    folders: HashMap<PathBuf, BTreeMap<String, Standing>>,
}

impl There {
    /// Whether a file of the researcher's has a name the job would write. Another source of the
    /// job is always one; the source read never is, as its results take another name beside it
    /// ([`super::write_format`]).
    pub fn keeps(&mut self, job: &Job, names: &OutputNames) -> bool {
        let sources = sources_of(job);
        job.sources.iter().any(|source| {
            job.setups.iter().any(|setup| {
                let (files, provenance) = self.under(job, names, source, setup);
                files.iter().any(|file| {
                    sources.contains(&key(&file.path))
                        || !provenance.is_some_and(|p| wrote(file, p))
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
        let (files, _) = self.under(job, names, source, setup);
        files.iter().map(|file| file.path.clone()).collect()
    }

    /// The files standing under a name the job would write for `source` under `setup`, but the
    /// source itself, and the `provenance.json` beside them.
    fn under(
        &mut self,
        job: &Job,
        names: &OutputNames,
        source: &SourceFile,
        setup: &Setup,
    ) -> (Vec<&Standing>, Option<&Standing>) {
        let (dir, base) = names.base(job, source, &setup.label);
        let folder = self.folders.entry(dir).or_insert_with_key(|dir| read(dir));
        let base = format!("{}.", folded(&base));
        let files = folder
            .range(base.clone()..)
            .take_while(|(name, _)| name.starts_with(&base))
            .filter(|(name, _)| writes(job, setup, &name[base.len()..]))
            .map(|(_, file)| file)
            .filter(|file| key(&file.path) != folded(&source.path))
            .collect();
        (files, folder.get(&format!("{base}{PROVENANCE}")))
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

/// Whether a job wrote this file and nobody changed it since: the `provenance.json` it writes
/// last, with its results, is there and no older.
fn wrote(file: &Standing, provenance: &Standing) -> bool {
    match (file.changed, provenance.changed) {
        (Some(file), Some(provenance)) => file <= provenance + ROUNDED,
        _ => false,
    }
}

fn read(dir: &Path) -> BTreeMap<String, Standing> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return BTreeMap::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| {
            let changed = entry
                .metadata()
                .ok()
                .filter(std::fs::Metadata::is_file)
                .and_then(|m| m.modified().ok());
            let standing = Standing {
                path: entry.path(),
                changed,
            };
            (folded(&entry.file_name().to_string_lossy()), standing)
        })
        .collect()
}
