//! A project's original files found again (#213): the files its documents name that are no
//! longer where they say (a project opened from a file saved without them, or files moved),
//! looked for in a folder the researcher chooses, and recognised by their fingerprint alone.
//! A file with an original's name but other bytes is said to be different, never linked. What
//! is read from the disk is `media`'s; pointing the documents and their jobs at the files found
//! is the store's ([`crate::ProjectArchive::relink_originals`]). Nothing here reads a file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How deep a search goes below the folder chosen: far enough for an archive's own tree
/// (fonds, series, box, folder), not so far that a whole disk is walked by mistake.
pub const MAX_DEPTH: usize = 12;
/// How many files a search looks at before it stops and says it was cut short.
pub const MAX_FILES: u32 = 200_000;

/// An original a project's documents name that is not where they say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MissingOriginal {
    /// The path the project keeps, written on this computer or another.
    pub path: String,
    pub file_name: String,
    /// Its fingerprint (SHA-256, lowercase hex): what a file found must have.
    pub sha256: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// The documents that name it, by their titles.
    pub documents: Vec<String>,
}

/// A file found for a missing original: the same fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FoundOriginal {
    /// The path the project keeps.
    pub path: String,
    /// The file found on this computer.
    pub found: String,
    /// The fingerprint both share.
    pub sha256: String,
    /// The documents that name it, by their titles.
    pub documents: Vec<String>,
}

/// A file named as a missing original but holding something else: shown, never linked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DifferentFile {
    /// The file found on this computer.
    pub found: String,
    pub file_name: String,
    /// The documents whose original has that name, by their titles.
    pub documents: Vec<String>,
}

/// What a search of a folder found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OriginalsSearch {
    /// The folder looked in.
    pub folder: String,
    pub found: Vec<FoundOriginal>,
    /// Files with a missing original's name and other bytes, for originals still missing.
    pub different: Vec<DifferentFile>,
    /// The originals still missing.
    pub missing: Vec<MissingOriginal>,
    /// The files looked at.
    pub looked_at: u32,
    /// Stopped by the researcher before the folder was looked through.
    pub stopped: bool,
    /// Stopped at [`MAX_FILES`] files or [`MAX_DEPTH`] folders down: some were not looked at.
    pub cut_short: bool,
}

/// How far a search has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OriginalsProgress {
    /// Files looked at so far.
    pub looked_at: u32,
    /// Of those, the files read to their fingerprint: only those of a missing original's size
    /// or name are.
    pub hashed: u32,
}

/// A file a search read to its fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenFile {
    pub path: String,
    pub file_name: String,
    pub sha256: String,
}

/// What a search looked at, before it is set against the originals missing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Looked {
    pub seen: Vec<SeenFile>,
    pub looked_at: u32,
    pub stopped: bool,
    pub cut_short: bool,
}

/// Whether a search should read a file to its fingerprint: one of a missing original's size
/// may be it, one of its name is read to say whether it is or is different.
pub fn worth_reading(missing: &[MissingOriginal], file_name: &str, size: u64) -> bool {
    missing
        .iter()
        .any(|m| m.size_bytes == size || same_name(&m.file_name, file_name))
}

/// Names compared as both systems may write them: letter case aside.
fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Sets the files read against the originals missing. An original is found by a file of its
/// fingerprint, the one of its own name first when several hold the same bytes, else the first
/// in the order they were seen. A file of its name but other bytes is listed as different for an
/// original still missing; one found elsewhere needs no word of it.
pub fn set_against(folder: &str, missing: Vec<MissingOriginal>, looked: Looked) -> OriginalsSearch {
    let mut by_sha: BTreeMap<String, Vec<&SeenFile>> = BTreeMap::new();
    for seen in &looked.seen {
        by_sha
            .entry(seen.sha256.to_lowercase())
            .or_default()
            .push(seen);
    }
    let mut found = Vec::new();
    let mut different = Vec::new();
    let mut still = Vec::new();
    for original in missing {
        let candidates = by_sha
            .get(&original.sha256.to_lowercase())
            .cloned()
            .unwrap_or_default();
        let chosen = candidates
            .iter()
            .find(|s| same_name(&s.file_name, &original.file_name))
            .or_else(|| candidates.first());
        if let Some(file) = chosen {
            found.push(FoundOriginal {
                path: original.path.clone(),
                found: file.path.clone(),
                sha256: original.sha256.to_lowercase(),
                documents: original.documents.clone(),
            });
            continue;
        }
        for file in looked
            .seen
            .iter()
            .filter(|s| same_name(&s.file_name, &original.file_name))
        {
            different.push(DifferentFile {
                found: file.path.clone(),
                file_name: file.file_name.clone(),
                documents: original.documents.clone(),
            });
        }
        still.push(original);
    }
    OriginalsSearch {
        folder: folder.to_string(),
        found,
        different,
        missing: still,
        looked_at: looked.looked_at,
        stopped: looked.stopped,
        cut_short: looked.cut_short,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn missing(path: &str, sha: &str, size: u64, title: &str) -> MissingOriginal {
        MissingOriginal {
            path: path.into(),
            file_name: crate::project_file::last_part(path).into(),
            sha256: sha.into(),
            size_bytes: size,
            documents: vec![title.into()],
        }
    }

    fn seen(path: &str, sha: &str) -> SeenFile {
        SeenFile {
            path: path.into(),
            file_name: crate::project_file::last_part(path).into(),
            sha256: sha.into(),
        }
    }

    #[test]
    fn an_original_is_found_by_its_fingerprint_whatever_its_name() {
        let wanted = vec![
            missing(r"C:\Archives\lettre 1.pdf", "aa", 10, "Letter of 1915"),
            missing(r"C:\Archives\carte.jpg", "bb", 20, "Map of Kayes"),
            missing(r"C:\Archives\lettre 2.pdf", "cc", 30, "Letter of 1916"),
        ];
        let looked = Looked {
            seen: vec![
                // Renamed, and moved into a sub-folder.
                seen("/Users/ama/Scans/1915/scan 0001.pdf", "AA"),
                // The same name, other bytes: never linked.
                seen("/Users/ama/Scans/carte.jpg", "dd"),
            ],
            looked_at: 7,
            stopped: false,
            cut_short: false,
        };
        let search = set_against("/Users/ama/Scans", wanted, looked);
        assert_eq!(search.found.len(), 1);
        assert_eq!(search.found[0].path, r"C:\Archives\lettre 1.pdf");
        assert_eq!(search.found[0].found, "/Users/ama/Scans/1915/scan 0001.pdf");
        assert_eq!(search.found[0].sha256, "aa");
        assert_eq!(search.different.len(), 1);
        assert_eq!(search.different[0].found, "/Users/ama/Scans/carte.jpg");
        assert_eq!(search.different[0].documents, ["Map of Kayes"]);
        // A partial find: what is still missing is said.
        let still: Vec<&str> = search.missing.iter().map(|m| m.path.as_str()).collect();
        assert_eq!(
            still,
            [r"C:\Archives\carte.jpg", r"C:\Archives\lettre 2.pdf"]
        );
        assert_eq!(search.looked_at, 7);
    }

    #[test]
    fn of_several_copies_the_one_of_its_own_name_is_taken() {
        let wanted = vec![missing("/a/lettre.pdf", "aa", 10, "Letter")];
        let looked = Looked {
            seen: vec![seen("/b/copie.pdf", "aa"), seen("/b/sous/Lettre.PDF", "aa")],
            ..Looked::default()
        };
        let search = set_against("/b", wanted, looked);
        assert_eq!(search.found[0].found, "/b/sous/Lettre.PDF");
        assert!(search.missing.is_empty());
        assert!(search.different.is_empty());
    }

    #[test]
    fn only_a_file_of_a_missing_size_or_name_is_read() {
        let wanted = vec![missing("/a/Lettre.pdf", "aa", 10, "Letter")];
        assert!(worth_reading(&wanted, "anything.pdf", 10));
        assert!(worth_reading(&wanted, "lettre.PDF", 99));
        assert!(!worth_reading(&wanted, "other.pdf", 11));
    }
}
