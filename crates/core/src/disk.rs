//! A full disk, told the same way wherever it happens: by the error's kind, never by its words,
//! which differ between systems and languages. A write that fails for want of space pauses the
//! job that made it ([`crate::JobHold::DiskFull`]) rather than failing it, and work that writes
//! much asks first whether the disk has room ([`ROOM_TO_WORK`]).

use std::io::{Error, ErrorKind};

/// The id the interface words a full disk by, whichever work met it: one plain message
/// everywhere.
pub const FULL_CODE: &str = "disk.full";

/// The free space work that writes much leaves on the disk of Kalamu's data folder at least:
/// the same gigabyte the job database's copies keep free
/// ([decision](../../../docs/decisions/2026-11-25-job-database-protected.md)). Below it, a
/// job does not start and is paused, saying how much is free.
pub const ROOM_TO_WORK: u64 = 1 << 30;

/// The free space a job's results folder keeps at least before the job starts: its files are
/// small beside the database (text, JSON, a searchable PDF about as large as the scan), so a
/// quarter of a gigabyte, enough for a long PDF's searchable copy.
pub const ROOM_FOR_RESULTS: u64 = 256 << 20;

/// The id the interface words work refused before it wrote anything, for want of room: the
/// free space found and what the work needs, both in bytes.
pub const SHORT_CODE: &str = "disk.short";

/// The room a file of about `bytes` needs on the disk it is written to before the writing
/// starts: the file, and [`ROOM_FOR_RESULTS`] beside it, so that a file larger than its estimate
/// does not fill the disk to its last byte.
pub fn room_to_write(bytes: u64) -> u64 {
    bytes.saturating_add(ROOM_FOR_RESULTS)
}

/// The room the disk of Kalamu's data folder needs before a file of `bytes` is opened into it
/// (a project file's rows, texts and originals): what the file carries, and [`ROOM_TO_WORK`]
/// still free after it, the rule every job keeps.
pub fn room_to_take_in(bytes: u64) -> u64 {
    bytes.saturating_add(ROOM_TO_WORK)
}

/// Work refused before it wrote anything: the disk has `free` bytes, where the work needs
/// `needed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooLittleRoom {
    pub free: u64,
    pub needed: u64,
}

/// Whether `free` bytes are room enough for work that needs `needed`.
pub fn room(free: u64, needed: u64) -> Result<(), TooLittleRoom> {
    if free < needed {
        Err(TooLittleRoom { free, needed })
    } else {
        Ok(())
    }
}

/// Whether `error` says the disk (or the researcher's quota on it) is full: `StorageFull` on
/// every system (`ENOSPC`, `ERROR_DISK_FULL`, `ERROR_HANDLE_DISK_FULL`), and `QuotaExceeded`
/// (`EDQUOT`), which is the same for the researcher.
pub fn is_full(error: &Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    )
}

/// Whether `error`, or an I/O error it was caused by, says the disk is full: a library may
/// wrap the system's error in one of its own.
pub fn caused_by_full(error: &(dyn std::error::Error + 'static)) -> bool {
    let mut cause = Some(error);
    while let Some(e) = cause {
        if let Some(io) = e.downcast_ref::<Error>()
            && is_full(io)
        {
            return true;
        }
        cause = e.source();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_is_told_by_the_kind_not_the_words() {
        assert!(is_full(&Error::from(ErrorKind::StorageFull)));
        assert!(is_full(&Error::from(ErrorKind::QuotaExceeded)));
        // Words that say "full" are not enough, nor another failure.
        assert!(!is_full(&Error::other("No space left on device")));
        assert!(!is_full(&Error::from(ErrorKind::PermissionDenied)));
    }

    #[test]
    fn a_file_is_written_only_with_its_size_and_a_margin_free() {
        let bytes = 3 << 30;
        assert_eq!(room_to_write(bytes), bytes + ROOM_FOR_RESULTS);
        assert!(room(room_to_write(bytes), room_to_write(bytes)).is_ok());
        assert_eq!(
            room(bytes, room_to_write(bytes)),
            Err(TooLittleRoom {
                free: bytes,
                needed: bytes + ROOM_FOR_RESULTS
            })
        );
        // A size past what any disk holds asks for all of it, never wraps to little.
        assert_eq!(room_to_write(u64::MAX), u64::MAX);
    }

    #[test]
    fn a_file_is_taken_in_only_with_the_working_room_left_after_it() {
        let bytes = 200 << 20;
        assert_eq!(room_to_take_in(bytes), bytes + ROOM_TO_WORK);
        assert!(room(ROOM_TO_WORK, room_to_take_in(bytes)).is_err());
        assert_eq!(room_to_take_in(u64::MAX), u64::MAX);
    }

    #[test]
    fn a_full_disk_is_found_under_a_wrapping_error() {
        #[derive(Debug)]
        struct Wrapped(Error);
        impl std::fmt::Display for Wrapped {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "could not write")
            }
        }
        impl std::error::Error for Wrapped {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }
        assert!(caused_by_full(&Wrapped(Error::from(
            ErrorKind::StorageFull
        ))));
        assert!(!caused_by_full(&Wrapped(Error::from(ErrorKind::NotFound))));
    }
}
