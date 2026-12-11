//! A second place for the copies (#304): the newest daily copy put in a folder the researcher
//! chose, one kept there, only Kalamu's own file removed; and a copy brought in from another
//! folder, checked before it is named.

use std::path::{Path, PathBuf};

use crate::protect::{Brought, Checked, CopyKind, Daily, Protection, SECOND_FOLDER, Sending};

use super::*;

/// 25 November 2026, noon, UTC; and each day after.
fn day(n: i64) -> Timestamp {
    Timestamp(1_795_608_000_000 + n * 86_400_000)
}

struct Place {
    dir: tempfile::TempDir,
    database: PathBuf,
    folder: PathBuf,
    /// The folder the researcher chose, as a synced folder would be.
    chosen: PathBuf,
}

impl Place {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let chosen = dir.path().join("OneDrive");
        std::fs::create_dir_all(&chosen).unwrap_or_else(|e| panic!("{e}"));
        Self {
            database: dir.path().join("jobs.sqlite"),
            folder: dir.path().join("backups"),
            chosen,
            dir,
        }
    }

    fn roomy(&self) -> Protection {
        Protection::new(self.database.clone(), self.folder.clone()).with_free_space(|_| Ok(1 << 50))
    }

    fn cramped(&self) -> Protection {
        Protection::new(self.database.clone(), self.folder.clone()).with_free_space(|_| Ok(4096))
    }

    /// A database with one job named `name`, closed, and its daily copy of `day`.
    fn copied(&self, name: &str, on: Timestamp) -> Result<(), StoreError> {
        let store = SqliteStore::open(&self.database)?;
        let mut job = job();
        job.name = name.into();
        store.create_job(&job)?;
        drop(store);
        let checked = self.roomy().check_at(on);
        assert!(
            matches!(checked, Checked::Sound(Daily::Made(_))),
            "{checked:?}"
        );
        Ok(())
    }

    fn there(&self) -> PathBuf {
        self.chosen.join(SECOND_FOLDER)
    }
}

/// The files in `folder`, sorted.
fn files(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map(|l| {
            l.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

fn io_err(e: std::io::Error) -> StoreError {
    StoreError::Database(e.to_string())
}

#[test]
fn nothing_is_sent_until_a_second_place_is_chosen() -> Result<(), StoreError> {
    let place = Place::new();
    place.copied("Letters", day(0))?;
    let protection = place.roomy();
    assert_eq!(protection.second_place(), None);
    assert_eq!(protection.send_at(day(0)), None);
    assert!(files(&place.chosen).is_empty());
    Ok(())
}

/// The newest daily copy goes there, whole, under its own name, in a folder of Kalamu's own;
/// sent again only when a newer one is made; the one before removed once the new one is there.
#[test]
fn the_newest_daily_copy_goes_there_and_one_is_kept() -> Result<(), StoreError> {
    let place = Place::new();
    let protection = place.roomy();
    protection.set_second_place(&place.chosen)?;
    assert_eq!(protection.send_at(day(0)), Some(Sending::NoCopy));

    place.copied("Letters", day(0))?;
    let Some(Sending::Sent(first)) = protection.send_at(day(0)) else {
        panic!("not sent");
    };
    assert!(first.name.starts_with("jobs-daily-"));
    assert_eq!(files(&place.there()), std::slice::from_ref(&first.name));
    // Byte for byte the copy on this computer, and a database that reads.
    assert_eq!(
        std::fs::read(place.there().join(&first.name)).map_err(io_err)?,
        std::fs::read(place.folder.join(&first.name)).map_err(io_err)?
    );
    crate::protect::check_database(&place.there().join(&first.name))?;
    assert_eq!(
        protection.second_place().and_then(|p| p.sent),
        Some(first.clone())
    );
    assert_eq!(protection.send_at(day(0)), Some(Sending::AlreadyThere));

    // A file of the researcher's there is never touched.
    std::fs::write(place.there().join("notes.txt"), "mine").map_err(io_err)?;
    place.copied("Maps", day(1))?;
    let Some(Sending::Sent(second)) = protection.send_at(day(1)) else {
        panic!("not sent");
    };
    assert_ne!(second.name, first.name);
    assert_eq!(
        files(&place.there()),
        [second.name.clone(), "notes.txt".into()]
    );
    Ok(())
}

/// The copy before cannot be removed (held by a sync client): the new one is there, the send
/// says the old one is left (not that the copy failed, #381), and every later send tries again until it is gone, so one copy is
/// kept there rather than an older one forgotten beside it.
#[test]
fn a_copy_before_that_cannot_be_removed_is_tried_again() -> Result<(), StoreError> {
    let place = Place::new();
    let protection = place.roomy();
    protection.set_second_place(&place.chosen)?;
    place.copied("Letters", day(0))?;
    let Some(Sending::Sent(first)) = protection.send_at(day(0)) else {
        panic!("not sent");
    };
    // A folder under the copy's name: removing it as a file fails on every system.
    let held = place.there().join(&first.name);
    std::fs::remove_file(&held).map_err(io_err)?;
    std::fs::create_dir(&held).map_err(io_err)?;
    std::fs::write(held.join("open"), "held").map_err(io_err)?;

    place.copied("Maps", day(1))?;
    let sent = protection.send_at(day(1));
    assert!(
        matches!(&sent, Some(Sending::EarlierLeft(why)) if why.contains(&first.name)),
        "{sent:?}"
    );
    let second = protection
        .second_place()
        .and_then(|p| p.sent)
        .unwrap_or_else(|| panic!("the new copy is recorded"));
    assert_ne!(second.name, first.name);
    assert!(place.there().join(&second.name).is_file());
    // Already there, yet the one before is still to remove: not done, and never said as a
    // copy that did not go there (#381).
    assert!(matches!(
        protection.send_at(day(1)),
        Some(Sending::EarlierLeft(_))
    ));

    // Let go of: the next send removes it.
    std::fs::remove_dir_all(&held).map_err(io_err)?;
    std::fs::write(&held, "old copy").map_err(io_err)?;
    assert_eq!(protection.send_at(day(1)), Some(Sending::AlreadyThere));
    assert_eq!(files(&place.there()), std::slice::from_ref(&second.name));
    Ok(())
}

/// Two computers sending to the same synced folder: each removes only the file it put there.
#[test]
fn another_computers_copy_there_is_left_alone() -> Result<(), StoreError> {
    let place = Place::new();
    let other = Place::new();
    let here = place.roomy();
    let there = Protection::new(other.database.clone(), other.folder.clone())
        .with_free_space(|_| Ok(1 << 50));
    here.set_second_place(&place.chosen)?;
    there.set_second_place(&place.chosen)?;
    place.copied("Letters", day(0))?;
    // The other computer's copy is a second later, so the names differ.
    other.copied("Maps", Timestamp(day(0).0 + 1000))?;
    assert!(matches!(here.send_at(day(0)), Some(Sending::Sent(_))));
    assert!(matches!(there.send_at(day(0)), Some(Sending::Sent(_))));
    assert_eq!(files(&place.there()).len(), 2);
    place.copied("Letters again", day(1))?;
    assert!(matches!(here.send_at(day(1)), Some(Sending::Sent(_))));
    let left = files(&place.there());
    assert_eq!(left.len(), 2, "{left:?}");
    assert!(
        left.iter().any(|n| n.contains("2026-11-25-120001")),
        "{left:?}"
    );
    Ok(())
}

#[test]
fn a_folder_gone_is_said_and_nothing_is_written() -> Result<(), StoreError> {
    let place = Place::new();
    place.copied("Letters", day(0))?;
    let protection = place.roomy();
    let gone = place.dir.path().join("USB stick");
    protection.set_second_place(&gone)?;
    assert!(matches!(
        protection.send_at(day(0)),
        Some(Sending::Unreachable(_))
    ));
    assert!(!gone.exists(), "the folder chosen is never made");
    // Back again: sent.
    std::fs::create_dir_all(&gone).map_err(io_err)?;
    assert!(matches!(protection.send_at(day(0)), Some(Sending::Sent(_))));
    Ok(())
}

/// The copy there deleted by hand (#381): no longer said to be there, and put there again at
/// the next send. A copy a service keeps online only is still listed, so it is never sent
/// again; nor while the folder chosen cannot be reached.
#[test]
fn a_copy_deleted_from_the_folder_is_put_there_again() -> Result<(), StoreError> {
    let place = Place::new();
    let protection = place.roomy();
    protection.set_second_place(&place.chosen)?;
    place.copied("Letters", day(0))?;
    let Some(Sending::Sent(first)) = protection.send_at(day(0)) else {
        panic!("not sent");
    };

    std::fs::remove_file(place.there().join(&first.name)).map_err(io_err)?;
    assert_eq!(protection.second_place().and_then(|p| p.sent), None);
    let Some(Sending::Sent(again)) = protection.send_at(day(0)) else {
        panic!("not sent again");
    };
    assert_eq!(again.name, first.name);
    assert_eq!(files(&place.there()), std::slice::from_ref(&first.name));
    assert_eq!(
        protection.second_place().and_then(|p| p.sent),
        Some(again.clone())
    );

    // Its whole folder deleted: made again.
    std::fs::remove_dir_all(place.there()).map_err(io_err)?;
    assert!(matches!(protection.send_at(day(0)), Some(Sending::Sent(_))));

    // iCloud Drive's stand-in for a file it removed from the disk is the file.
    std::fs::rename(
        place.there().join(&first.name),
        place.there().join(format!(".{}.icloud", first.name)),
    )
    .map_err(io_err)?;
    assert!(protection.second_place().and_then(|p| p.sent).is_some());
    assert_eq!(protection.send_at(day(0)), Some(Sending::AlreadyThere));

    // The folder chosen out of reach: the record stands, nothing is said gone.
    std::fs::remove_dir_all(&place.chosen).map_err(io_err)?;
    assert!(protection.second_place().and_then(|p| p.sent).is_some());
    Ok(())
}

#[test]
fn a_disk_too_full_is_said_and_nothing_is_written() -> Result<(), StoreError> {
    let place = Place::new();
    place.copied("Letters", day(0))?;
    let protection = place.cramped();
    protection.set_second_place(&place.chosen)?;
    assert!(matches!(
        protection.send_at(day(0)),
        Some(Sending::Skipped { free: 4096, needed }) if needed > 0
    ));
    assert!(files(&place.there()).is_empty());
    Ok(())
}

/// What a copy cut short left there is removed at the next send; a copy that cannot be
/// written leaves nothing behind.
#[test]
fn what_a_copy_cut_short_left_is_removed() -> Result<(), StoreError> {
    let place = Place::new();
    place.copied("Letters", day(0))?;
    let protection = place.roomy();
    protection.set_second_place(&place.chosen)?;
    let name = protection.copies()[0].name.clone();
    // As if Kalamu had stopped half-way: the record names the copy being written.
    let record = place.folder.join("second-place.json");
    let text = std::fs::read_to_string(&record).map_err(io_err)?;
    std::fs::write(
        &record,
        text.replace("\"writing\": null", &format!("\"writing\": \"{name}\"")),
    )
    .map_err(io_err)?;
    std::fs::create_dir_all(place.there()).map_err(io_err)?;
    std::fs::write(place.there().join(format!("~{name}.tmp")), "half").map_err(io_err)?;
    assert!(matches!(protection.send_at(day(0)), Some(Sending::Sent(_))));
    assert_eq!(files(&place.there()), [name]);
    Ok(())
}

/// Choosing the same folder again keeps what was sent; another folder starts afresh, and
/// forgetting the second place leaves the copy there.
#[test]
fn choosing_again_and_forgetting() -> Result<(), StoreError> {
    let place = Place::new();
    place.copied("Letters", day(0))?;
    let protection = place.roomy();
    protection.set_second_place(&place.chosen)?;
    assert!(matches!(protection.send_at(day(0)), Some(Sending::Sent(_))));
    let again = protection.set_second_place(&place.chosen)?;
    assert!(again.sent.is_some());
    assert_eq!(protection.send_at(day(0)), Some(Sending::AlreadyThere));
    // Removing the copy on disk and re-selecting the same folder reports `sent: None`.
    for entry in files(&place.there()) {
        std::fs::remove_file(place.there().join(&entry)).map_err(io_err)?;
    }
    assert_eq!(protection.set_second_place(&place.chosen)?.sent, None);
    assert!(matches!(protection.send_at(day(0)), Some(Sending::Sent(_))));

    let elsewhere = place.dir.path().join("Dropbox");
    std::fs::create_dir_all(&elsewhere).map_err(io_err)?;
    let moved = protection.set_second_place(&elsewhere)?;
    assert_eq!(moved.sent, None);
    assert_eq!(moved.folder, elsewhere.join(SECOND_FOLDER));
    assert!(matches!(protection.send_at(day(0)), Some(Sending::Sent(_))));

    protection.forget_second_place()?;
    assert_eq!(protection.second_place(), None);
    assert_eq!(files(&elsewhere.join(SECOND_FOLDER)).len(), 1);
    assert_eq!(
        files(&place.there()).len(),
        1,
        "the first folder's copy stays"
    );
    // A folder named as Kalamu's own is used as it is.
    let own = place.dir.path().join(SECOND_FOLDER);
    assert_eq!(protection.set_second_place(&own)?.folder, own);
    Ok(())
}

/// A copy brought in from another folder: checked, named with the date its name gives, then
/// opened as any copy; offered by itself never.
#[test]
fn a_copy_brought_in_is_checked_then_opened() -> Result<(), StoreError> {
    let lost = Place::new();
    lost.copied("Letters", day(0))?;
    let protection = lost.roomy();
    protection.set_second_place(&lost.chosen)?;
    let Some(Sending::Sent(sent)) = protection.send_at(day(0)) else {
        panic!("not sent");
    };

    // A new computer, with an empty database.
    let new = Place::new();
    drop(SqliteStore::open(&new.database)?);
    let fresh = new.roomy();
    let Brought::Ready(copy) = fresh.bring_in_at(&lost.there().join(&sent.name), day(3))? else {
        panic!("refused");
    };
    assert_eq!(copy.kind, CopyKind::BroughtIn);
    assert_eq!(copy.made, sent.made, "the date of the copy, not of today");
    assert_eq!(fresh.copies().len(), 1);
    assert!(!fresh.copies()[0].kind.offered());
    fresh.open_at_next_launch(&copy.name)?;
    let opened = fresh.open_at(
        day(3),
        |d: &crate::protect::Damage| -> crate::protect::Choice { panic!("asked about {d:?}") },
    )?;
    assert_eq!(
        opened
            .store
            .list_jobs()?
            .iter()
            .map(|j| j.name.as_str())
            .collect::<Vec<_>>(),
        ["Letters"]
    );
    Ok(())
}

/// A database picked while its latest changes are still in its log (left open, or copied from
/// a live folder): the log comes with it and is folded into the copy, so nothing recent is
/// missing; the file picked and its log are left as they were.
#[test]
fn a_copy_whose_changes_are_still_in_its_log_is_brought_in_whole() -> Result<(), StoreError> {
    let place = Place::new();
    let outside = place.dir.path().join("Old computer");
    std::fs::create_dir_all(&outside).map_err(io_err)?;
    let live = outside.join("jobs.sqlite");
    let store = SqliteStore::open(&live)?;
    store
        .conn()
        .pragma_update(None, "wal_autocheckpoint", 0)
        .map_err(db)?;
    let mut recent = job();
    recent.name = "Recent".into();
    store.create_job(&recent)?;
    let log = outside.join("jobs.sqlite-wal");
    assert!(std::fs::metadata(&log).map_err(io_err)?.len() > 0);
    let picked = std::fs::read(&live).map_err(io_err)?;

    let protection = place.roomy();
    let Brought::Ready(copy) = protection.bring_in_at(&live, day(0))? else {
        panic!("refused");
    };
    // Read while the database picked is still open: closing it folds its own log in.
    assert_eq!(
        std::fs::read(&live).map_err(io_err)?,
        picked,
        "the file picked is only read"
    );
    drop(store);
    assert_eq!(
        files(&place.folder),
        std::slice::from_ref(&copy.name),
        "no log left beside it"
    );
    let read = SqliteStore::open(&place.folder.join(&copy.name))?;
    assert_eq!(
        read.list_jobs()?
            .iter()
            .map(|j| j.name.as_str())
            .collect::<Vec<_>>(),
        ["Recent"]
    );
    Ok(())
}

#[test]
fn a_file_that_cannot_stand_in_is_refused_and_leaves_nothing() -> Result<(), StoreError> {
    let place = Place::new();
    let protection = place.roomy();
    let outside = place.dir.path().join("Downloads");
    std::fs::create_dir_all(&outside).map_err(io_err)?;

    // Not a database.
    let text = outside.join("jobs-daily-2026-11-25-143210 (1).sqlite");
    std::fs::write(&text, "a conflict file, not a database").map_err(io_err)?;
    assert!(matches!(
        protection.bring_in_at(&text, day(0))?,
        Brought::NotKalamu(_)
    ));

    // A database of something else.
    let other = outside.join("contacts.sqlite");
    rusqlite::Connection::open(&other)
        .and_then(|c| c.execute_batch("CREATE TABLE people (name TEXT)"))
        .map_err(|e| StoreError::Database(e.to_string()))?;
    assert!(matches!(
        protection.bring_in_at(&other, day(0))?,
        Brought::NotKalamu(_)
    ));

    // A job database a newer Kalamu made.
    let newer = outside.join("newer.sqlite");
    drop(SqliteStore::open(&newer)?);
    rusqlite::Connection::open(&newer)
        .and_then(|c| c.pragma_update(None, "user_version", 9_999))
        .map_err(|e| StoreError::Database(e.to_string()))?;
    assert!(matches!(
        protection.bring_in_at(&newer, day(0))?,
        Brought::Newer { found: 9_999, .. }
    ));

    // Half synced: cut short.
    place.copied("Letters", day(0))?;
    let copy = protection.copies()[0].clone();
    let half = outside.join(&copy.name);
    let bytes = std::fs::read(place.folder.join(&copy.name)).map_err(io_err)?;
    std::fs::write(&half, &bytes[..bytes.len() / 2]).map_err(io_err)?;
    let refused = protection.bring_in_at(&half, day(0))?;
    assert!(
        matches!(refused, Brought::Damaged(_) | Brought::NotKalamu(_)),
        "{refused:?}"
    );

    // Too little room.
    assert!(matches!(
        place.cramped().bring_in_at(&other, day(0))?,
        Brought::Skipped { free: 4096, .. }
    ));

    // Nothing was added to the copies folder.
    assert_eq!(protection.copies(), [copy]);
    assert!(
        files(&place.folder)
            .iter()
            .all(|n| !n.contains("brought-in")),
        "{:?}",
        files(&place.folder)
    );
    Ok(())
}

/// The newest copy brought in is kept, older ones pruned at the next check; never the one
/// waiting to be opened.
#[test]
fn copies_brought_in_are_pruned_to_the_newest() -> Result<(), StoreError> {
    let place = Place::new();
    place.copied("Letters", day(0))?;
    let protection = place.roomy();
    let daily = protection.copies()[0].name.clone();
    let from = place.folder.join(&daily);
    let Brought::Ready(older) = protection.bring_in_at(&from, day(0))? else {
        panic!("refused");
    };
    let outside = place.dir.path().join("jobs-daily-2026-11-27-090000.sqlite");
    std::fs::copy(&from, &outside).map_err(io_err)?;
    let Brought::Ready(newer) = protection.bring_in_at(&outside, day(2))? else {
        panic!("refused");
    };
    protection.open_at_next_launch(&older.name)?;
    let _ = protection.check_at(day(2));
    let brought: Vec<String> = protection
        .copies()
        .into_iter()
        .filter(|c| c.kind == CopyKind::BroughtIn)
        .map(|c| c.name)
        .collect();
    assert_eq!(brought.len(), 2, "the one waiting is kept");
    protection.cancel_waiting()?;
    let _ = protection.check_at(day(2));
    let brought: Vec<String> = protection
        .copies()
        .into_iter()
        .filter(|c| c.kind == CopyKind::BroughtIn)
        .map(|c| c.name)
        .collect();
    assert_eq!(brought, [newer.name]);
    Ok(())
}
