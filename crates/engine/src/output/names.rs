//! The names a job's files take: where each source writes its results and the name they start
//! from ([`OutputNames`]), and whether a new job's files carry its set-up's label so two jobs
//! never write over each other's ([`Engine::settle_labels`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use kalamu_core::file_names::FolderNames;
use kalamu_core::{Job, JobId, OutputDestination, SourceFile, SourceId, Task};

use crate::{Engine, EngineError};

impl Engine {
    /// Settles, before a new job is recorded, whether its files carry its set-up's label
    /// ([`kalamu_core::OutputSettings::labelled`]): a job of one set-up whose plain names
    /// another job still kept writes, or will write, for one of its sources takes its label, as
    /// a comparison does, so the two never write over each other's files (a Tesseract job then
    /// a LightOnOCR-3 job on one PDF, in the 1.10.0 test pass). The first job keeps its plain
    /// names; jobs already recorded never change theirs.
    ///
    /// Who writes a name is read from the store, every kept job's names worked out as its own
    /// writes work them out, never from a file being there: that file may be the researcher's
    /// own. `continues` is the job this one carries on (the sample whose rest it reads), whose
    /// names it may take over.
    pub(crate) fn settle_labels(
        &self,
        job: &mut Job,
        continues: Option<JobId>,
    ) -> Result<(), EngineError> {
        job.output.labelled = false;
        job.output.numbered = None;
        let names = OutputNames::of(job);
        let mine = |job: &Job| -> std::collections::HashSet<(String, String)> {
            job.sources
                .iter()
                .flat_map(|source| job.setups.iter().map(|s| names.base(job, source, &s.label)))
                .map(|(dir, base)| name_key(&dir, &base))
                .collect()
        };
        let plain = mine(job);
        if plain.is_empty() {
            return Ok(());
        }
        let taken = self.names_taken(job, continues)?;
        let meets =
            |names: &std::collections::HashSet<(String, String)>| !names.is_disjoint(&taken);
        if !meets(&plain) {
            return Ok(());
        }
        // A job of one set-up first takes its label, as a comparison has.
        if !job.is_comparison() {
            job.output.labelled = true;
            if !meets(&mine(job)) {
                return Ok(());
            }
        }
        // Its labelled names are another job's too: the first number that frees them all
        // (#396: a comparison wrote over the files of an earlier one of the same models).
        for n in 2.. {
            job.output.numbered = Some(n);
            if !meets(&mine(job)) {
                break;
            }
        }
        Ok(())
    }

    /// The names every other kept job writes, or will write, that could meet one of `job`'s,
    /// worked out as its own writes work them out; `continues`, the job a new one carries on,
    /// is left out, as its names may be taken over.
    ///
    /// Read lightly: which jobs there are from their own rows ([`JobStore::job_heads`], no
    /// piece counted), and only a job one of whose sources is named as one of this job's
    /// begins, or the other way round ([`Stems`]), is loaded whole. Every name a job writes
    /// begins with the name of one of its sources, so no other job's names can meet this one's.
    ///
    /// [`JobStore::job_heads`]: kalamu_core::JobStore::job_heads
    fn names_taken(
        &self,
        job: &Job,
        continues: Option<JobId>,
    ) -> Result<std::collections::HashSet<(String, String)>, EngineError> {
        let mut taken = std::collections::HashSet::new();
        let mine = Stems::of_job(job);
        let near: std::collections::HashSet<JobId> = self
            .store
            .job_sources()?
            .into_iter()
            .filter(|other| mine.meets(&other.names))
            .map(|other| other.job_id)
            .collect();
        for head in self.store.job_heads()? {
            if head.id == job.id || Some(head.id) == continues || !near.contains(&head.id) {
                continue;
            }
            let other = match self.store.job(head.id) {
                Ok(other) => other,
                // Deleted meanwhile: it writes nothing.
                Err(kalamu_core::StoreError::NotFound) => continue,
                Err(e) => return Err(e.into()),
            };
            let theirs = OutputNames::of(&other);
            for source in &other.sources {
                for setup in &other.setups {
                    let (dir, base) = theirs.base(&other, source, &setup.label);
                    taken.insert(name_key(&dir, &base));
                }
            }
        }
        Ok(taken)
    }
}

/// The names a job's sources start its files' names from, folded so that two names equal but
/// for case ([`name_key`]) begin with stems one of which begins the other.
struct Stems(Vec<String>);

impl Stems {
    fn of_job(job: &Job) -> Self {
        Self(
            job.sources
                .iter()
                .flat_map(|source| stems_of(&source.file_name))
                .collect(),
        )
    }

    /// Whether a job whose sources are named `names` (a file's name, a video's title) could
    /// write a name this job writes: one of its stems begins one of these, or is begun by it.
    fn meets(&self, names: &[String]) -> bool {
        names.iter().flat_map(|name| stems_of(name)).any(|theirs| {
            self.0
                .iter()
                .any(|mine| mine.starts_with(&theirs) || theirs.starts_with(mine.as_str()))
        })
    }
}

/// Both stems a source's name may give ([`place`]): the name whole (a video's title, a document
/// of pages' name) and without its extension, folded letter by letter. `to_lowercase` on a whole
/// name writes a capital sigma by what follows it, so a name and the same name with a label
/// after it could differ there: both sigmas are read as one here, which only ever keeps a job
/// that could have been left out.
fn stems_of(name: &str) -> [String; 2] {
    let fold = |s: &str| -> String {
        s.chars()
            .flat_map(char::to_lowercase)
            .map(|c| if c == 'ς' { 'σ' } else { c })
            .collect()
    };
    [fold(name), fold(&crate::source_stem(name, "result"))]
}

/// Where each source of a job writes its results, and the name they start from: the source's
/// own, numbered when an earlier source of the job would write under the same name in the same
/// folder. Worked out in one pass over the job's sources, once for all the writes that need
/// them, so writing a job's files grows with its sources and not with their square.
///
/// Two sources that would share a name in one folder (`scan.pdf` and `scan.tif`, or two
/// `scan.pdf` from different folders sent to one) would write over each other's files: the later
/// ones in the job are numbered, `scan (2)`, as Windows names copies. The numbered name is kept
/// too, so a later source whose own name is `scan (2)` is numbered again, `scan (2) (2)` (#238).
/// Windows ignores case, so the comparison does too ([`FolderNames`]). The names follow the
/// job's order of sources alone, so a job resumed or exported again names its files as the run
/// that first wrote them.
pub(crate) struct OutputNames {
    stems: HashMap<SourceId, (PathBuf, String)>,
}

impl OutputNames {
    /// The names of every source of the job.
    pub(crate) fn of(job: &Job) -> Self {
        Self::through(job, None)
    }

    /// The names of the job's sources up to this one: enough for its own files.
    pub(crate) fn of_source(job: &Job, source: SourceId) -> Self {
        Self::through(job, Some(source))
    }

    fn through(job: &Job, last: Option<SourceId>) -> Self {
        Self {
            stems: given(job, last).0,
        }
    }

    /// Where a source's results go and the name they share: its name in the job, with the
    /// set-up's label in comparison mode, and `.analysis`, `.contents`, `.corrected`,
    /// `.decision` or `.translated.` and the language's code after it so they never replace the
    /// transcription or extraction they read, the text file corrected, or a translation of the
    /// same text into another language.
    pub(crate) fn base(
        &self,
        job: &Job,
        source: &SourceFile,
        setup_label: &str,
    ) -> (PathBuf, String) {
        let (dir, stem) = match self.stems.get(&source.id) {
            Some((dir, stem)) => (dir.clone(), stem.clone()),
            // A source the job does not list: given a name after every source of the job.
            None => {
                let (dir, stem) = place(job, source);
                let (_, mut folders) = given(job, None);
                let stem = folders.entry(folder_key(&dir)).or_default().give(&stem, "");
                (dir, stem)
            }
        };
        let mut base = match job.output.numbered {
            Some(n) => format!("{stem}.{setup_label} ({n})"),
            None if job.is_comparison() || job.output.labelled => {
                format!("{stem}.{setup_label}")
            }
            None => stem,
        };
        match job.task {
            Task::Analysis => base.push_str(".analysis"),
            Task::Contents => base.push_str(".contents"),
            Task::TextCorrection => base.push_str(".corrected"),
            Task::Translation => {
                base.push_str(".translated");
                // A code is letters and hyphens (`fr`, `zh-hans`); anything else is left out of
                // a file name.
                let code: String = job
                    .settings
                    .languages
                    .codes()
                    .first()
                    .map(|c| c.as_str())
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect();
                if !code.is_empty() {
                    base.push('.');
                    base.push_str(&code);
                }
            }
            // A quick decision's table and answers never replace another task's files.
            Task::QuickDecision => base.push_str(".decision"),
            Task::TextExtraction | Task::AudioTranscription => {}
        }
        (dir, base)
    }
}

/// The folder and name each of the job's sources takes, up to `last`, and the names given in
/// each folder. Every place of a source listed twice takes a name, as it always did, so the
/// names after it stay those the job first wrote; the source keeps the name of its first place.
fn given(
    job: &Job,
    last: Option<SourceId>,
) -> (
    HashMap<SourceId, (PathBuf, String)>,
    HashMap<String, FolderNames>,
) {
    let mut folders: HashMap<String, FolderNames> = HashMap::new();
    let mut stems = HashMap::with_capacity(job.sources.len());
    for source in &job.sources {
        let (dir, stem) = place(job, source);
        let stem = folders.entry(folder_key(&dir)).or_default().give(&stem, "");
        stems.entry(source.id).or_insert((dir, stem));
        if last == Some(source.id) {
            break;
        }
    }
    (stems, folders)
}

/// Two folders are one when they are the same but for case.
fn folder_key(dir: &Path) -> String {
    dir.to_string_lossy().to_lowercase()
}

/// Two names meet when their folder and name are the same but for case.
fn name_key(dir: &Path, stem: &str) -> (String, String) {
    (folder_key(dir), stem.to_lowercase())
}

/// The folder a source's results go to, and the name they start from: the source's own.
fn place(job: &Job, source: &SourceFile) -> (PathBuf, String) {
    // Text frozen from an earlier result is kept in the app's data folder: its results go
    // beside the original it was read from.
    let beside = source
        .derived_from
        .as_ref()
        .map_or(source.path.as_str(), |d| d.original_path.as_str());
    let dir = match &job.output.destination {
        OutputDestination::BesideSources => Path::new(beside)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        OutputDestination::Folder(folder) => PathBuf::from(folder),
    };
    // A video's name is its title, and a document of pages its name, whose dots are not an
    // extension.
    let stem = if source.names_itself() {
        source.file_name.clone()
    } else {
        crate::source_stem(&source.file_name, "result")
    };
    (dir, stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stems(names: &[&str]) -> Stems {
        Stems(names.iter().flat_map(|n| stems_of(n)).collect())
    }

    #[test]
    fn a_job_is_near_when_a_stem_begins_another() {
        let mine = stems(&["Scan.v2.pdf"]);
        assert!(mine.meets(&["scan.pdf".into()]));
        assert!(mine.meets(&["SCAN.V2.extra.tif".into()]));
        assert!(!mine.meets(&["scar.pdf".into()]));
        assert!(!mine.meets(&[]));
        // A video's title, whose dots are no extension, is read whole too.
        assert!(stems(&["A talk. Part 2"]).meets(&["a talk. part 2.analysis".into()]));
    }

    #[test]
    fn every_pair_of_equal_names_is_near() {
        // `to_lowercase` writes a last capital sigma another way than one inside a name.
        let (plain, labelled) = ("ΟΔΟΣ", "ΟΔΟΣ.v2");
        assert_ne!(
            plain.to_lowercase(),
            labelled.to_lowercase()[..plain.to_lowercase().len()]
        );
        assert!(stems(&["ΟΔΟΣ.pdf"]).meets(&["οδος.v2.pdf".into()]));
        assert!(stems(&["οδοσ.v2.pdf"]).meets(&["ΟΔΟΣ.pdf".into()]));
    }
}
