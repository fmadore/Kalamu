//! Every file under a folder, read from the folders' listings only: no file is opened, so a
//! folder of many gigabytes and tens of thousands of files is walked in the time its listings
//! take. Links are not followed (a link to a folder elsewhere is not Kalamu's to count or copy),
//! and a folder that cannot be listed is counted and passed over.

use std::fs::Metadata;
use std::path::{Path, PathBuf};

/// Calls `each` with every regular file under `root`, by its path relative to `root`, with its
/// metadata; `skip` leaves out a file or folder (and all it holds) by its relative path. Returns
/// how many entries could not be read.
pub(crate) fn walk(
    root: &Path,
    skip: &dyn Fn(&Path) -> bool,
    each: &mut dyn FnMut(&Path, &Metadata),
) -> u64 {
    let mut unreadable = 0;
    let mut folders: Vec<PathBuf> = vec![PathBuf::new()];
    while let Some(rel) = folders.pop() {
        let Ok(listing) = std::fs::read_dir(root.join(&rel)) else {
            unreadable += 1;
            continue;
        };
        for entry in listing {
            let Ok(entry) = entry else {
                unreadable += 1;
                continue;
            };
            let child = rel.join(entry.file_name());
            if skip(&child) {
                continue;
            }
            // The entry's own metadata: a link is a link, never what it points to.
            let Ok(meta) = entry.metadata() else {
                unreadable += 1;
                continue;
            };
            if meta.is_dir() {
                folders.push(child);
            } else if meta.is_file() {
                each(&child, &meta);
            }
        }
    }
    unreadable
}

/// A relative path as stored in a request: its parts, so it reads the same on every system.
pub(crate) fn parts(rel: &Path) -> Vec<String> {
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect()
}

/// A relative path from its stored parts; `None` for one that would leave the folder.
pub(crate) fn from_parts(parts: &[String]) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    for part in parts {
        let one = Path::new(part);
        let plain = one.components().count() == 1
            && matches!(
                one.components().next(),
                Some(std::path::Component::Normal(_))
            );
        if !plain {
            return None;
        }
        path.push(part);
    }
    (!path.as_os_str().is_empty()).then_some(path)
}

/// The first part of a relative path, the name of the file or folder at the top of the data
/// folder it lies under.
pub(crate) fn top(rel: &Path) -> String {
    rel.components()
        .next()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .unwrap_or_default()
}
