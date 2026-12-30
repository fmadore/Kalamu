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
    /// Oldest first, as the file holds them: read once, when the ledger is opened, and written
    /// at each change. One ledger is open on a data folder at a time: whoever holds the folder's
    /// lock opens it, and a command `kalamu-cli` hands the open app is lent the app's own.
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

    /// The list, whole after each write even when a thread panicked while holding it.
    fn current(&self) -> MutexGuard<'_, Vec<Written>> {
        self.written.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The file of a table export the researcher named; the table goes beside it.
pub enum Asked {
    /// A JSON file, holding this text: the workbook and the CSV go beside it.
    Json(String),
    /// A file of another format, with its extension and what it holds: the same go beside it.
    File(&'static str, Vec<u8>),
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
    let (extension, chosen_bytes, beside) = match asked {
        Asked::Json(json) => (
            "json",
            json.into_bytes(),
            vec![("xlsx", xlsx), ("csv", csv)],
        ),
        Asked::File(extension, bytes) => (extension, bytes, vec![("xlsx", xlsx), ("csv", csv)]),
        Asked::Workbook => ("xlsx", xlsx, vec![("csv", csv)]),
    };
    let chosen = path.with_extension(extension);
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

/// The one writer of the files Kalamu leaves in the researcher's folders, whole or not at all.
pub use kalamu_engine::write_whole;

/// The text of a file the researcher gives, however the program that wrote it did: UTF-8 with a
/// mark at its start or without, UTF-16 as Windows PowerShell's `>` writes it, or Windows-1252
/// ([`kalamu_core::text_reading`]).
pub fn read_whole(path: &Path) -> std::io::Result<String> {
    std::fs::read(path).map(|bytes| kalamu_core::text_reading::read(&bytes))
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

    /// The app's window and a command `kalamu-cli` hands it record in one ledger, the app's:
    /// neither forgets what the other recorded, whichever writes last, and the next launch
    /// finds them all.
    #[test]
    fn the_window_and_a_handed_command_share_one_ledger() {
        let dir = tempfile::tempdir().unwrap();
        let list = dir.path().join("exports.json");
        let app = std::sync::Arc::new(ExportLedger::open(list.clone()));
        let command = app.clone();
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
