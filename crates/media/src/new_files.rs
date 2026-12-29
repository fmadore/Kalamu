//! A project's folder looked in for what is new (#589): its files of a kind Kalamu reads set
//! against what the project holds and what was left out ([`Known`]). Only names, sizes and dates
//! are read, and the content of a file that may be one the project holds, renamed, which nothing
//! else tells. Files are never moved or changed. A program's files (hidden, half-written), empty
//! ones and those Kalamu wrote are passed over.

use std::collections::HashSet;
use std::ops::ControlFlow;
use std::path::Path;

use kalamu_core::new_files::{
    FolderFile, Known, Look, LookIn, NewFile, ProjectFolders, mostly_held, same_place,
};
use kalamu_core::progress::LookProgress;
use kalamu_core::{InputKind, StopSignal};

use crate::look_for::fingerprint;
use crate::walk::{Bounds, Met, Stamp, walk};
use crate::{MediaError, is_a_programs};

/// Whether Kalamu wrote the file at this path, whose folder holds files of these names.
pub type Ours<'a> = &'a dyn Fn(&Path, &HashSet<&str>) -> bool;

/// What the looks in a project's folders share.
pub struct Looking<'a> {
    pub folders: &'a ProjectFolders,
    pub known: &'a Known,
    /// Asked by the researcher, who is shown what was left out too. As a project opens, a look
    /// passes over it.
    pub asked: bool,
    pub ours: Ours<'a>,
    /// Kalamu's data folder, never looked in.
    pub data: &'a Path,
    pub bounds: Bounds,
    pub stop: &'a StopSignal,
}

/// What a look in one folder gave.
#[derive(Debug, Default)]
pub struct LookedIn {
    pub new: Vec<NewFile>,
    /// There at the first look, or left out since; listed only when asked.
    pub left_out: Vec<NewFile>,
    /// To keep: what this look left out, what Kalamu wrote, and the fingerprints it read.
    pub noted: Vec<FolderFile>,
    /// A folder only guessed to be the project's, which most of what it holds says it is not.
    pub not_the_projects: bool,
    pub stopped: bool,
    pub cut_short: bool,
}

/// A file the project does not hold, as far as its name, size and date tell.
struct Candidate<'a> {
    met: &'a Met,
    path: String,
    kind: InputKind,
    stamp: Stamp,
    /// Left out before this look.
    left_out: bool,
}

impl Candidate<'_> {
    /// What is kept of it.
    fn note(&self, sha256: Option<String>, left_out: bool) -> FolderFile {
        FolderFile {
            path: self.path.clone(),
            size_bytes: self.stamp.size,
            modified_ms: self.stamp.modified_ms,
            sha256,
            left_out,
        }
    }
}

/// One folder's files, set against what the project holds.
#[derive(Default)]
struct Files<'a> {
    held: usize,
    others: Vec<Candidate<'a>>,
    /// Those Kalamu wrote, met for the first time: left out from now on, so that a look need
    /// not ask again what each was written from.
    written: Vec<FolderFile>,
}

/// Looks in one folder; `progress` is told as it goes. The folder must be readable.
pub fn look_in(
    look: &LookIn,
    shared: &Looking<'_>,
    progress: &mut dyn FnMut(LookProgress),
) -> Result<LookedIn, MediaError> {
    let root = Path::new(&look.folder);
    let data = shared.data.display().to_string();
    let enters = |path: &Path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let path = path.display().to_string();
        look.deep
            && !is_a_programs(&name)
            && shared.folders.enters(&path)
            && !same_place(&path, &data)
    };
    let mut looked = LookedIn::default();
    let mut told = LookProgress::default();
    let walked = walk(
        root,
        shared.bounds,
        shared.stop,
        &enters,
        &mut |dir, files| {
            told.looked_at += u32::try_from(files.len()).unwrap_or(u32::MAX);
            progress(told);
            let files = set_against(files, look, shared);
            if look.look == Look::Guessed {
                let there = files.others.iter();
                let there = there.filter(|f| look.was_there(f.stamp.came_ms)).count();
                if !mostly_held(files.held, there) {
                    looked.not_the_projects = true;
                    return ControlFlow::Break(());
                }
            }
            looked.noted.extend(files.written);
            let within = dir.strip_prefix(root).unwrap_or(Path::new(""));
            let within = within.display().to_string();
            for file in files.others {
                let read = told.hashed;
                sort(file, &within, look, shared, &mut looked, &mut told.hashed)?;
                if told.hashed != read {
                    progress(told);
                }
            }
            ControlFlow::Continue(())
        },
    )?;
    if looked.not_the_projects {
        return Ok(LookedIn {
            not_the_projects: true,
            ..LookedIn::default()
        });
    }
    looked.stopped = walked.stopped;
    looked.cut_short = walked.cut_short;
    Ok(looked)
}

/// Sets one folder's files against what the project holds, those of a kind Kalamu reads.
fn set_against<'a>(files: &'a [Met], look: &LookIn, shared: &Looking<'_>) -> Files<'a> {
    let known = shared.known;
    let names: HashSet<&str> = files.iter().map(|f| f.file_name.as_str()).collect();
    let mut out = Files::default();
    for met in files.iter().filter(|f| !is_a_programs(&f.file_name)) {
        let path = met.path();
        // Kalamu keeps every path as text: one that is not could not be opened again.
        let (Some(kind), Some(text)) = (InputKind::from_path(&path), path.to_str()) else {
            continue;
        };
        // A subtitle file is imported by the researcher, not read by a job a folder starts.
        if kind.is_imported() {
            continue;
        }
        if known.holds_place(text) {
            out.held += 1;
            continue;
        }
        let Some(stamp) = met.stamp().filter(|stamp| stamp.size > 0) else {
            continue;
        };
        if known.holds_moved(&met.file_name, stamp.size, stamp.modified_ms) {
            out.held += 1;
            continue;
        }
        let file = Candidate {
            met,
            path: text.to_string(),
            kind,
            stamp,
            left_out: known.left_out(text, stamp.size, stamp.modified_ms),
        };
        if file.left_out && !shared.asked && look.look == Look::Again {
            continue;
        }
        if (shared.ours)(&path, &names) {
            if !file.left_out {
                out.written.push(file.note(None, true));
            }
            continue;
        }
        out.others.push(file);
    }
    out
}

/// Sets one file among the new ones, those left out, or neither: the project holds its content.
/// Breaks off when stopped while reading it.
fn sort(
    file: Candidate<'_>,
    within: &str,
    look: &LookIn,
    shared: &Looking<'_>,
    looked: &mut LookedIn,
    hashed: &mut u32,
) -> ControlFlow<()> {
    let known = shared.known;
    let left_out = file.left_out || look.was_there(file.stamp.came_ms);
    let mut noted = (left_out && !file.left_out).then(|| file.note(None, true));
    let mut held = false;
    if (shared.asked || !left_out) && known.may_hold(file.stamp.size, file.stamp.modified_ms) {
        let before = known.read_before(&file.path, file.stamp.size, file.stamp.modified_ms);
        let sha256 = match before {
            Some(sha256) => Some(sha256.to_string()),
            None => match fingerprint(&file.met.path(), shared.stop) {
                Ok(Some(sha256)) => {
                    *hashed += 1;
                    noted = Some(file.note(Some(sha256.clone()), left_out));
                    Some(sha256)
                }
                Ok(None) => return ControlFlow::Break(()),
                // One that cannot be read now is listed: adding it says why.
                Err(_) => None,
            },
        };
        held = sha256.is_some_and(|sha256| known.holds_content(&sha256));
    }
    looked.noted.extend(noted);
    if held || (left_out && !shared.asked) {
        return ControlFlow::Continue(());
    }
    let listed = NewFile {
        path: file.path,
        file_name: file.met.file_name.clone(),
        within: within.to_string(),
        kind: file.kind,
        size_bytes: file.stamp.size,
        modified_ms: file.stamp.modified_ms,
    };
    if left_out {
        looked.left_out.push(listed);
    } else {
        looked.new.push(listed);
    }
    ControlFlow::Continue(())
}

#[cfg(test)]
mod tests;
