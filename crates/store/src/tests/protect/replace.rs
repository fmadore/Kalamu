//! A copy opened in the database's place holds the copy's own rows and no other's, wherever an
//! earlier one was stopped (#632): SQLite's check passes on a database that a stranger's log was
//! replayed onto, so these tests read the rows.

use std::cell::Cell;
use std::io::{Error, ErrorKind};

use rusqlite::Connection;

use super::*;
use crate::protect::check_database;

thread_local! {
    /// How many files are moved before the program is stopped, or before a move is refused.
    static MOVES: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Counts a move down; true when it is the one waited for.
fn counted() -> bool {
    let left = MOVES.get();
    MOVES.set(left.and_then(|n| n.checked_sub(1)));
    left == Some(0)
}

/// Moves a file, and stops as a crash would once the moves asked for are done: before the first
/// when none is.
fn stopping(from: &Path, to: &Path) -> std::io::Result<()> {
    assert!(!counted(), "stopped");
    std::fs::rename(from, to)?;
    assert_ne!(MOVES.get(), Some(0), "stopped");
    Ok(())
}

/// Moves a file, but for the one move asked for, refused (as no other program's hold would be,
/// so not tried again).
fn refusing(from: &Path, to: &Path) -> std::io::Result<()> {
    if counted() {
        return Err(Error::new(ErrorKind::NotFound, "refused"));
    }
    std::fs::rename(from, to)
}

/// Moves a file into the copies folder, and none beside the database.
fn one_way(from: &Path, to: &Path) -> std::io::Result<()> {
    if to
        .parent()
        .is_some_and(|folder| folder.ends_with("backups"))
    {
        return std::fs::rename(from, to);
    }
    Err(Error::new(ErrorKind::NotFound, "refused"))
}

/// The words a probe table in the database at `path` holds, in the order they were written.
fn words(path: &Path) -> Vec<String> {
    let read = || -> rusqlite::Result<Vec<String>> {
        Connection::open(path)?
            .prepare("SELECT word FROM probe ORDER BY rowid")?
            .query_map([], |row| row.get(0))?
            .collect()
    };
    read().unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Writes `word` in the probe table of the database at `path`, made when it is missing.
fn write(conn: &Connection, word: &str) {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS probe (word TEXT NOT NULL)")
        .and_then(|()| conn.execute("INSERT INTO probe (word) VALUES (?1)", [word]))
        .unwrap_or_else(|e| panic!("{e}"));
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// A job database at `path` as a stopped program leaves one: `folded` in the file, `logged` only
/// in the write-ahead log beside it.
fn unfolded(path: &Path, folded: &str, logged: &str) {
    let done = || -> Result<(), Box<dyn std::error::Error>> {
        drop(SqliteStore::open(path)?);
        write(&Connection::open(path)?, folded);
        let kept = [("", beside(path, ".a")), ("-wal", beside(path, ".b"))];
        {
            let conn = Connection::open(path)?;
            write(&conn, logged);
            for (suffix, aside) in &kept {
                std::fs::copy(beside(path, suffix), aside)?;
            }
        }
        for (suffix, aside) in &kept {
            std::fs::rename(aside, beside(path, suffix))?;
        }
        Ok(())
    };
    done().unwrap_or_else(|e| panic!("{e}"));
}

/// The report of #632: a daily copy, which has no log, is asked for while the log of another
/// restore, stopped once it was staged, still lies beside the database.
#[test]
fn a_log_another_restore_left_is_never_replayed() -> Result<(), StoreError> {
    let place = Place::new();
    drop(SqliteStore::open(&place.database)?);
    write(&Connection::open(&place.database).map_err(db)?, "selected");
    let protection = place.roomy();
    let Checked::Sound(Daily::Made(copy)) = protection.check_at(day(0)) else {
        panic!("no daily copy");
    };
    let prior = place.database.with_file_name("prior.sqlite");
    std::fs::copy(place.folder.join(&copy.name), &prior).map_err(fail)?;
    {
        let conn = Connection::open(&prior).map_err(db)?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(db)?;
        conn.execute("UPDATE probe SET word = 'prior'", [])
            .map_err(db)?;
        for left in ["", "-wal"] {
            let staged = beside(&place.database, &format!(".restoring{left}"));
            std::fs::copy(beside(&prior, left), staged).map_err(fail)?;
        }
    }
    protection.open_at_next_launch(&copy.name)?;
    let opened = protection.open_at(day(1), never_asked)?;
    assert!(
        matches!(
            opened.notes.as_slice(),
            [Note::Restored {
                set_aside: Some(_),
                ..
            }]
        ),
        "{:?}",
        opened.notes
    );
    drop(opened);
    check_database(&place.database)?;
    assert_eq!(words(&place.database), ["selected"]);
    nothing_staged(&place);
    Ok(())
}

const EARLIER: &str = "jobs-set-aside-2026-11-20-080000.sqlite";
const NOW: [&str; 2] = ["now", "now, in the log"];
const BEFORE: [&str; 2] = ["earlier", "earlier, in the log"];

/// A database whose last rows are only in its log, and one set aside earlier, as much, asked for.
fn asked_for() -> Result<Place, StoreError> {
    let place = Place::new();
    unfolded(&place.database, NOW[0], NOW[1]);
    std::fs::create_dir_all(&place.folder).map_err(fail)?;
    unfolded(&place.folder.join(EARLIER), BEFORE[0], BEFORE[1]);
    place.roomy().open_at_next_launch(EARLIER)?;
    Ok(place)
}

/// The databases set aside, but the one asked for.
fn set_aside(place: &Place) -> Vec<PathBuf> {
    place
        .roomy()
        .copies()
        .into_iter()
        .filter(|c| c.kind == CopyKind::SetAside && c.name != EARLIER)
        .map(|c| place.folder.join(c.name))
        .collect()
}

/// A database set aside with its own log, opened again: what only the log held is there.
#[test]
fn a_database_set_aside_comes_back_with_its_own_log() -> Result<(), StoreError> {
    let place = asked_for()?;
    let opened = place.roomy().open_at(day(1), never_asked)?;
    let [
        Note::Restored {
            set_aside: Some(aside),
            ..
        },
    ] = opened.notes.as_slice()
    else {
        panic!("{:?}", opened.notes);
    };
    let aside = place.folder.join(aside);
    drop(opened);
    assert_eq!(words(&place.database), BEFORE);
    assert_eq!(words(&aside), NOW);
    nothing_staged(&place);
    Ok(())
}

/// A crash or a power cut at any point of a restore: the next launch finishes it. The copy is in
/// place with its own rows, those of its log included, and the database it replaced is kept with
/// all of its own; no empty one is ever begun.
#[test]
fn a_restore_stopped_at_any_move_is_finished_at_the_next_launch() -> Result<(), StoreError> {
    let mut stops = 0;
    loop {
        let place = asked_for()?;
        let protection = place.roomy().with_moving(stopping);
        MOVES.set(Some(stops));
        let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            protection.open_at(day(1), never_asked).map(drop)
        }));
        MOVES.set(None);
        if let Ok(finished) = first {
            finished?;
            break;
        }
        let opened = place.roomy().open_at(day(2), never_asked)?;
        let [
            Note::Restored {
                copy,
                set_aside: Some(aside),
            },
        ] = opened.notes.as_slice()
        else {
            panic!("stopped after {stops}: {:?}", opened.notes);
        };
        assert_eq!(copy, EARLIER);
        let aside = place.folder.join(aside);
        drop(opened);
        assert_eq!(words(&place.database), BEFORE, "stopped after {stops}");
        assert_eq!(words(&aside), NOW, "stopped after {stops}");
        assert_eq!(place.roomy().waiting(), None);
        nothing_staged(&place);

        // Done once: the launch after it changes nothing.
        let again = place.roomy().open_at(day(3), never_asked)?;
        assert!(again.notes.is_empty(), "{:?}", again.notes);
        stops += 1;
    }
    // The database, its log and its shared memory aside, the copy and its log in place: at least
    // the four files both databases have.
    assert!(stops > 4, "{stops}");
    Ok(())
}

/// A restore of which any one move is refused is undone: the database is as it was, its log with
/// it, nothing is set aside, and the copy is not tried again at the next launch.
#[test]
fn a_restore_refused_at_any_move_leaves_the_database_as_it_was() -> Result<(), StoreError> {
    let mut before = 0;
    loop {
        let place = asked_for()?;
        MOVES.set(Some(before));
        let opened = place
            .roomy()
            .with_moving(refusing)
            .open_at(day(1), never_asked)?;
        let refused = MOVES.replace(None).is_none();
        let notes = opened.notes.clone();
        drop(opened);
        if !refused {
            assert!(matches!(notes.as_slice(), [Note::Restored { .. }]));
            break;
        }
        assert!(
            matches!(notes.as_slice(), [Note::RestoreFailed { reason, .. }] if reason.contains("refused")),
            "refused after {before}: {notes:?}"
        );
        assert_eq!(words(&place.database), NOW, "refused after {before}");
        assert!(set_aside(&place).is_empty(), "refused after {before}");
        assert_eq!(place.roomy().waiting(), None);
        nothing_staged(&place);
        before += 1;
    }
    assert!(before >= 4, "{before}");
    Ok(())
}

/// A database set aside that can be put back no more than the copy can be put in place: no empty
/// one is begun in silence. The launch asks, and ends when nothing is chosen; the next one, once
/// files can be moved, finishes.
#[test]
fn a_database_that_cannot_be_put_back_is_never_replaced_by_an_empty_one() -> Result<(), StoreError>
{
    let place = asked_for()?;
    let mut asked = 0;
    let stuck = place
        .roomy()
        .with_moving(one_way)
        .open_at(day(1), |damage| {
            assert!(damage.reason.contains("refused"), "{}", damage.reason);
            asked += 1;
            Choice::Quit
        });
    assert!(matches!(stuck, Err(StoreError::Corrupt(_))));
    assert_eq!(asked, 1);
    assert!(!place.database.exists());
    assert_eq!(place.roomy().waiting().as_deref(), Some(EARLIER));

    drop(place.roomy().open_at(day(2), never_asked)?);
    assert_eq!(words(&place.database), BEFORE);
    let aside = set_aside(&place);
    assert_eq!(aside.len(), 1);
    assert_eq!(words(&aside[0]), NOW);
    Ok(())
}

/// A copy chosen at launch for a damaged database is put in place at the next launch too when the
/// first was stopped, without asking again; so is an empty database begun, the damaged one kept.
#[test]
fn what_was_chosen_for_a_damaged_database_is_finished_too() -> Result<(), StoreError> {
    for choice in [Choice::UseCopy, Choice::StartEmpty] {
        for stops in 0..3 {
            let place = Place::new();
            unfolded(&place.database, NOW[0], NOW[1]);
            let made = place.roomy().check_at(day(0));
            assert!(matches!(made, Checked::Sound(Daily::Made(_))), "{made:?}");
            std::fs::write(&place.database, "damaged").map_err(fail)?;
            let protection = place.roomy().with_moving(stopping);
            MOVES.set(Some(stops));
            let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                protection.open_at(day(1), |_| choice).map(drop)
            }));
            MOVES.set(None);
            let mut asked = 0;
            drop(place.roomy().open_at(day(2), |_| {
                asked += 1;
                choice
            })?);
            // Asked again only for an empty database, which is written in the request alone: a
            // stop before the damaged one left it there.
            let again = u32::from(choice == Choice::StartEmpty && stops == 0);
            assert_eq!(asked, again, "{choice:?} stopped after {stops}: {first:?}");
            let jobs = SqliteStore::open(&place.database)?.list_jobs()?;
            assert!(jobs.is_empty());
            if choice == Choice::UseCopy {
                assert_eq!(words(&place.database), NOW);
            }
            // Stopped once the copy was in place, the restore is done again: the copy is set
            // aside as well, and nothing is lost for not being sure whose file it is.
            let aside = set_aside(&place);
            let damaged = |path: &PathBuf| std::fs::read(path).is_ok_and(|b| b == b"damaged");
            assert_eq!(aside.iter().filter(|a| damaged(a)).count(), 1);
            assert!(
                aside.len() <= 2,
                "{choice:?} stopped after {stops}: {aside:?}"
            );
            nothing_staged(&place);
        }
    }
    Ok(())
}

/// What a stopped restore staged, each a copy the size of the database, goes at the next launch,
/// whether or not another is asked for.
#[test]
fn what_a_stopped_restore_staged_goes_at_the_next_launch() -> Result<(), StoreError> {
    let place = Place::new();
    place.with_job("Kept")?;
    for left in [
        ".restoring",
        ".restoring-wal",
        ".restoring-1",
        ".restoring-1-wal",
    ] {
        std::fs::write(beside(&place.database, left), "a copy").map_err(fail)?;
    }
    let opened = place.roomy().open_at(day(0), never_asked)?;
    assert_eq!(names(&opened.store.list_jobs()?), ["Kept"]);
    nothing_staged(&place);
    Ok(())
}

/// A log alone in the copies folder is never taken for that of a database set aside under its
/// name.
#[test]
fn a_database_is_not_set_aside_beside_a_strangers_log() -> Result<(), StoreError> {
    let place = asked_for()?;
    let stray = place
        .folder
        .join("jobs-set-aside-2026-11-26-120000.sqlite-wal");
    std::fs::write(&stray, "another's").map_err(fail)?;
    drop(place.roomy().open_at(day(1), never_asked)?);
    let aside = set_aside(&place);
    assert_eq!(aside.len(), 1);
    assert_ne!(beside(&aside[0], "-wal"), stray);
    assert_eq!(words(&aside[0]), NOW);
    Ok(())
}

/// Nothing a restore staged is left beside the database.
fn nothing_staged(place: &Place) {
    let folder = place.database.parent().unwrap_or(Path::new("."));
    let left: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("restoring"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}
