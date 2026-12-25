//! What each part of the data folder takes on the disk, for Settings › *Storage*. The
//! parts are told apart by the name at the top of the data folder, as the shell names its
//! folders (`src-tauri/src/setup.rs`); a name this list does not know counts as *other*.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;

use crate::walk::{top, walk};

/// A part of the data folder, as Settings names it, each with what clearing it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "StoragePart")]
pub enum Part {
    /// Offline models and language data: removed in Settings › Offline, downloaded again free.
    Models,
    /// Original files copied in from project files: removed with their project.
    Originals,
    /// The job database: every job, answer, correction, project and dictionary.
    JobDatabase,
    /// Frozen texts and items' pages that later jobs read.
    Frozen,
    /// The pages of volumes fetched from libraries, which their jobs read.
    Libraries,
    /// The word search's index, made again from the job database for nothing.
    SearchIndex,
    /// The search by meaning's vectors, made again only by paying for the embedding again.
    Vectors,
    /// The job database's safety copies.
    SafetyCopies,
    /// Kalamu's logs, the oldest removed after thirty days.
    Logs,
    /// Working files: copies converted for listening, the offline models' and project files'
    /// working copies.
    Working,
    /// Settings, saved prompts, pipelines, workflows, the window's own data, and anything else.
    Other,
}

/// What one part takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "StoragePartSize")]
pub struct PartSize {
    pub part: Part,
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    pub files: u64,
}

/// What the data folder takes, part by part, largest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, rename = "StorageMeasured")]
pub struct Measured {
    pub parts: Vec<PartSize>,
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    pub files: u64,
    /// Folders or files that could not be read, left out of the sums.
    #[ts(type = "number")]
    pub unreadable: u64,
}

/// The part a file of the data folder belongs to, by its path relative to the folder.
pub fn part_of(rel: &Path) -> Part {
    let top = top(rel);
    let database = |name: &str| {
        top == name
            || top
                .strip_prefix(name)
                .is_some_and(|s| s == "-wal" || s == "-shm")
    };
    if database("jobs.sqlite") {
        return Part::JobDatabase;
    }
    if database("search.sqlite") {
        return Part::SearchIndex;
    }
    if database("vectors.sqlite") {
        return Part::Vectors;
    }
    match top.as_str() {
        // Each offline engine's folder: `whisper-models`, `ocr-models`…
        "tesseract-data" => Part::Models,
        folder if folder.ends_with("-models") => Part::Models,
        "originals" => Part::Originals,
        "snapshots" => Part::Frozen,
        "libraries" => Part::Libraries,
        "backups" => Part::SafetyCopies,
        "logs" => Part::Logs,
        "listening" | "offline-scratch" | "project-file-scratch" => Part::Working,
        _ => Part::Other,
    }
}

/// What the data folder `data` takes, part by part, and the logs folder `logs` when it is kept
/// apart (on macOS, in `~/Library/Logs`). Reads listings only, never a file's contents: run it
/// off the window's thread all the same, as a large folder takes a moment.
pub fn measure(data: &Path, logs: Option<&Path>) -> Measured {
    let mut sums: BTreeMap<Part, (u64, u64)> = BTreeMap::new();
    let mut unread = walk(data, &|_| false, &mut |rel, meta| {
        let sum = sums.entry(part_of(rel)).or_default();
        sum.0 += meta.len();
        sum.1 += 1;
    });
    if let Some(logs) = logs.filter(|l| !l.starts_with(data)) {
        unread.extend(walk(logs, &|_| false, &mut |_, meta| {
            let sum = sums.entry(Part::Logs).or_default();
            sum.0 += meta.len();
            sum.1 += 1;
        }));
    }
    let mut parts: Vec<PartSize> = sums
        .into_iter()
        .map(|(part, (bytes, files))| PartSize { part, bytes, files })
        .collect();
    parts.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.part.cmp(&b.part)));
    Measured {
        bytes: parts.iter().map(|p| p.bytes).sum(),
        files: parts.iter().map(|p| p.files).sum(),
        parts,
        unreadable: unread.len() as u64,
    }
}

/// Removes `folder`, the copies of recording pieces converted for listening (`listening` in the
/// data folder), made again on this computer, for nothing, the next time one is played; a
/// folder already gone is nothing to remove. Returns the bytes freed. For Settings › Storage
/// and `kalamu-cli storage clear-listening` alike.
pub fn clear_listening(folder: &Path) -> std::io::Result<u64> {
    let freed = measure(folder, None).bytes;
    match std::fs::remove_dir_all(folder) {
        Ok(()) => Ok(freed),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
    }
}
