//! What the `provenance.json` beside a file says of it: whether Kalamu wrote it, and from what,
//! since a folder read again and again (`kalamu-cli watch`, `run --only-new`, what is new in a
//! project's folders) must not hand back Kalamu's own results, each of which would give another,
//! and cost (#589); and whether it
//! is still as it was written, since a new job may only take the place of what a job wrote
//! ([`super::there`]).

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

use kalamu_core::file_names::folded;
use kalamu_core::provenance::ProvenanceFile;
use kalamu_core::{ExportFormat, PieceState, Timestamp};

use super::there::{BESIDE, PROVENANCE};

/// What a file Kalamu wrote was written from, as the `provenance.json` beside it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenFrom {
    pub file_name: String,
    /// SHA-256 of what was read.
    pub sha256: String,
    /// What it was written from lies in the same folder: the file read, one of the pages of a
    /// document of images, or the original of a text frozen from an earlier result.
    pub beside: bool,
}

/// What the file at `path` was written from, when it stands under a name Kalamu gives a result
/// and the `provenance.json` of that name is beside it. `None` for every other file, and for
/// the file that was read itself.
pub fn written_from(path: &Path) -> Option<WrittenFrom> {
    let (dir, name) = (path.parent()?, path.file_name()?.to_str()?);
    let source = records(name)
        .find_map(|record| Record::read(&dir.join(record)))?
        .source;
    if folded(&source.file_name) == folded(name) {
        return None;
    }
    let beside = source.names().any(|name| dir.join(name).is_file());
    Some(WrittenFrom {
        file_name: source.file_name,
        sha256: source.sha256,
        beside,
    })
}

/// Whether Kalamu wrote the file at `path`, `beside` being the names of its folder's files: what
/// [`written_from`] says, nothing read when none of them could be its record, so that a folder
/// of thousands of files is gone through fast.
pub fn is_a_result(path: &Path, beside: &HashSet<&str>) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| records(name).any(|record| beside.contains(record.as_str())))
        && written_from(path).is_some()
}

/// The names the record of a file called `name` would have, were it a result.
fn records(name: &str) -> impl Iterator<Item = String> {
    name.match_indices('.')
        .filter(|(dot, _)| is_end(&name[dot + 1..]))
        .map(|(dot, _)| format!("{}.{PROVENANCE}", &name[..dot]))
}

/// Whether a result's name can end so, after its base and a dot.
fn is_end(end: &str) -> bool {
    // The name a result takes when the plain one is its own source's.
    let end = end.strip_prefix("kalamu.").unwrap_or(end);
    kalamu_export::all().iter().any(|exporter| {
        let format: ExportFormat = exporter.format();
        let own = format.extension();
        if format.per_page() {
            return format.page_of_suffix(end).is_some();
        }
        // A table's own, and those written beside it.
        let beside = || {
            end.strip_suffix(own)
                .and_then(|rest| rest.strip_suffix('.'))
                .is_some_and(|rest| BESIDE.contains(&rest))
        };
        end == own || (format.is_table() && beside())
    })
}

/// What a `provenance.json` says of the source it records and of the files written with it: only
/// what is asked here, so that one written by another version of Kalamu is read all the same.
#[derive(Deserialize)]
pub(super) struct Record {
    source: Source,
    #[serde(default)]
    pub created_at: Option<Timestamp>,
    /// None in a record written before 2.3.0.
    #[serde(default)]
    pub files: Vec<ProvenanceFile>,
    /// What a `.json` result says it is, which holds a record and is none.
    #[serde(default)]
    schema: Option<String>,
}

impl Record {
    /// The record at `path`; `None` for a file that is none.
    pub fn read(path: &Path) -> Option<Self> {
        let record: Self = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        record.schema.is_none().then_some(record)
    }

    /// Whether it was written after the last of these pieces changed.
    pub fn follows(&self, pieces: &[PieceState]) -> bool {
        self.created_at
            .is_some_and(|written| pieces.iter().all(|p| p.updated_at <= written))
    }

    /// Whether it lists files, and each is still in the folder, whatever it now holds.
    pub fn lists_what_stands(&self, dir: &Path) -> bool {
        !self.files.is_empty() && self.files.iter().all(|f| dir.join(&f.file_name).is_file())
    }

    /// Whether the file is one written with this record, unchanged since.
    pub fn wrote(&self, file: &Path) -> bool {
        let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
            return false;
        };
        let size = std::fs::metadata(file).map(|m| m.len()).ok();
        self.files
            .iter()
            .filter(|f| Some(f.size_bytes) == size && folded(&f.file_name) == folded(name))
            .any(|f| kalamu_media::hash_file(file).is_ok_and(|sha256| sha256 == f.sha256))
    }
}

#[derive(Deserialize)]
struct Source {
    file_name: String,
    sha256: String,
    #[serde(default)]
    derived_from: Option<Derived>,
    #[serde(default)]
    pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Derived {
    #[serde(default)]
    original_path: Option<String>,
}

#[derive(Deserialize)]
struct Page {
    file_name: String,
}

impl Source {
    /// The names of the files it was read from.
    fn names(&self) -> impl Iterator<Item = &str> {
        let original = self
            .derived_from
            .as_ref()
            .and_then(|d| d.original_path.as_deref())
            .and_then(|path| Path::new(path).file_name()?.to_str());
        std::iter::once(self.file_name.as_str())
            .chain(original)
            .chain(self.pages.iter().map(|page| page.file_name.as_str()))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A folder with these files, and a `provenance.json` under `base` that records `source`.
    fn folder(files: &[&str], base: &str, source: serde_json::Value) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for file in files {
            std::fs::write(dir.path().join(file), "text").unwrap();
        }
        let record = json!({ "schema_version": 1, "source": source }).to_string();
        std::fs::write(dir.path().join(format!("{base}.provenance.json")), record).unwrap();
        dir
    }

    fn scan() -> serde_json::Value {
        json!({ "file_name": "scan.jpg", "sha256": "of the scan", "size_bytes": 4 })
    }

    #[test]
    fn a_result_beside_its_source_is_known() {
        let dir = folder(&["scan.jpg"], "scan", scan());
        for name in [
            "scan.txt",
            "scan.kalamu.txt",
            "scan.searchable.pdf",
            "scan.p0003.page.xml",
            "scan.quotations.csv",
            "scan.exceptions.csv",
            "scan.joined.xlsx",
        ] {
            let from = written_from(&dir.path().join(name)).unwrap();
            assert_eq!(from.file_name, "scan.jpg", "{name}");
            assert_eq!(from.sha256, "of the scan");
            assert!(from.beside, "{name}");
        }
    }

    /// A folder's files are told apart by their names alone, but for those a record is beside.
    #[test]
    fn a_result_is_told_from_the_names_beside_it() {
        let dir = folder(&["scan.jpg", "scan.txt", "letter.txt"], "scan", scan());
        let beside = HashSet::from(["scan.jpg", "scan.txt", "letter.txt", "scan.provenance.json"]);
        let written =
            |name: &str, beside: &HashSet<&str>| is_a_result(&dir.path().join(name), beside);
        assert!(written("scan.txt", &beside));
        assert!(!written("scan.jpg", &beside));
        assert!(!written("letter.txt", &beside));
        // Its record not among them, nothing is read.
        assert!(!written("scan.txt", &HashSet::from(["scan.txt"])));
    }

    /// A second photograph of the same name, another scan, and a file with a longer name are
    /// the researcher's, whatever stands beside them.
    #[test]
    fn a_file_kalamu_did_not_write_is_not_taken_for_a_result() {
        let dir = folder(&["scan.jpg"], "scan", scan());
        for name in [
            "scan.jpg",
            "scan.tif",
            "scan.pdf",
            "scan 2.txt",
            "other.txt",
            "scan.notes.txt",
            "scan.quotations.txt",
        ] {
            assert_eq!(written_from(&dir.path().join(name)), None, "{name}");
        }
    }

    /// The text read is never its own result: its copy as text takes another name.
    #[test]
    fn the_file_read_is_not_a_result_of_its_own() {
        let source = json!({ "file_name": "Letter.txt", "sha256": "of the letter" });
        let dir = folder(&["letter.txt"], "letter", source);
        assert_eq!(written_from(&dir.path().join("letter.txt")), None);
        assert!(written_from(&dir.path().join("letter.kalamu.txt")).is_some());
    }

    /// Results sent to a folder of their own are known too, their source elsewhere: another
    /// pipeline may read them there.
    #[test]
    fn a_result_away_from_its_source_says_so() {
        let dir = folder(&[], "scan.translated.fr", scan());
        let from = written_from(&dir.path().join("scan.translated.fr.docx")).unwrap();
        assert!(!from.beside);
    }

    /// What was read is beside when it is a document's page, or the original a text was frozen
    /// from.
    #[test]
    fn a_page_and_an_original_count_as_what_was_read() {
        let pages = json!({ "file_name": "Box 3", "sha256": "x", "pages": [
            { "page": 1, "file_name": "IMG_1.jpg" }, { "page": 2, "file_name": "IMG_2.jpg" } ] });
        let dir = folder(&["IMG_2.jpg"], "Box 3", pages);
        assert!(written_from(&dir.path().join("Box 3.txt")).unwrap().beside);

        let original = dir.path().join("scan.jpg").display().to_string();
        let frozen = json!({ "file_name": "scan.txt", "sha256": "x",
            "derived_from": { "original_path": original } });
        let dir = folder(&["scan.jpg"], "scan.translated.fr", frozen);
        let result = dir.path().join("scan.translated.fr.txt");
        assert!(written_from(&result).unwrap().beside);
    }

    #[test]
    fn a_record_that_cannot_be_read_says_nothing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("scan.provenance.json"), "{ \"source\"").unwrap();
        assert_eq!(written_from(&dir.path().join("scan.txt")), None);
    }

    /// The `.json` result of a scan called `scan.provenance` stands where the record of `scan`
    /// would, and holds one of its own.
    #[test]
    fn a_result_is_no_record() {
        let dir = tempfile::tempdir().unwrap();
        let result = json!({ "schema": "kalamu-result", "schema_version": 1, "source": scan() });
        std::fs::write(dir.path().join("scan.provenance.json"), result.to_string()).unwrap();
        assert_eq!(written_from(&dir.path().join("scan.txt")), None);
    }

    #[test]
    fn a_record_knows_its_files_as_they_were_written() {
        let dir = folder(&["scan.txt", "scan.docx"], "scan", scan());
        let record = dir.path().join("scan.provenance.json");
        let wrote = |name: &str| Record::read(&record).unwrap().wrote(&dir.path().join(name));
        // Written before a record listed its files.
        assert!(!wrote("scan.txt"));
        let listed =
            json!({ "source": scan(), "files": [ProvenanceFile::of("Scan.TXT", b"text")] });
        std::fs::write(&record, listed.to_string()).unwrap();
        assert!(wrote("scan.txt"));
        assert!(
            !wrote("scan.docx"),
            "in no list, though as old as the record"
        );
        assert!(!wrote("scan.md"), "not there");
        // Of the same length.
        std::fs::write(dir.path().join("scan.txt"), "mine").unwrap();
        assert!(!wrote("scan.txt"));
    }
}
