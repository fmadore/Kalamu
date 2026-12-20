//! The files Kalamu's table exports wrote, so that exporting again to the same name replaces
//! them and nothing else; and the writing of a table export itself, shared by both shells.
//!
//! A table export writes a workbook and a CSV beside the file the researcher chose, files the
//! save dialog never asked about. A CSV has no place for a mark saying who wrote it, and a
//! workbook opened and saved again keeps whatever mark it had, so the files are not recognised
//! by what they hold: Kalamu remembers each file it wrote, by path and by its bytes' SHA-256,
//! in `exports.json` in its data folder. A file there is Kalamu's own only while its bytes are
//! the ones written; once the researcher changes it, it is theirs. Losing the list loses
//! nothing but recognition: the next export writes beside the files under a numbered name.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use kalamu_core::fingerprint::sha256_hex;
use serde::{Deserialize, Serialize};

/// How many files are remembered; the oldest are forgotten first.
const KEPT: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Written {
    path: PathBuf,
    sha256: String,
}

pub struct ExportLedger {
    file: PathBuf,
    /// Oldest first. The file is the list: it is read again before each use ([`Self::current`]),
    /// since more than one ledger may be open on it (the app's, and one for each command
    /// `kalamu-cli` hands the app or runs beside it). What is held here stands in only while
    /// the file cannot be read.
    written: Mutex<Vec<Written>>,
}

impl ExportLedger {
    /// The files remembered in `file`; none when it is missing or cannot be read.
    pub fn open(file: PathBuf) -> Self {
        let written = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            file,
            written: Mutex::new(written),
        }
    }

    /// Whether the file at `path` is one an export wrote, its bytes unchanged since.
    pub fn wrote(&self, path: &Path) -> bool {
        let Some(sha256) = self
            .current()
            .iter()
            .rev()
            .find(|w| w.path == path)
            .map(|w| w.sha256.clone())
        else {
            return false;
        };
        std::fs::read(path).is_ok_and(|bytes| sha256_hex(&bytes) == sha256)
    }

    /// Remembers that an export wrote `bytes` at `path`. A list that cannot be saved is said in
    /// the log only: the export itself succeeded.
    pub fn record(&self, path: &Path, bytes: &[u8]) {
        let mut written = self.current();
        written.retain(|w| w.path != path);
        written.push(Written {
            path: path.to_path_buf(),
            sha256: sha256_hex(bytes),
        });
        let over = written.len().saturating_sub(KEPT);
        written.drain(..over);
        if let Err(e) = super::settings::write_json(&self.file, &*written) {
            tracing::warn!(error = %e, "could not save the list of exported files");
        }
    }

    /// The list as the file holds it now, what another ledger recorded included; as it was
    /// last known when the file is missing or cannot be read.
    fn current(&self) -> MutexGuard<'_, Vec<Written>> {
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(on_disk) = std::fs::read_to_string(&self.file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
        {
            *written = on_disk;
        }
        written
    }
}

/// The file of a table export the researcher named; the table goes beside it.
pub enum Asked {
    /// A JSON file, holding this text: the workbook and the CSV go beside it.
    Json(String),
    /// The workbook itself: the CSV goes beside it.
    Workbook,
}

/// Why a table export was not written.
#[derive(Debug)]
pub enum TableNotWritten {
    /// The table could not be made into a workbook or a CSV: the export's own failure.
    Made(String),
    /// No free name was left beside the file chosen.
    NoName(PathBuf),
    /// A file could not be written.
    File(std::io::Error),
}

/// Writes a table export where the researcher chose: the file asked about (`asked`, at `path`
/// with its extension), and beside it the table as `.xlsx`, which opens by double-click in
/// Excel set to any language, and as `.csv` for R, Python and other tools.
///
/// The chosen file is the researcher's to replace, but not the files beside it: before
/// anything is written, those are named so that none replaces a file an export did not write
/// ([`kalamu_prompts::beside`], with the files an export wrote recognised by `ledger`). When one
/// is the researcher's, the files beside all go under the next free name, `name (2).csv`…, and
/// exporting again to the same name replaces Kalamu's own earlier files. Each file is written
/// whole through a temporary file beside it. Returns every file written, the chosen one first,
/// each with whether it went under another name than the chosen one's.
pub fn write_table(
    path: &Path,
    asked: Asked,
    table: &kalamu_core::Table,
    ledger: &ExportLedger,
) -> Result<Vec<(PathBuf, bool)>, TableNotWritten> {
    let made = |e: &dyn std::fmt::Display| TableNotWritten::Made(e.to_string());
    let xlsx = kalamu_export::table_xlsx(table).map_err(|e| made(&e))?;
    let csv = kalamu_export::table_csv(table)
        .map_err(|e| made(&e))?
        .into_bytes();
    let (chosen, chosen_bytes, beside) = match asked {
        Asked::Json(json) => (
            path.with_extension("json"),
            json.into_bytes(),
            vec![("xlsx", xlsx), ("csv", csv)],
        ),
        Asked::Workbook => (path.with_extension("xlsx"), xlsx, vec![("csv", csv)]),
    };
    let extensions: Vec<&str> = beside.iter().map(|(ext, _)| *ext).collect();
    let names = kalamu_prompts::beside(&chosen, &extensions, |p| ledger.wrote(p))
        .ok_or_else(|| TableNotWritten::NoName(chosen.clone()))?;
    write_whole(&chosen, &chosen_bytes).map_err(TableNotWritten::File)?;
    ledger.record(&chosen, &chosen_bytes);
    let mut written = vec![(chosen.clone(), false)];
    for ((ext, bytes), name) in beside.into_iter().zip(names) {
        write_whole(&name, &bytes).map_err(TableNotWritten::File)?;
        ledger.record(&name, &bytes);
        let renamed = name != chosen.with_extension(ext);
        written.push((name, renamed));
    }
    Ok(written)
}

/// Why a pipeline's or a workflow's record was not written.
#[derive(Debug)]
pub enum RecordNotWritten {
    /// No free name was left beside the JSON file for the Markdown: the JSON file's path.
    NoName(PathBuf),
    /// A file could not be written.
    File(std::io::Error),
}

/// Writes a pipeline's or a workflow's record, shared by both shells: the JSON at `path` with
/// its extension, whose name the researcher chose (the shell asks before replacing it), and the
/// same as Markdown beside it, for a methods section, which never replaces a file an export did
/// not write ([`kalamu_prompts::markdown_beside`]). Each is written whole. Returns both paths,
/// the JSON first, for the shell to name the Markdown when it is not `name.md`.
pub fn write_record(
    path: &Path,
    json: &str,
    markdown: &str,
) -> Result<(PathBuf, PathBuf), RecordNotWritten> {
    let json_path = path.with_extension("json");
    let markdown_path = kalamu_prompts::markdown_beside(&json_path)
        .ok_or_else(|| RecordNotWritten::NoName(json_path.clone()))?;
    write_whole(&json_path, json.as_bytes()).map_err(RecordNotWritten::File)?;
    write_whole(&markdown_path, markdown.as_bytes()).map_err(RecordNotWritten::File)?;
    Ok((json_path, markdown_path))
}

/// Writes `bytes` at `path` through a temporary file in the same folder, renamed at the end, so
/// a failure leaves whatever stood there whole.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let mut tmp = tempfile::Builder::new()
        .prefix(".kalamu-")
        .suffix(".pending")
        .tempfile_in(folder)?;
    std::io::Write::write_all(&mut tmp, bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_kalamus_while_its_bytes_are_the_ones_written() {
        let dir = tempfile::tempdir().unwrap();
        let list = dir.path().join("exports.json");
        let csv = dir.path().join("table.csv");
        let ledger = ExportLedger::open(list.clone());
        assert!(!ledger.wrote(&csv));

        std::fs::write(&csv, "a,b\n").unwrap();
        assert!(!ledger.wrote(&csv), "not written by an export");
        ledger.record(&csv, b"a,b\n");
        assert!(ledger.wrote(&csv));
        // Remembered at the next launch.
        assert!(ExportLedger::open(list.clone()).wrote(&csv));

        std::fs::write(&csv, "a,b,my notes\n").unwrap();
        assert!(!ledger.wrote(&csv), "changed by the researcher");
        std::fs::remove_file(&csv).unwrap();
        assert!(!ledger.wrote(&csv));
    }

    /// The app's ledger and the one a command `kalamu-cli` hands it opens are two on one file:
    /// neither forgets what the other recorded, whichever writes last.
    #[test]
    fn two_ledgers_on_one_file_keep_each_others_files() {
        let dir = tempfile::tempdir().unwrap();
        let list = dir.path().join("exports.json");
        let (app, command) = (
            ExportLedger::open(list.clone()),
            ExportLedger::open(list.clone()),
        );
        let (first, second, third) = (
            dir.path().join("first.csv"),
            dir.path().join("second.csv"),
            dir.path().join("third.csv"),
        );
        for (ledger, file) in [(&app, &first), (&command, &second), (&app, &third)] {
            std::fs::write(file, "x").unwrap();
            ledger.record(file, b"x");
        }
        for file in [&first, &second, &third] {
            assert!(app.wrote(file) && command.wrote(file), "{}", file.display());
            assert!(ExportLedger::open(list.clone()).wrote(file));
        }
    }

    #[test]
    fn the_oldest_files_are_forgotten_first() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = ExportLedger::open(dir.path().join("exports.json"));
        let first = dir.path().join("first.csv");
        std::fs::write(&first, "x").unwrap();
        ledger.record(&first, b"x");
        for n in 0..KEPT {
            ledger.record(&dir.path().join(format!("{n}.csv")), b"y");
        }
        assert!(!ledger.wrote(&first));
        assert_eq!(ledger.current().len(), KEPT);
    }
}
