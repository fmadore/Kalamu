//! A project's originals looked for in a folder the researcher chose (#213): its files and those
//! of its sub-folders listed, down to [`MAX_DEPTH`] folders and up to [`MAX_FILES`] files, and
//! each one of a missing original's size or name read to its fingerprint. Files are only read,
//! never moved or changed; links are not followed, so a folder that links back to itself is not
//! walked for ever. The signal stops it between files and within a large one.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use kalamu_core::StopSignal;
use kalamu_core::originals::{
    Looked, MAX_DEPTH, MAX_FILES, MissingOriginal, OriginalsProgress, SeenFile, worth_reading,
};
use sha2::{Digest, Sha256};

use crate::MediaError;

/// How far a search may go: [`MAX_DEPTH`] and [`MAX_FILES`], smaller in tests.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub depth: usize,
    pub files: u32,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            depth: MAX_DEPTH,
            files: MAX_FILES,
        }
    }
}

/// Looks through `folder` for the files `missing` names, by size or name, reading each such
/// file to its fingerprint; `progress` is told after each file. A folder that cannot be read
/// below the one chosen is passed over; the one chosen must be readable.
pub fn look_for(
    folder: &Path,
    missing: &[MissingOriginal],
    bounds: Bounds,
    stop: &StopSignal,
    progress: &mut dyn FnMut(OriginalsProgress),
) -> Result<Looked, MediaError> {
    let read_err = |path: &Path, e: std::io::Error| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    std::fs::read_dir(folder).map_err(|e| read_err(folder, e))?;
    let mut looked = Looked::default();
    let mut told = OriginalsProgress::default();
    // Depth first, each folder's entries by name, so the same folder is looked through alike.
    let mut folders: Vec<(PathBuf, usize)> = vec![(folder.to_path_buf(), 0)];
    while let Some((dir, depth)) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        let mut below = Vec::new();
        for entry in entries {
            if stop.is_stopped() {
                looked.stopped = true;
                return Ok(looked);
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            let path = entry.path();
            if kind.is_dir() {
                if depth < bounds.depth {
                    below.push((path, depth + 1));
                } else {
                    looked.cut_short = true;
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            if looked.looked_at >= bounds.files {
                looked.cut_short = true;
                return Ok(looked);
            }
            looked.looked_at += 1;
            told.looked_at = looked.looked_at;
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let size = entry.metadata().map(|m| m.len()).unwrap_or(u64::MAX);
            if worth_reading(missing, &file_name, size) {
                match fingerprint(&path, stop) {
                    Ok(Some(sha256)) => {
                        told.hashed += 1;
                        looked.seen.push(SeenFile {
                            path: path.display().to_string(),
                            file_name,
                            sha256,
                        });
                    }
                    Ok(None) => {
                        looked.stopped = true;
                        return Ok(looked);
                    }
                    // A file that cannot be read is no match.
                    Err(_) => {}
                }
            }
            progress(told);
        }
        // Reversed, so the first by name is looked through first.
        folders.extend(below.into_iter().rev());
    }
    Ok(looked)
}

/// A file's SHA-256, lowercase hex; `None` when stopped part-way.
fn fingerprint(path: &Path, stop: &StopSignal) -> std::io::Result<Option<String>> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if stop.is_stopped() {
            return Ok(None);
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(Some(hex::encode(hasher.finalize())))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn wanted(name: &str, bytes: &[u8]) -> MissingOriginal {
        MissingOriginal {
            path: format!(r"C:\Archives\{name}"),
            file_name: name.into(),
            sha256: kalamu_core::fingerprint::sha256_hex(bytes),
            size_bytes: bytes.len() as u64,
            documents: vec![name.into()],
        }
    }

    fn write(path: &Path, bytes: &[u8]) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn files_of_a_missing_size_or_name_are_read_in_every_sub_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            &root.join("1915").join("box 2").join("scan 1.pdf"),
            b"a letter",
        );
        write(&root.join("carte.jpg"), b"another map, longer");
        write(&root.join("notes.txt"), b"not of any size wanted at all");
        let missing = [
            wanted("lettre.pdf", b"a letter"),
            wanted("carte.jpg", b"a map"),
        ];
        let mut told = Vec::new();
        let looked = look_for(
            root,
            &missing,
            Bounds::default(),
            &StopSignal::default(),
            &mut |p| told.push(p),
        )
        .unwrap();
        assert_eq!(looked.looked_at, 3);
        let mut names: Vec<&str> = looked.seen.iter().map(|s| s.file_name.as_str()).collect();
        names.sort_unstable();
        // The letter by its size, the map by its name; the notes are never read.
        assert_eq!(names, ["carte.jpg", "scan 1.pdf"]);
        assert_eq!(told.last().map(|p| p.hashed), Some(2));
        assert!(!looked.stopped && !looked.cut_short);
        // The files are as they were.
        assert_eq!(
            std::fs::read(root.join("carte.jpg")).unwrap(),
            b"another map, longer"
        );
    }

    #[test]
    fn a_search_stops_when_asked_and_at_its_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for i in 0..5 {
            write(&root.join(format!("f{i}.pdf")), b"x");
        }
        write(&root.join("a").join("b").join("deep.pdf"), b"x");
        let missing = [wanted("lettre.pdf", b"x")];
        let stop = StopSignal::default();
        stop.stop();
        let looked = look_for(root, &missing, Bounds::default(), &stop, &mut |_| {}).unwrap();
        assert!(looked.stopped);
        assert!(looked.seen.is_empty());

        let few = Bounds {
            depth: 12,
            files: 3,
        };
        let looked = look_for(root, &missing, few, &StopSignal::default(), &mut |_| {}).unwrap();
        assert!(looked.cut_short);
        assert_eq!(looked.looked_at, 3);

        let shallow = Bounds {
            depth: 1,
            files: 100,
        };
        let looked =
            look_for(root, &missing, shallow, &StopSignal::default(), &mut |_| {}).unwrap();
        assert!(looked.cut_short, "a folder too deep is said");
        assert!(!looked.seen.iter().any(|s| s.file_name == "deep.pdf"));
    }

    #[test]
    fn a_folder_that_cannot_be_read_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let none = dir.path().join("not there");
        assert!(
            look_for(
                &none,
                &[],
                Bounds::default(),
                &StopSignal::default(),
                &mut |_| {}
            )
            .is_err()
        );
    }
}
