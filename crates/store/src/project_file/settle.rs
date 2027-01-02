//! What a project file's records name on this computer: the files its documents and jobs read,
//! the folders results go to, the names they start from, the addresses of its videos. The file
//! was written on another computer, or by hand, so each is settled here, in one place, before
//! any is put in the store:
//!
//! - a file the project file carried is where it was written;
//! - one that stands at its path here, of the size recorded, stays there, as does a path whose
//!   folder this computer does not have (a drive not plugged in, the other system's), so that a
//!   project coming back finds its files again;
//! - any other takes a place in the project's own folder, where nothing is: its document shows
//!   as missing, its folders and its name still said, until the researcher says where the file
//!   is. A path on another computer than the one the project file was opened from is one of
//!   them, and is never asked for, as asking is already telling that computer who asks.
//!
//! What a record says of a file is kept for what it is, never trusted: its fingerprint must be
//! one, and the day it was last changed is forgotten, so its bytes are read again before a job
//! uses them.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use kalamu_core::dictionary::ProposalRequest;
use kalamu_core::file_names::FolderNames;
use kalamu_core::fingerprint::is_sha256;
use kalamu_core::project_file as pf;
use kalamu_core::{
    InputKind, Job, OutputDestination, ProjectFileError, Setup, Snapshot, SourceFile, file_names,
    ordered, youtube,
};
use rusqlite::Connection;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::readable::refused;

/// The folder, in the project's own, of the paths this computer does not have.
pub(super) const ELSEWHERE: &str = "elsewhere";
/// The folder, in the project's own, of the results whose folder is not one of this computer's.
pub(super) const RESULTS: &str = "results";
/// How the name of the file every job writes with its results ends: what a folder of Kalamu's
/// results is known by.
const WRITTEN_WITH_RESULTS: &str = ".provenance.json";

/// What a path is here, and whether the file it names stands at it.
#[derive(Debug, Clone)]
struct Place {
    here: String,
    stands: bool,
}

/// The records' paths, each settled once: a path means the same in every record.
#[derive(Debug)]
pub(super) struct Settled {
    /// The project's own folder.
    root: PathBuf,
    /// The computer the project file was opened from, when it is not this one.
    opened_from: Option<String>,
    /// The files the project file carried, by their paths there: where each is written here.
    written: HashMap<String, String>,
    places: HashMap<String, Place>,
    /// The folders results go to, and the names given to those in the project's own.
    results: HashMap<String, String>,
    results_named: FolderNames,
    /// Whether this computer has a folder, asked once: a drive that is gone answers slowly.
    folders: HashMap<String, bool>,
    /// The frozen texts and jobs the records name and the file does not hold.
    strays: BTreeSet<String>,
}

/// The records that name files, in the tables and columns they are kept in.
const RECORDS: [(&str, &str); 4] = [
    ("documents", "source"),
    ("jobs", "data"),
    ("snapshots", "data"),
    ("dictionary_requests", "data"),
];

/// One of the [`RECORDS`], read as what it is.
enum Record {
    Document(Box<SourceFile>),
    Job(Box<Job>),
    Snapshot(Box<Snapshot>),
    Request(Box<ProposalRequest>),
}

fn unreadable(e: serde_json::Error) -> ProjectFileError {
    ProjectFileError::Damaged(e.to_string())
}

impl Record {
    /// The record a cell holds; `None` when its column holds no record that names a file. One
    /// that would not be read again as this computer writes it is refused: a number too large
    /// for its field is read as infinite, and written as none.
    fn read(table: &str, column: &str, text: &str) -> Result<Option<Self>, ProjectFileError> {
        fn read<T: DeserializeOwned + Serialize>(text: &str) -> Result<Box<T>, ProjectFileError> {
            let record: T = serde_json::from_str(text).map_err(unreadable)?;
            let written = serde_json::to_string(&record).map_err(unreadable)?;
            serde_json::from_str(&written)
                .map(Box::new)
                .map_err(unreadable)
        }
        if !RECORDS.contains(&(table, column)) {
            return Ok(None);
        }
        Ok(match table {
            "documents" => Some(Self::Document(read(text)?)),
            "jobs" => Some(Self::Job(read(text)?)),
            "snapshots" => Some(Self::Snapshot(read(text)?)),
            "dictionary_requests" => Some(Self::Request(read(text)?)),
            _ => None,
        })
    }

    fn sources(&self) -> &[SourceFile] {
        match self {
            Self::Document(source) => std::slice::from_ref(source),
            Self::Job(job) => &job.sources,
            Self::Snapshot(snapshot) => snapshot.original_source.as_slice(),
            Self::Request(_) => &[],
        }
    }

    /// The originals it names beside its sources: those its results are written beside.
    fn originals(&self) -> Vec<&str> {
        let mut named: Vec<&str> = self
            .sources()
            .iter()
            .flat_map(|source| {
                let frozen = source.derived_from.as_ref().map(|d| &d.original_path);
                frozen.into_iter().chain(&source.origin_path)
            })
            .map(String::as_str)
            .collect();
        if let Self::Snapshot(snapshot) = self {
            named.push(&snapshot.original_path);
        }
        named
    }
}

impl Settled {
    /// Reads every record of the file once: what it holds is what it may hold, or the file is
    /// refused, and every path it names is given its place. `from` is the project file as the
    /// researcher chose it, `root` the project's own folder, `written` where each file it
    /// carries goes.
    pub fn of(
        file: &Connection,
        from: &Path,
        root: &Path,
        written: HashMap<String, String>,
    ) -> Result<Self, ProjectFileError> {
        let mut settled = Self {
            root: root.to_path_buf(),
            opened_from: server(&from.to_string_lossy()).filter(|s| !s.is_empty()),
            written,
            places: HashMap::new(),
            results: HashMap::new(),
            results_named: FolderNames::new(),
            folders: HashMap::new(),
            strays: BTreeSet::new(),
        };
        let (texts, jobs) = (ids(file, "snapshots")?, ids(file, "jobs")?);
        // Files first, each by its own path; then what is named after them: a document of
        // images, in its first page's folder, and the originals named by their paths alone.
        let mut documents: Vec<(String, Vec<String>)> = Vec::new();
        let mut originals: BTreeSet<String> = BTreeSet::new();
        for (table, column) in RECORDS {
            let mut stmt = file
                .prepare(&format!("SELECT \"{column}\" FROM \"{table}\""))
                .map_err(refused)?;
            let mut rows = stmt.query([]).map_err(refused)?;
            while let Some(row) = rows.next().map_err(refused)? {
                let text: String = row.get(0).map_err(refused)?;
                let Some(record) = Record::read(table, column, &text)? else {
                    continue;
                };
                for source in record.sources() {
                    sound(source)?;
                    if source.is_page_set() {
                        for page in &source.pages {
                            settled.file(&page.path, Some(page.size_bytes));
                        }
                        let pages = source.pages.iter().map(|p| p.path.clone()).collect();
                        documents.push((source.path.clone(), pages));
                    } else if source.kind != InputKind::YouTube {
                        settled.file(&source.path, Some(source.size_bytes));
                    }
                    if let Some(recording) = source.recording() {
                        settled.file(&recording.path, Some(recording.size_bytes));
                    }
                    if let Some(scan) = source.scan() {
                        if scan.is_page_set() {
                            for page in &scan.pages {
                                settled.file(&page.path, Some(page.size_bytes));
                            }
                            let pages = scan.pages.iter().map(|p| p.path.clone()).collect();
                            documents.push((scan.path.clone(), pages));
                        } else if scan.kind != InputKind::YouTube {
                            settled.file(&scan.path, Some(scan.size_bytes));
                        }
                    }
                    if let Some(from) = &source.derived_from
                        && !texts.contains(&from.snapshot_id)
                    {
                        settled.strays.insert(from.snapshot_id.clone());
                    }
                }
                originals.extend(record.originals().into_iter().map(str::to_string));
                match &record {
                    Record::Job(job) => {
                        if let OutputDestination::Folder(folder) = &job.output.destination {
                            settled.results_folder(folder);
                        }
                        if let Some(from) = job.settings.answers_of.map(|id| id.to_string())
                            && !jobs.contains(&from)
                        {
                            settled.strays.insert(from);
                        }
                    }
                    Record::Snapshot(snapshot) => fingerprint(&snapshot.sha256)?,
                    Record::Request(request) => {
                        let job = request.job_id.to_string();
                        if !jobs.contains(&job) {
                            settled.strays.insert(job);
                        }
                    }
                    Record::Document(_) => {}
                }
            }
        }
        for (path, pages) in documents {
            settled.document(&path, &pages);
        }
        for path in originals {
            settled.original(&path);
        }
        let mut stmt = file
            .prepare("SELECT DISTINCT snapshot_id FROM frozen_references")
            .map_err(refused)?;
        let named = stmt.query_map([], |row| row.get(0)).map_err(refused)?;
        for id in named {
            let id: String = id.map_err(refused)?;
            if !texts.contains(&id) {
                settled.strays.insert(id);
            }
        }
        Ok(settled)
    }

    /// The frozen texts and jobs the file names without holding them (deleted since). Each is to
    /// be given a new identifier, which names nothing here: one another project here holds under
    /// it would go with this one the next time it is saved.
    pub fn strays(&self) -> &BTreeSet<String> {
        &self.strays
    }

    /// What a cell becomes, when it holds a record that names files; `None` for any other.
    pub fn cell(
        &self,
        table: &str,
        column: &str,
        text: &str,
    ) -> Result<Option<String>, ProjectFileError> {
        fn written<T: Serialize>(record: &T) -> Result<Option<String>, ProjectFileError> {
            serde_json::to_string(record).map(Some).map_err(unreadable)
        }
        match Record::read(table, column, text)? {
            None => Ok(None),
            Some(Record::Document(mut source)) => {
                self.source(&mut source);
                written(&source)
            }
            Some(Record::Job(mut job)) => {
                self.job(&mut job);
                written(&job)
            }
            Some(Record::Snapshot(mut snapshot)) => {
                snapshot.original_path = self.here(&snapshot.original_path);
                if let Some(source) = &mut snapshot.original_source {
                    self.source(source);
                }
                written(&snapshot)
            }
            // Its identifiers written as Kalamu writes them, so each is found and replaced.
            Some(Record::Request(request)) => written(&request),
        }
    }

    fn job(&self, job: &mut Job) {
        for source in &mut job.sources {
            self.source(source);
        }
        labels(&mut job.setups);
        if let OutputDestination::Folder(folder) = &mut job.output.destination
            && let Some(here) = self.results.get(folder)
        {
            *folder = here.clone();
        }
    }

    fn source(&self, source: &mut SourceFile) {
        source.modified_ms = None;
        if source.is_page_set() {
            source.path = self.here(&source.path);
            source.file_name = ordered::file_name_of(&source.file_name);
            for page in &mut source.pages {
                page.file_name = self.file_name(&page.file_name, &page.path, &page.sha256);
                page.path = self.here(&page.path);
                page.modified_ms = None;
                page.id = ordered::page_id(&page.path, &page.sha256);
            }
        } else {
            source.file_name = self.file_name(&source.file_name, &source.path, &source.sha256);
            source.path = match youtube::video_id(&source.path) {
                Some(id) if source.kind == InputKind::YouTube => youtube::watch_url(&id),
                _ => self.here(&source.path),
            };
        }
        if let Some(from) = &mut source.derived_from {
            from.original_path = self.here(&from.original_path);
        }
        if let Some(path) = &mut source.origin_path {
            *path = self.here(path);
        }
        if let Some(imported) = &mut source.imported
            && let Some(recording) = &mut imported.recording
        {
            self.source(recording);
        }
        if let Some(imported_ocr) = &mut source.imported_ocr
            && let Some(scan) = &mut imported_ocr.scan
        {
            self.source(scan);
        }
    }

    /// The name a file is known by here, which its results start from: its own when it stands
    /// here under it or either system could have it, else cleaned of what one of them refuses.
    fn file_name(&self, name: &str, path: &str, sha256: &str) -> String {
        let portable = pf::portable_name(name, "");
        let stands = self.places.get(path).is_some_and(|p| p.stands)
            && Path::new(path).file_name().is_some_and(|own| own == name);
        if file_names::is_one(name) && (stands || portable == name) {
            return name.to_string();
        }
        if !portable.is_empty() {
            return portable;
        }
        match Path::new(name).extension().and_then(|e| e.to_str()) {
            Some(extension) if InputKind::from_path(Path::new(name)).is_some() => {
                format!("{sha256}.{extension}")
            }
            _ => sha256.to_string(),
        }
    }

    /// What a path the records name is here. Every one was given its place as they were read.
    fn here(&self, path: &str) -> String {
        self.written
            .get(path)
            .or_else(|| self.places.get(path).map(|p| &p.here))
            .cloned()
            .unwrap_or_else(|| self.apart(path))
    }

    /// Gives the file at `path`, of `size` bytes when the record says, its place. Several
    /// records may name one path, of a file changed between two jobs: it stays where it is when
    /// it stands there for any of them.
    fn file(&mut self, path: &str, size: Option<u64>) {
        if self.written.contains_key(path) || self.places.get(path).is_some_and(|p| p.stands) {
            return;
        }
        let place = if self.is_foreign(path) {
            Place {
                here: self.apart(path),
                stands: false,
            }
        } else if !self.has_folder(pf::folder_part(path)) {
            let here = if is_whole(path) {
                path.to_string()
            } else {
                self.apart(path)
            };
            Place {
                here,
                stands: false,
            }
        } else if stands(path, size) {
            Place {
                here: path.to_string(),
                stands: true,
            }
        } else {
            Place {
                here: self.apart(path),
                stands: false,
            }
        };
        self.places.insert(path.to_string(), place);
    }

    /// Gives a document of images its place: a name in the folder of its first page, where its
    /// results are written, and no file. As it was when one of its pages is where it was, in the
    /// folder it names.
    fn document(&mut self, path: &str, pages: &[String]) {
        if self.written.contains_key(path) || self.places.contains_key(path) {
            return;
        }
        let beside_a_page = pages
            .iter()
            .any(|page| self.here(page) == *page && pf::folder_part(page) == pf::folder_part(path));
        let name = pf::last_part(path);
        let here = if beside_a_page && !matches!(name, "" | "." | "..") {
            path.to_string()
        } else {
            let first = pages.first().map(|page| self.here(page));
            let first = first.unwrap_or_default();
            let folder = first.rfind(['\\', '/']).map_or("", |at| &first[..=at]);
            format!("{folder}{}", pf::portable_name(name, "Document"))
        };
        let place = Place {
            here,
            stands: false,
        };
        self.places.insert(path.to_string(), place);
    }

    /// Gives an original named only by its path its place: that of the source it is, a video's
    /// address, or a file's.
    fn original(&mut self, path: &str) {
        if self.places.contains_key(path) {
            return;
        }
        match youtube::video_id(path) {
            Some(id) => {
                let place = Place {
                    here: youtube::watch_url(&id),
                    stands: false,
                };
                self.places.insert(path.to_string(), place);
            }
            None => self.file(path, None),
        }
    }

    /// Gives a folder jobs write their results in its place: where it is when it holds results
    /// of Kalamu's here, else in the project's own folder.
    fn results_folder(&mut self, folder: &str) {
        if self.results.contains_key(folder) {
            return;
        }
        let ours = !self.is_foreign(folder)
            && Path::new(folder).is_absolute()
            && self.has_folder(folder)
            && holds_results(Path::new(folder));
        let here = if ours {
            folder.to_string()
        } else {
            let name = pf::portable_name(pf::last_part(folder), "Files");
            // Two folders of one name stay two, or their jobs would write over each other's.
            let name = self.results_named.give(&name, "");
            self.root.join(RESULTS).join(name).display().to_string()
        };
        self.results.insert(folder.to_string(), here);
    }

    /// Whether a path is on another computer than this one and the one the project file was
    /// opened from.
    fn is_foreign(&self, path: &str) -> bool {
        server(path).is_some_and(|on| self.opened_from.as_ref() != Some(&on))
    }

    fn has_folder(&mut self, folder: &str) -> bool {
        // A file at the root of a disk, whose folder is written as nothing.
        let folder = if folder.is_empty() { "/" } else { folder };
        if let Some(has) = self.folders.get(folder) {
            return *has;
        }
        let has = Path::new(folder).is_dir();
        self.folders.insert(folder.to_string(), has);
        has
    }

    /// The place, in the project's own folder, of a path this computer does not have.
    fn apart(&self, path: &str) -> String {
        let parts = pf::path_parts(path);
        let place = self.root.join(ELSEWHERE);
        if parts.is_empty() {
            return place.join("_").display().to_string();
        }
        parts
            .iter()
            .fold(place, |place, part| {
                place.join(pf::portable_name(part, "_"))
            })
            .display()
            .to_string()
    }
}

/// The identifiers of a table's rows.
fn ids(file: &Connection, table: &str) -> Result<HashSet<String>, ProjectFileError> {
    let mut stmt = file
        .prepare(&format!("SELECT id FROM \"{table}\""))
        .map_err(refused)?;
    stmt.query_map([], |row| row.get(0))
        .map_err(refused)?
        .collect::<Result<_, _>>()
        .map_err(refused)
}

/// Refuses a source that is none Kalamu makes: files are named by fingerprints here, a video is
/// opened at its address, and a page is turned and cut as its preparation says.
fn sound(source: &SourceFile) -> Result<(), ProjectFileError> {
    fingerprint(&source.sha256)?;
    for page in &source.pages {
        fingerprint(&page.sha256)?;
    }
    for page in &source.prepared {
        page.preparation
            .checked()
            .map_err(|e| ProjectFileError::Damaged(e.to_string()))?;
    }
    let video = source.kind == InputKind::YouTube;
    if video && (source.is_page_set() || youtube::video_id(&source.path).is_none()) {
        return Err(ProjectFileError::Damaged(format!(
            "{} is not a video",
            source.file_name
        )));
    }
    if (source.kind == InputKind::Captions) != source.imported.is_some() {
        return Err(ProjectFileError::Damaged(format!(
            "{} was not imported",
            source.file_name
        )));
    }
    if (source.kind == InputKind::OcrXml) != source.imported_ocr.is_some() {
        return Err(ProjectFileError::Damaged(format!(
            "{} was not imported",
            source.file_name
        )));
    }
    if let Some(recording) = source.recording() {
        // A sound or video file of the researcher's, and nothing more.
        let recorded = matches!(recording.kind, InputKind::Audio | InputKind::Video);
        if !recorded || recording.is_page_set() || recording.derived_from.is_some() {
            return Err(ProjectFileError::Damaged(format!(
                "{} is not a recording",
                recording.file_name
            )));
        }
        sound(recording)?;
    }
    if let Some(scan) = source.scan() {
        let scanned = matches!(scan.kind, InputKind::Pdf | InputKind::Image);
        if !scanned || scan.derived_from.is_some() {
            return Err(ProjectFileError::Damaged(format!(
                "{} is not a scan or PDF",
                scan.file_name
            )));
        }
        sound(scan)?;
    }
    Ok(())
}

fn fingerprint(sha256: &str) -> Result<(), ProjectFileError> {
    if is_sha256(sha256) {
        Ok(())
    } else {
        Err(ProjectFileError::Damaged("a fingerprint is not one".into()))
    }
}

/// Labels as a job gives them: nothing a file's name could not hold, no two alike, as two alike
/// would write over each other's files.
fn labels(setups: &mut [Setup]) {
    let mut given: Vec<String> = Vec::with_capacity(setups.len());
    for setup in setups {
        let own = [&setup.label, &setup.model]
            .into_iter()
            .map(|text| {
                if file_names::is_label(text) {
                    text.clone()
                } else {
                    file_names::label(text)
                }
            })
            .find(|label| !label.is_empty())
            .unwrap_or_else(|| "model".into());
        let mut label = own.clone();
        let mut n = 2;
        while given.contains(&label) {
            label = format!("{own}-{n}");
            n += 1;
        }
        given.push(label.clone());
        setup.label = label;
    }
}

/// Whether the file a record names stands at its path: a file, of a kind Kalamu reads, of the
/// size recorded. Its bytes are read before a job uses it.
fn stands(path: &str, size: Option<u64>) -> bool {
    let path = Path::new(path);
    path.is_absolute()
        && InputKind::from_path(path).is_some()
        && std::fs::metadata(path)
            .is_ok_and(|m| m.is_file() && size.is_none_or(|size| m.len() == size))
}

/// Whether a folder holds results a job of Kalamu's wrote.
fn holds_results(folder: &Path) -> bool {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            name.ends_with(WRITTEN_WITH_RESULTS)
        })
}

/// Whether a path is written whole, as either system writes one: from a drive or from the root,
/// with no step up or in place.
fn is_whole(path: &str) -> bool {
    let from = LONG_FORMS
        .iter()
        .find_map(|form| path.strip_prefix(form))
        .unwrap_or(path);
    let from_drive = is_drive(from) && from[2..].starts_with(['\\', '/']);
    (from_drive || from.starts_with(['\\', '/']))
        && pf::path_parts(from)
            .iter()
            .all(|part| !matches!(*part, "." | ".."))
}

/// What Windows writes before a path in its longer forms.
const LONG_FORMS: [&str; 3] = [r"\\?\", r"\\.\", r"\??\"];

/// The computer a path is on as Windows reads it (`\\server\share\…`, with either separator, and
/// its longer forms), in lowercase; empty for a device. `None` for this computer: a drive's
/// path, a Mac's or a Linux computer's.
fn server(path: &str) -> Option<String> {
    let path = path.replace('/', r"\");
    let long = LONG_FORMS.iter().find_map(|form| path.strip_prefix(form));
    let on = match long {
        Some(rest) if is_drive(rest) => return None,
        Some(rest) => match rest.split_once('\\') {
            Some((unc, share)) if unc.eq_ignore_ascii_case("UNC") => share,
            _ => "",
        },
        None => path.strip_prefix(r"\\")?,
    };
    let server = on.split('\\').next().unwrap_or_default();
    Some(server.to_lowercase())
}

/// Whether a path starts with a drive's letter: `C:\…`.
fn is_drive(path: &str) -> bool {
    let mut chars = path.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.next() == Some(':')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled(root: &Path, from: &str) -> Settled {
        Settled {
            root: root.to_path_buf(),
            opened_from: server(from).filter(|s| !s.is_empty()),
            written: HashMap::new(),
            places: HashMap::new(),
            results: HashMap::new(),
            results_named: FolderNames::new(),
            folders: HashMap::new(),
            strays: BTreeSet::new(),
        }
    }

    #[test]
    fn the_computer_a_path_is_on() {
        for (path, on) in [
            (r"C:\Users\Ama\lettre.pdf", None),
            (r"\\?\C:\Users\Ama\lettre.pdf", None),
            ("/Users/ama/lettre.pdf", None),
            ("https://www.youtube.com/watch?v=x", None),
            (r"\\NAS\archives\lettre.pdf", Some("nas")),
            ("//nas/archives/lettre.pdf", Some("nas")),
            (r"\/nas/archives\lettre.pdf", Some("nas")),
            (r"\\?\UNC\nas\archives\lettre.pdf", Some("nas")),
            (r"\\?\unc\nas\archives\lettre.pdf", Some("nas")),
            (r"\??\UNC\nas\archives\lettre.pdf", Some("nas")),
            (r"\\.\pipe\x", Some("")),
            (r"\\?\Volume{1}\x", Some("")),
            (r"\\", Some("")),
        ] {
            assert_eq!(server(path).as_deref(), on, "{path}");
        }
    }

    #[test]
    fn a_path_is_whole_from_a_drive_or_the_root() {
        for path in [
            r"C:\Users\Ama\lettre.pdf",
            "c:/Users/Ama/lettre.pdf",
            r"\\?\C:\Users\Ama\lettre.pdf",
            "/Users/ama/lettre.pdf",
            "/Users/ama/...pdf",
        ] {
            assert!(is_whole(path), "{path}");
        }
        for path in [
            "",
            "lettre.pdf",
            "Archives/lettre.pdf",
            "C:lettre.pdf",
            r"C:\Users\..\lettre.pdf",
            "/Users/./lettre.pdf",
            "https://example.org/lettre.pdf",
        ] {
            assert!(!is_whole(path), "{path}");
        }
    }

    #[test]
    fn paths_on_the_computer_the_file_was_opened_from_are_not_foreign() {
        let root = PathBuf::from("originals").join("p");
        let path = r"\\nas\archives\1915\lettre.pdf";
        let here = settled(&root, r"C:\Downloads\p.kalamu");
        let apart = ["elsewhere", "nas", "archives", "1915", "lettre.pdf"]
            .iter()
            .fold(root.clone(), |to, part| to.join(part));
        assert!(here.is_foreign(path));
        assert_eq!(here.apart(path), apart.display().to_string());
        assert!(!here.is_foreign(r"C:\Archives\lettre.pdf"));

        let there = settled(&root, r"\\NAS\projects\p.kalamu");
        assert!(!there.is_foreign(path));
        assert!(there.is_foreign(r"\\other\archives\lettre.pdf"));
        assert!(there.is_foreign(r"\\.\pipe\x"));
    }

    #[test]
    fn a_path_takes_one_place() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let (letter, other) = (dir.path().join("lettre.pdf"), dir.path().join("autre.pdf"));
        let folder = dir.path().join("dossier.pdf");
        std::fs::write(&letter, b"a letter")?;
        std::fs::create_dir(&folder)?;
        let root = dir.path().join("own");
        let text = |p: &Path| p.display().to_string();
        let mut s = settled(&root, "p.kalamu");

        // Of another size, then of its own: where it stands for one, it stays for all.
        s.file(&text(&letter), Some(3));
        assert!(Path::new(&s.here(&text(&letter))).starts_with(&root));
        s.file(&text(&letter), Some(8));
        s.file(&text(&letter), Some(3));
        assert_eq!(s.here(&text(&letter)), text(&letter));
        // Not there, though its folder is; a folder; a file of a kind Kalamu does not read.
        std::fs::write(dir.path().join("notes.xlsx"), b"x")?;
        for path in [&other, &folder, &dir.path().join("notes.xlsx")] {
            s.file(&text(path), None);
            assert!(
                Path::new(&s.here(&text(path))).starts_with(&root),
                "{}",
                path.display()
            );
        }
        // No such folder here: as it was written, but for one that steps aside.
        for path in [r"C:\Archives\lettre.pdf", "/no such folder/lettre.pdf"] {
            s.file(path, Some(8));
            assert_eq!(s.here(path), path);
        }
        for path in ["/no such folder/../lettre.pdf", "lettre.pdf", "", ".."] {
            s.file(path, Some(8));
            assert!(Path::new(&s.here(path)).starts_with(&root), "{path}");
            assert!(!s.here(path).contains(".."), "{path}");
        }
        Ok(())
    }

    #[test]
    fn a_document_of_images_follows_its_pages() {
        let root = PathBuf::from("originals").join("p");
        let mut s = settled(&root, "p.kalamu");
        let page = r"C:\no such folder\f. 1.jpg".to_string();
        s.file(&page, Some(1));
        // In its page's folder: as it was.
        s.document(r"C:\no such folder\Dossier 3", std::slice::from_ref(&page));
        assert_eq!(
            s.here(r"C:\no such folder\Dossier 3"),
            r"C:\no such folder\Dossier 3"
        );
        // Named anywhere else: brought beside it.
        s.document("/etc/Dossier 3", std::slice::from_ref(&page));
        assert_eq!(s.here("/etc/Dossier 3"), r"C:\no such folder\Dossier 3");
        s.document(r"C:\no such folder\..", std::slice::from_ref(&page));
        assert_eq!(
            s.here(r"C:\no such folder\.."),
            r"C:\no such folder\Document"
        );
        // Its page brought here, or given a place: it goes with it.
        let carried = root.join("Archives").join("f. 1.jpg").display().to_string();
        let mut s = settled(&root, "p.kalamu");
        s.written.insert(page.clone(), carried.clone());
        s.document(r"C:\no such folder\Dossier 3", std::slice::from_ref(&page));
        assert_eq!(
            s.here(r"C:\no such folder\Dossier 3"),
            root.join("Archives")
                .join("Dossier 3")
                .display()
                .to_string()
        );
    }
}
