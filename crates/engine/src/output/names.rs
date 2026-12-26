//! The names a job's files take: where each source writes its results and the name they start
//! from ([`OutputNames`]), and whether its files carry its set-up's label, so no two jobs write
//! over each other's files and none over a file of the researcher's
//! ([`Engine::settle_labels`], [`Engine::settle_opened`]).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use kalamu_core::file_names::{FolderNames, folded, is_one};
use kalamu_core::{
    Job, JobId, JobStore, OutputDestination, Setup, SourceFile, SourceId, StoreError, Task,
};

use super::result_path;
use super::there::{PROVENANCE, There, ends, formats};
use crate::{Engine, EngineError};

impl Engine {
    /// Settles, before a new job is recorded, whether its files carry its set-up's label
    /// ([`kalamu_core::OutputSettings::labelled`]). A job of one set-up takes its label, as a
    /// comparison does, when its plain names are not free for one of its sources:
    ///
    /// - another job still kept writes them, or will (a Tesseract job then a LightOnOCR-3 job on
    ///   one PDF, in the 1.10.0 test pass). The first job keeps its plain names; jobs already
    ///   recorded never change theirs. Who writes a name is read from the store, every kept
    ///   job's names worked out as its own writes work them out;
    /// - a file already there has one of them that no job wrote, or that was changed since: it
    ///   is the researcher's ([`There`]).
    ///
    /// `continues` is the job this one carries on (the sample whose rest it reads), whose names
    /// it may take over.
    pub(crate) fn settle_labels(
        &self,
        job: &mut Job,
        continues: Option<JobId>,
    ) -> Result<(), EngineError> {
        job.output.labelled = false;
        job.output.numbered = None;
        Ok(Taken::of(&*self.store)?.settle(job, &|other| Some(other) == continues)?)
    }

    /// Settles the names of the jobs a project file brought, recorded with those settled where
    /// they were made, against what this computer has: a job whose names another job kept here
    /// writes, or a file of the researcher's has, takes others as a new job does. Among
    /// themselves they were settled there, and stay as they are.
    pub fn settle_opened(&self, opened: &[JobId]) -> Result<(), StoreError> {
        let among: HashSet<JobId> = opened.iter().copied().collect();
        let mut taken = Taken::of(&*self.store)?;
        for id in opened {
            let mut job = self.store.job(*id)?;
            if taken.are(&job, &|other| among.contains(&other))? {
                taken.settle(&mut job, &|_| false)?;
                self.store.set_job_output(*id, &job.output)?;
                taken.names.remove(id);
            }
        }
        Ok(())
    }
}

/// A folder and the name of a file in it, as two are set against each other: they meet when both
/// are the same but for case.
type Name = (String, String);

/// What is in the way of a job's names: those every other job kept writes, or will write, and
/// the files already there.
///
/// Read lightly: which jobs there are, and what their sources are called, from their own rows
/// ([`JobStore::job_heads`], [`JobStore::job_sources`], no piece counted); and only a job one of
/// whose sources is named as one of the job's begins, or the other way round ([`Stems`]), is
/// loaded whole, once. Every name a job writes begins with the name of one of its sources, so no
/// other job's names can meet this one's.
struct Taken<'a> {
    store: &'a dyn JobStore,
    jobs: Vec<(JobId, Stems)>,
    /// The names of the jobs loaded so far.
    names: HashMap<JobId, HashSet<Name>>,
    there: There,
}

impl<'a> Taken<'a> {
    fn of(store: &'a dyn JobStore) -> Result<Self, StoreError> {
        let kept: HashSet<JobId> = store.job_heads()?.into_iter().map(|h| h.id).collect();
        let jobs = store
            .job_sources()?
            .into_iter()
            .filter(|job| kept.contains(&job.job_id))
            .map(|job| (job.job_id, Stems::of(&job.names)))
            .collect();
        Ok(Self {
            store,
            jobs,
            names: HashMap::new(),
            there: There::default(),
        })
    }

    /// Gives `job` names that are free: those it has, then its label, as a comparison has, then
    /// the first number that frees them all (#396: a comparison wrote over the files of an
    /// earlier one of the same models). A job for which `aside` holds may share them.
    fn settle(&mut self, job: &mut Job, aside: &dyn Fn(JobId) -> bool) -> Result<(), StoreError> {
        if !self.are(job, aside)? {
            return Ok(());
        }
        if !job.is_comparison() {
            job.output.labelled = true;
            job.output.numbered = None;
            if !self.are(job, aside)? {
                return Ok(());
            }
        }
        for n in 2.. {
            job.output.numbered = Some(n);
            if !self.are(job, aside)? {
                break;
            }
        }
        Ok(())
    }

    /// Whether one of the job's names is taken, by another job for which `aside` does not hold
    /// or by a file of the researcher's.
    fn are(&mut self, job: &Job, aside: &dyn Fn(JobId) -> bool) -> Result<bool, StoreError> {
        let written = OutputNames::of(job);
        let names = names_of(job, &written);
        let mine = Stems::of_job(job);
        for (id, theirs) in &self.jobs {
            if *id == job.id || aside(*id) || !mine.meets(theirs) {
                continue;
            }
            if !self.names.contains_key(id) {
                let theirs = match self.store.job(*id) {
                    Ok(other) => names_of(&other, &OutputNames::of(&other)),
                    // Deleted meanwhile: it writes nothing.
                    Err(StoreError::NotFound) => HashSet::new(),
                    Err(e) => return Err(e),
                };
                self.names.insert(*id, theirs);
            }
            if self.names.get(id).is_some_and(|n| !names.is_disjoint(n)) {
                return Ok(true);
            }
        }
        Ok(self.there.keeps(job, &written))
    }
}

/// Every file a job writes, named as its own writes name them ([`files`]).
fn names_of(job: &Job, names: &OutputNames) -> HashSet<Name> {
    let mut out = HashSet::new();
    for source in &job.sources {
        for setup in &job.setups {
            let (dir, base) = names.base(job, source, &setup.label);
            let folder = folder_key(&dir);
            out.extend(files(job, setup, source, &dir, &base).map(|file| (folder.clone(), file)));
        }
    }
    out
}

/// The files a job writes for a source under a set-up from this name, each by its whole name
/// folded: one for each of its formats, those a table writes beside it, and the record written
/// with them. Two names files start from can differ where the files' own do not: the record of
/// `scan` and the `.json` of `scan.provenance` are both `scan.provenance.json`.
///
/// A format written page by page is left out: its pages' names (`scan.p0001.page.xml`) are
/// another's only when both start from one name, and then their records' are too.
fn files<'a>(
    job: &'a Job,
    setup: &'a Setup,
    source: &'a SourceFile,
    dir: &'a Path,
    base: &'a str,
) -> impl Iterator<Item = String> + 'a {
    formats(job)
        .filter(|format| !format.per_page())
        .flat_map(|format| ends(format, setup))
        .map(move |end| result_path(dir, base, &end, &source.path))
        .chain([dir.join(format!("{base}.{PROVENANCE}"))])
        .filter_map(|path| Some(folded(&path.file_name()?.to_string_lossy())))
}

/// The names a job's sources start its files' names from, folded so that two names equal but
/// for case begin with stems one of which begins the other.
struct Stems(Vec<String>);

impl Stems {
    /// Those of sources called `names`: a file's name, a video's title.
    fn of(names: &[String]) -> Self {
        Self(names.iter().flat_map(|name| stems_of(name)).collect())
    }

    fn of_job(job: &Job) -> Self {
        Self(
            job.sources
                .iter()
                .flat_map(|source| stems_of(&source.file_name))
                .collect(),
        )
    }

    /// Whether two jobs whose sources give these could write one name: a stem of one begins a
    /// stem of the other.
    fn meets(&self, theirs: &Self) -> bool {
        theirs.0.iter().any(|theirs| {
            self.0
                .iter()
                .any(|mine| mine.starts_with(theirs) || theirs.starts_with(mine.as_str()))
        })
    }
}

/// Both stems a source's name may give ([`place`]): the name whole (a video's title, a document
/// of pages' name) and without its extension, folded letter by letter ([`folded`]), so a name
/// and the same name with a label after it never differ before the label.
fn stems_of(name: &str) -> [String; 2] {
    [folded(name), folded(&crate::source_stem(name, "result"))]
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
/// So is a later source one of whose files, by its whole name, is one of an earlier source's
/// ([`files`]). Windows ignores case, so the comparison does too ([`FolderNames`]). The names
/// follow the job's order of sources alone, so a job resumed or exported again names its files
/// as the run that first wrote them.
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
                let (_, mut folders) = given(job, None);
                let (dir, stem) = place(job, source);
                let folder = folders.entry(folder_key(&dir)).or_default();
                let stem = folder.give(job, source, &dir, &stem);
                (dir, stem)
            }
        };
        let base = base(job, &stem, setup_label);
        (dir, base)
    }
}

/// The name a source's files start from under a set-up, from the one the source took in the job
/// ([`OutputNames::base`]).
fn base(job: &Job, stem: &str, setup_label: &str) -> String {
    let mut base = match job.output.numbered {
        Some(n) => format!("{stem}.{setup_label} ({n})"),
        None if job.is_comparison() || job.output.labelled => format!("{stem}.{setup_label}"),
        None => stem.to_string(),
    };
    match job.task {
        Task::Analysis => base.push_str(".analysis"),
        Task::Contents => base.push_str(".contents"),
        Task::TextCorrection => base.push_str(".corrected"),
        Task::Translation => {
            base.push_str(".translated");
            // A code is letters and hyphens (`fr`, `zh-hans`); anything else is left out of a
            // file name.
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
    // A video's title and a set-up's label come from the job's record: a name in this folder,
    // never a way out of it.
    if !is_one(&base) {
        base = base.replace(['/', '\\', ':'], "-");
    }
    base
}

/// The names given so far in one folder: those the sources' files start from, and the files' own.
#[derive(Default)]
struct Folder {
    stems: FolderNames,
    files: HashSet<String>,
}

impl Folder {
    /// Gives a source of the job the first of `stem`, `stem (2)`… that no earlier one took and
    /// under which none of its files is an earlier one's, and keeps it with its files.
    fn give(&mut self, job: &Job, source: &SourceFile, dir: &Path, stem: &str) -> String {
        let mut own: HashSet<String> = HashSet::new();
        let given = self.stems.give_where(stem, "", |stem| {
            own = job
                .setups
                .iter()
                .flat_map(|setup| {
                    let base = base(job, stem, &setup.label);
                    files(job, setup, source, dir, &base).collect::<Vec<_>>()
                })
                .collect();
            own.is_disjoint(&self.files)
        });
        self.files.extend(own);
        given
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
    HashMap<String, Folder>,
) {
    let mut folders: HashMap<String, Folder> = HashMap::new();
    let mut stems = HashMap::with_capacity(job.sources.len());
    for source in &job.sources {
        let (dir, stem) = place(job, source);
        let folder = folders.entry(folder_key(&dir)).or_default();
        let stem = folder.give(job, source, &dir, &stem);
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

/// The folder a source's results go to, and the name they start from: the source's own.
fn place(job: &Job, source: &SourceFile) -> (PathBuf, String) {
    // Text Kalamu froze is kept in the app's data folder: its results go beside the original it
    // was made from.
    let dir = match &job.output.destination {
        OutputDestination::BesideSources => Path::new(source.original_path())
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
        assert!(mine.meets(&stems(&["scan.pdf"])));
        assert!(mine.meets(&stems(&["SCAN.V2.extra.tif"])));
        assert!(!mine.meets(&stems(&["scar.pdf"])));
        assert!(!mine.meets(&stems(&[])));
        // A video's title, whose dots are no extension, is read whole too.
        assert!(stems(&["A talk. Part 2"]).meets(&stems(&["a talk. part 2.analysis"])));
    }

    #[test]
    fn every_pair_of_equal_names_is_near() {
        // `to_lowercase` writes a last capital sigma another way than one inside a name.
        let (plain, labelled) = ("ΟΔΟΣ", "ΟΔΟΣ.v2");
        assert_ne!(
            plain.to_lowercase(),
            labelled.to_lowercase()[..plain.to_lowercase().len()]
        );
        assert!(stems(&["ΟΔΟΣ.pdf"]).meets(&stems(&["οδος.v2.pdf"])));
        assert!(stems(&["οδοσ.v2.pdf"]).meets(&stems(&["ΟΔΟΣ.pdf"])));
    }
}
