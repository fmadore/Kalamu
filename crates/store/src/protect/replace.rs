//! A copy put in the database's place, and the database set aside: files moved, never lost, and
//! what a crash or a power cut stops halfway finished at the next launch.
//!
//! SQLite replays whatever log lies beside a database, whichever database wrote it, and its own
//! check passes afterwards (#632). So a copy is staged under names of this restore's own, the log
//! put in place is the one it staged or none, and what lies beside the database leaves with it.
//!
//! The order of the moves says how far a restore stopped halfway had come. The database's file
//! leaves first and comes back last: while it is in its place, so is its log. The copy's file
//! arrives before its log, so a log found without a database is the one of the database being set
//! aside. What was asked for stays written in the folder until the copy is in place.

use std::path::{Path, PathBuf};

use kalamu_core::{StoreError, Timestamp};

use super::{Copy, CopyKind, Note, Protection, copies, io, sidecar, sync};

/// What the next launch is to do ([`Request`]).
const REQUEST: &str = "open-at-next-launch.txt";

/// What a copy staged beside the database is named after it, before a number.
const STAGED: &str = ".restoring";

/// The files of a database: its own, then what SQLite keeps beside it while it is open.
const PARTS: [&str; 4] = ["", "-wal", "-shm", "-journal"];

/// How often, and how long apart, moving a file of the database is tried again: the process that
/// asked for a copy to be opened may still hold it for a moment as it ends.
const MOVE_TRIES: u32 = 40;
const MOVE_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

/// What the folder keeps of a copy asked for until it is in place, a line for each: the copy's
/// name, and the name the database is being set aside under once that has begun.
#[derive(Default)]
struct Request {
    /// Empty when the database is set aside for an empty one.
    copy: String,
    aside: String,
}

/// A copy staged beside the database, under names only this restore has.
struct Staged {
    file: PathBuf,
    /// Its write-ahead log, when the copy has one.
    log: Option<PathBuf>,
}

impl Staged {
    /// Removes what is still staged.
    fn remove(&self) {
        for part in [Some(&self.file), self.log.as_ref()].into_iter().flatten() {
            let _ = std::fs::remove_file(part);
        }
    }
}

impl Protection {
    /// The copy waiting to be opened at the next launch, by name.
    pub fn waiting(&self) -> Option<String> {
        Some(self.request().copy).filter(|name| !name.is_empty())
    }

    /// Asks for the copy `name` to be opened in place of the database at the next launch; the
    /// database is set aside then, not deleted. A file set aside may be asked for too: that is
    /// how opening a copy is undone.
    pub fn open_at_next_launch(&self, name: &str) -> Result<Copy, StoreError> {
        let copy = self
            .copies()
            .into_iter()
            .find(|c| c.name == name)
            .ok_or(StoreError::NotFound)?;
        self.ask_for(&copy.name, "")?;
        Ok(copy)
    }

    /// No copy is opened at the next launch after all.
    pub fn cancel_waiting(&self) -> Result<(), StoreError> {
        match std::fs::remove_file(self.folder.join(REQUEST)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(e)),
            _ => Ok(()),
        }
    }

    fn request(&self) -> Request {
        let text = std::fs::read_to_string(self.folder.join(REQUEST)).unwrap_or_default();
        let mut lines = text.lines().map(|line| line.trim().to_owned());
        Request {
            copy: lines.next().unwrap_or_default(),
            aside: lines.next().unwrap_or_default(),
        }
    }

    /// Writes the request, on the disk before anything it speaks of is moved.
    fn ask_for(&self, copy: &str, aside: &str) -> Result<(), StoreError> {
        let file = self.folder.join(REQUEST);
        std::fs::write(&file, format!("{copy}\n{aside}")).map_err(io)?;
        sync(&file)
    }

    /// The request is done with: a launch that found it again would put the copy over newer work.
    /// Emptied when another program holds the file at that moment.
    fn forget_request(&self) {
        let file = self.folder.join(REQUEST);
        if std::fs::remove_file(&file).is_err() && file.exists() {
            let _ = std::fs::write(&file, "");
        }
    }

    /// What a restore stopped at an earlier launch left, before anything else is done: the copy it
    /// had staged is removed, and the log of a database half set aside goes after it.
    pub(super) fn tidy_stopped(&self) {
        remove_staged(&self.database);
        let request = self.request();
        let aside = self.folder.join(&request.aside);
        if is_aside(&request.aside) && aside.exists() && !self.database.exists() {
            for part in &PARTS[1..] {
                let (from, to) = (sidecar(&self.database, part), sidecar(&aside, part));
                if from.exists() && !to.exists() {
                    let _ = self.move_patiently(&from, &to);
                }
            }
        }
        if request.copy.is_empty() {
            self.forget_request();
        }
    }

    /// Opens the copy the researcher asked for at an earlier launch: the database set aside, the
    /// copy put in its place. A copy that cannot be opened is said by the note, and not tried at
    /// every launch: the request is forgotten whatever happens, unless no database is left.
    pub(super) fn restore_waiting(&self, now: Timestamp, name: &str) -> Note {
        let failed = |reason: String| Note::RestoreFailed {
            copy: name.to_owned(),
            reason,
        };
        let Some(copy) = self.copies().into_iter().find(|c| c.name == name) else {
            if self.database.exists() {
                self.forget_request();
            }
            return failed("the copy is no longer there".into());
        };
        match self.open_copy(&copy, now) {
            Ok(set_aside) => Note::Restored {
                copy: copy.name,
                set_aside,
            },
            Err(e) => failed(e.to_string()),
        }
    }

    /// Puts `copy` in the database's place, asked for in the folder until it is done or undone.
    /// The name the database was set aside under, now or at the launch that was stopped.
    pub(super) fn open_copy(
        &self,
        copy: &Copy,
        now: Timestamp,
    ) -> Result<Option<String>, StoreError> {
        let earlier = Some(self.request().aside)
            .filter(|name| is_aside(name) && self.folder.join(name).exists());
        let replaced = self
            .ask_for(&copy.name, "")
            .and_then(|()| self.replace_with(copy, now));
        if replaced.is_ok() || self.database.exists() {
            self.forget_request();
        }
        Ok(earlier.or(replaced?))
    }

    /// The database set aside for an empty one, whatever was asked for before.
    pub(super) fn start_empty(&self, now: Timestamp) -> Result<String, StoreError> {
        let set_aside = self.set_aside("", now)?;
        self.forget_request();
        Ok(set_aside.unwrap_or_default())
    }

    /// Never leaves the database's place empty for want of a copy: `copy` is staged beside it and
    /// flushed first (with its write-ahead log when it has one, as a file set aside does), only
    /// then is the database set aside, and the staged files renamed in. When any step fails, what
    /// was staged is removed and what was set aside put back, so the database is as it was.
    fn replace_with(&self, copy: &Copy, now: Timestamp) -> Result<Option<String>, StoreError> {
        let staged = self.stage(copy)?;
        let set_aside = match self.set_aside(&copy.name, now) {
            Ok(set_aside) => set_aside,
            Err(e) => {
                staged.remove();
                return Err(e);
            }
        };
        let placed = (self.moving)(&staged.file, &self.database).and_then(|()| match &staged.log {
            Some(log) => (self.moving)(log, &sidecar(&self.database, "-wal")),
            None => Ok(()),
        });
        if let Err(e) = placed {
            // Only the copy's file can be in place: its log comes last.
            let _ = std::fs::remove_file(&self.database);
            staged.remove();
            if let Some(name) = &set_aside {
                self.put_back(name)?;
            }
            return Err(io(e));
        }
        Ok(set_aside)
    }

    /// Copies `copy` beside the database, its log with it, and waits until the disk holds them.
    fn stage(&self, copy: &Copy) -> Result<Staged, StoreError> {
        let from = self.folder.join(&copy.name);
        let file = free_staging(&self.database);
        let log = sidecar(&from, "-wal");
        let staged = Staged {
            log: log.exists().then(|| sidecar(&file, "-wal")),
            file,
        };
        let copied = copy_flushed(&from, &staged.file).and_then(|()| match &staged.log {
            Some(to) => copy_flushed(&log, to),
            None => Ok(()),
        });
        if let Err(e) = copied {
            staged.remove();
            return Err(e);
        }
        Ok(staged)
    }

    /// Moves the database, with what lies beside it, into the folder under a name of its own;
    /// never deletes it. The name it was given, or none when there was no database. When a part
    /// cannot be moved, what was moved is put back. The name is written first in the request, for
    /// `copy` or for an empty database, so a launch after a stop finds what it began.
    fn set_aside(&self, copy: &str, now: Timestamp) -> Result<Option<String>, StoreError> {
        let there = PARTS.map(|part| (part, sidecar(&self.database, part)));
        let there: Vec<_> = there
            .into_iter()
            .filter(|(_, path)| path.exists())
            .collect();
        if there.is_empty() {
            return Ok(None);
        }
        std::fs::create_dir_all(&self.folder).map_err(io)?;
        let name = copies::free_name(&self.folder, CopyKind::SetAside, now);
        self.ask_for(copy, &name)?;
        let target = self.folder.join(&name);
        for (part, from) in &there {
            if let Err(e) = self.move_patiently(from, &sidecar(&target, part)) {
                self.put_back(&name)?;
                return Err(e);
            }
        }
        Ok((there[0].0.is_empty()).then_some(name))
    }

    /// Moves the database set aside as `name` back into its place with what lay beside it, its own
    /// file last.
    fn put_back(&self, name: &str) -> Result<(), StoreError> {
        let target = self.folder.join(name);
        for part in PARTS.iter().rev() {
            let from = sidecar(&target, part);
            if from.exists() {
                self.move_patiently(&from, &sidecar(&self.database, part))?;
            }
        }
        Ok(())
    }

    /// Renames `from` to `to`, tried again for a few seconds while another process (the one that
    /// just ended to open a copy) still holds it.
    fn move_patiently(&self, from: &Path, to: &Path) -> Result<(), StoreError> {
        let mut tries = 0;
        loop {
            match (self.moving)(from, to) {
                Ok(()) => return Ok(()),
                Err(e) if tries + 1 >= MOVE_TRIES || e.kind() == std::io::ErrorKind::NotFound => {
                    return Err(io(e));
                }
                Err(_) => {
                    tries += 1;
                    std::thread::sleep(MOVE_WAIT);
                }
            }
        }
    }
}

/// Whether `name` is one a database is set aside under: one file of the folder, never a path.
fn is_aside(name: &str) -> bool {
    copies::parse(name).is_some_and(|(kind, _)| kind == CopyKind::SetAside)
}

/// A name for a copy staged beside the database (`jobs.sqlite.restoring-1`) that no file has, nor
/// any log.
fn free_staging(database: &Path) -> PathBuf {
    let mut n = 1u32;
    loop {
        let staged = sidecar(database, &format!("{STAGED}-{n}"));
        if PARTS.iter().all(|part| !sidecar(&staged, part).exists()) {
            return staged;
        }
        n += 1;
    }
}

/// Removes every file a restore staged beside the database and did not put in place: each is a
/// copy of one still in the folder. Only one process has the data folder, so none is in use.
fn remove_staged(database: &Path) {
    let (Some(folder), Some(name)) = (database.parent(), database.file_name()) else {
        return;
    };
    let staged = format!("{}{STAGED}", name.to_string_lossy());
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(&staged) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Copies `from` to `to` and waits until the disk holds it.
fn copy_flushed(from: &Path, to: &Path) -> Result<(), StoreError> {
    std::fs::copy(from, to).map_err(io)?;
    sync(to)
}
