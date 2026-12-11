//! A second place for the copies (#304): a folder the researcher chose, often one a cloud
//! service keeps in sync, where the newest daily copy goes too, so a lost or broken computer
//! does not take every copy with it
//! ([decision](../../../../docs/decisions/2026-12-02-safety-copies-second-place.md)).
//!
//! Only finished copies go there, never the live database: a copy is whole and flushed before
//! it is named, which is what a folder a sync client reads needs. One copy is kept there, in a
//! folder of Kalamu's own ([`SECOND_FOLDER`]); Kalamu removes there only the file it put there
//! itself, as its record names it. The copies there are never read: a service may show a file
//! that is not on the disk, which reading would download. What Settings shows comes from the
//! record (`second-place.json` in the copies folder), less a copy the researcher deleted from
//! the folder: whether its name is still listed there is asked of the system, which reads no
//! content and downloads nothing, and a copy gone is put there again at the next send (#381).

use std::path::{Path, PathBuf};

use kalamu_core::{StoreError, Timestamp};
use serde::{Deserialize, Serialize};

use super::{CopyKind, Protection, SPARE_BYTES, copies, io, sync};

/// The folder Kalamu makes inside the folder chosen, the only one it writes to there.
pub const SECOND_FOLDER: &str = "Kalamu safety copies";

/// Kalamu's record of the second place, in the copies folder.
const RECORD: &str = "second-place.json";

/// A copy put in the second place, as Kalamu recorded it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sent {
    /// Its file name there, the same as in the copies folder.
    pub name: String,
    /// When the copy was made: the date of the database it holds.
    pub made: Timestamp,
    pub bytes: u64,
    /// When it was put there.
    pub at: Timestamp,
}

/// The second place as Kalamu recorded it.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondPlace {
    /// The folder the researcher chose.
    pub chosen: PathBuf,
    /// The folder of Kalamu's own in it, where the copy goes.
    pub folder: PathBuf,
    /// The copy Kalamu put there last.
    pub sent: Option<Sent>,
}

/// What became of the newest copy, sent to the second place.
#[derive(Debug, Clone, PartialEq)]
pub enum Sending {
    /// Put there, the one put there before removed.
    Sent(Sent),
    /// The newest daily copy is already there.
    AlreadyThere,
    /// No daily copy has been made yet.
    NoCopy,
    /// Not sent: that disk would have kept less than [`SPARE_BYTES`] free.
    Skipped { needed: u64, free: u64 },
    /// The folder chosen is not there (a disk unplugged, a service signed out), as the system
    /// says it.
    Unreachable(String),
    /// Writing it failed, and why; nothing was left half written.
    Failed(String),
    /// The newest copy is there, sent now or before, but a copy put there earlier could not
    /// be removed yet, and why: it is tried again at every send. Never said as a failure, so
    /// no one is told that no copy went there when one did (#381).
    EarlierLeft(String),
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    folder: PathBuf,
    #[serde(default)]
    sent: Option<Sent>,
    /// The copy being written, so what a copy cut short left is removed at the next send.
    #[serde(default)]
    writing: Option<String>,
    /// Copies put there before that could not be removed yet (a file held open by a sync
    /// client, a folder made read-only): tried again at every send, before it says the copy is
    /// there, so one copy is kept there, never an older one forgotten beside it.
    #[serde(default)]
    leftover: Vec<String>,
}

/// The folder the copy goes to in the folder chosen: [`SECOND_FOLDER`] inside it, or the folder
/// itself when it already has that name.
pub fn copies_folder(chosen: &Path) -> PathBuf {
    if chosen.file_name().is_some_and(|n| n == SECOND_FOLDER) {
        chosen.to_path_buf()
    } else {
        chosen.join(SECOND_FOLDER)
    }
}

/// The name a copy is written under before it is whole: `~` before and `.tmp` after, names most
/// sync clients leave alone.
fn temporary(name: &str) -> String {
    format!("~{name}.tmp")
}

impl Protection {
    /// The second place, when the researcher chose one.
    /// A copy the record names but that is no longer in the folder is not said to be there.
    pub fn second_place(&self) -> Option<SecondPlace> {
        let record = self.record()?;
        let folder = copies_folder(&record.folder);
        let sent = record
            .sent
            .filter(|s| !gone(&record.folder, &folder, &s.name));
        Some(SecondPlace {
            folder,
            chosen: record.folder,
            sent,
        })
    }

    /// Keeps copies in `chosen` from now; the caller has checked the folder. Choosing again the
    /// folder in use keeps the record of the copy there. Nothing is written in the folder yet.
    pub fn set_second_place(&self, chosen: &Path) -> Result<SecondPlace, StoreError> {
        let _held = self.hold_sending();
        let record = match self.record() {
            Some(record) if record.folder == chosen => record,
            _ => Record {
                folder: chosen.to_path_buf(),
                ..Record::default()
            },
        };
        self.write_record(&record)?;
        let folder = copies_folder(&record.folder);
        let sent = record
            .sent
            .filter(|s| !gone(&record.folder, &folder, &s.name));
        Ok(SecondPlace {
            folder,
            chosen: record.folder,
            sent,
        })
    }

    /// No second place any more. The copy there stays: it is the researcher's to delete.
    pub fn forget_second_place(&self) -> Result<(), StoreError> {
        let _held = self.hold_sending();
        match std::fs::remove_file(self.folder.join(RECORD)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(e)),
            _ => Ok(()),
        }
    }

    /// Puts the newest daily copy in the second place, when there is one and the copy is not
    /// there yet; `None` when there is no second place.
    pub fn send_to_second_place(&self) -> Option<Sending> {
        self.send_at(Timestamp::now())
    }

    pub(crate) fn send_at(&self, now: Timestamp) -> Option<Sending> {
        let _held = self.hold_sending();
        let mut record = self.record()?;
        Some(self.send_with(&mut record, now))
    }

    fn send_with(&self, record: &mut Record, now: Timestamp) -> Sending {
        if !record.folder.is_dir() {
            return Sending::Unreachable(format!("{} is not there", record.folder.display()));
        }
        let Some(copy) = self
            .copies()
            .into_iter()
            .find(|c| c.kind == CopyKind::Daily)
        else {
            return Sending::NoCopy;
        };
        let folder = copies_folder(&record.folder);
        // Told by the record, never by the file's content, which may be online only; only a
        // copy deleted from the folder is put there again (#381).
        if record
            .sent
            .as_ref()
            .is_some_and(|s| s.name == copy.name && !gone(&record.folder, &folder, &s.name))
        {
            return match self.remove_leftover(&folder, record) {
                Ok(()) => Sending::AlreadyThere,
                Err(e) => Sending::EarlierLeft(e),
            };
        }
        if let Err(e) = std::fs::create_dir_all(&folder) {
            return Sending::Unreachable(e.to_string());
        }
        if let Some(left) = record.writing.take().filter(|n| ours(n)) {
            let _ = std::fs::remove_file(folder.join(temporary(&left)));
        }
        let free = match (self.free_space)(&folder) {
            Ok(free) => free,
            Err(e) => return Sending::Unreachable(e.to_string()),
        };
        let needed = copy.bytes;
        if free < needed.saturating_add(SPARE_BYTES) {
            let _ = self.write_record(record);
            return Sending::Skipped { needed, free };
        }
        record.writing = Some(copy.name.clone());
        if let Err(e) = self.write_record(record) {
            return Sending::Failed(e.to_string());
        }
        let partial = folder.join(temporary(&copy.name));
        let written = std::fs::copy(self.folder.join(&copy.name), &partial)
            .map_err(io)
            .and_then(|_| sync(&partial))
            .and_then(|()| std::fs::rename(&partial, folder.join(&copy.name)).map_err(io));
        if let Err(e) = written {
            let _ = std::fs::remove_file(&partial);
            record.writing = None;
            let _ = self.write_record(record);
            return Sending::Failed(e.to_string());
        }
        // The new copy is whole there: only now does the one before go. It is recorded as
        // left over first, so a removal that fails is tried again rather than forgotten.
        if let Some(before) = record
            .sent
            .take()
            .filter(|s| s.name != copy.name && ours(&s.name))
            && !record.leftover.contains(&before.name)
        {
            record.leftover.push(before.name);
        }
        let sent = Sent {
            name: copy.name,
            made: copy.made,
            bytes: copy.bytes,
            at: now,
        };
        record.sent = Some(sent.clone());
        record.writing = None;
        if let Err(e) = self.write_record(record) {
            return Sending::Failed(e.to_string());
        }
        match self.remove_leftover(&folder, record) {
            Ok(()) => Sending::Sent(sent),
            Err(e) => Sending::EarlierLeft(e),
        }
    }

    /// Removes the copies put there before that are still recorded as left over, and writes
    /// the record of those that remain; why one could not be removed, when one could not. A
    /// copy already gone counts as removed.
    fn remove_leftover(&self, folder: &Path, record: &mut Record) -> Result<(), String> {
        if record.leftover.is_empty() {
            return Ok(());
        }
        let mut failed = None;
        record.leftover.retain(|name| {
            if !ours(name) || record.sent.as_ref().is_some_and(|s| &s.name == name) {
                return false;
            }
            match std::fs::remove_file(folder.join(name)) {
                Ok(()) => false,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                Err(e) => {
                    failed.get_or_insert_with(|| format!("{name}: {e}"));
                    true
                }
            }
        });
        let written = self.write_record(record).map_err(|e| e.to_string());
        match failed {
            Some(why) => Err(format!(
                "an earlier copy could not be removed from the second place ({why})"
            )),
            None => written,
        }
    }

    fn hold_sending(&self) -> std::sync::MutexGuard<'_, ()> {
        self.sending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The record, when there is one that reads.
    fn record(&self) -> Option<Record> {
        let text = std::fs::read_to_string(self.folder.join(RECORD)).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// The record written whole through a file beside it, so a crash never leaves half of it.
    fn write_record(&self, record: &Record) -> Result<(), StoreError> {
        std::fs::create_dir_all(&self.folder).map_err(io)?;
        let json = serde_json::to_string_pretty(record)
            .map_err(|e| StoreError::Database(e.to_string()))?;
        let path = self.folder.join(RECORD);
        let pending = self.folder.join(format!("{RECORD}.pending"));
        std::fs::write(&pending, json).map_err(io)?;
        std::fs::rename(&pending, &path).map_err(io)
    }
}

/// Whether the copy `name` is no longer in `folder`, the folder of Kalamu's own in `chosen`:
/// asked of the system's listing, which reads no content, so a file a service keeps online only
/// is still there and is not downloaded. iCloud Drive may stand a file it removed from the disk
/// as `.name.icloud`, which counts as the file. Never gone while `chosen` cannot be reached (a
/// drive unplugged says nothing of the copy on it), nor when the system cannot tell.
fn gone(chosen: &Path, folder: &Path, name: &str) -> bool {
    let absent = |path: PathBuf| matches!(path.try_exists(), Ok(false));
    chosen.is_dir() && absent(folder.join(name)) && absent(folder.join(format!(".{name}.icloud")))
}

/// Whether `name` is one of the copies' file names: a record edited by hand never removes
/// another file, nor one in another folder.
fn ours(name: &str) -> bool {
    copies::parse(name).is_some()
}
