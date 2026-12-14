//! The copies of the job database, for Settings: where they are, which there are, what this
//! launch did and found, and one opened in place of the database after the researcher agreed;
//! the second place the newest copy also goes to (#304), and a copy brought in from another
//! folder.

use std::path::{Path, PathBuf};

use kalamu_core::Timestamp;
use kalamu_storage::second_place::{SecondPlaces, SecondRefusal, SyncedBy};
use kalamu_store::protect::{Brought, Checked, Copy, CopyKind, Daily, Note, Sending};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use super::AppState;
use crate::database::{Database, Second};
use crate::errors::{AppError, CmdResult, id};
use crate::platform;

/// The copies of the job database and what this launch did to it.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct DatabaseCopies {
    /// The folder they are kept in, as File Explorer or Finder shows it.
    pub folder: String,
    /// Newest first.
    pub copies: Vec<DatabaseCopy>,
    /// What the check after launch found wrong, once it has run.
    pub damaged: Option<String>,
    /// Whether the check after launch has run.
    pub checked: bool,
    /// A copy this launch did not make, the disk being too full: how much it needed and how
    /// much was free, in bytes.
    pub skipped: Option<SkippedCopy>,
    /// A copy opened in place of the database at this launch, by its file name.
    pub restored: Option<String>,
    /// A copy asked for that could not be opened at this launch, by its file name.
    pub restore_failed: Option<String>,
    /// A damaged database set aside at this launch for an empty one.
    pub started_empty: bool,
    /// The second place the newest copy also goes to, when the researcher chose one.
    pub second_place: Option<SecondPlaceView>,
}

/// The second place for the copies, as Settings shows it: from Kalamu's record, never from the
/// files there, which a cloud service may keep online only.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct SecondPlaceView {
    /// The folder of Kalamu's own in the folder chosen, as File Explorer or Finder shows it.
    pub folder: String,
    /// The copy Kalamu put there last.
    pub there: Option<SentCopy>,
    /// What became of the newest copy, sent there at this launch or when the folder was chosen.
    pub status: Option<SecondStatus>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct SentCopy {
    pub name: String,
    /// When the copy was made: the date of the database it holds.
    pub made: Timestamp,
    #[ts(type = "number")]
    pub bytes: u64,
}

/// What became of the newest copy, sent to the second place.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum SecondStatus {
    Sent,
    AlreadyThere,
    /// No daily copy yet.
    NoCopy,
    /// That disk would have been left too full.
    Skipped {
        #[ts(type = "number")]
        needed: u64,
        #[ts(type = "number")]
        free: u64,
    },
    /// The folder cannot be reached: a disk unplugged, a service signed out.
    Unreachable {
        detail: String,
    },
    Failed {
        detail: String,
    },
    /// The newest copy is there, but one put there earlier could not be removed yet.
    EarlierLeft {
        detail: String,
    },
    /// Held back by these projects, kept on this computer.
    KeptHere {
        projects: Vec<String>,
    },
}

impl From<&Second> for SecondStatus {
    fn from(second: &Second) -> Self {
        match second {
            Second::KeptHere(projects) => Self::KeptHere {
                projects: projects.clone(),
            },
            Second::Sending(sending) => match sending {
                Sending::Sent(_) => Self::Sent,
                Sending::AlreadyThere => Self::AlreadyThere,
                Sending::NoCopy => Self::NoCopy,
                Sending::Skipped { needed, free } => Self::Skipped {
                    needed: *needed,
                    free: *free,
                },
                Sending::Unreachable(detail) => Self::Unreachable {
                    detail: detail.clone(),
                },
                Sending::Failed(detail) => Self::Failed {
                    detail: detail.clone(),
                },
                Sending::EarlierLeft(detail) => Self::EarlierLeft {
                    detail: detail.clone(),
                },
            },
        }
    }
}

/// A folder checked as a second place, before the researcher agrees: who syncs it, or why it
/// is refused, and the projects kept on this computer, which refuse it too.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct SecondPlaceCheck {
    /// The folder of Kalamu's own the copy would go to, as File Explorer or Finder shows it.
    pub folder: String,
    pub synced: Option<SyncedBy>,
    pub refusal: Option<SecondRefusal>,
    /// The projects kept on this computer, by name: while there is one, no copy leaves it.
    pub kept_here: Vec<String>,
}

/// What became of a copy brought in from another folder.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum BringIn {
    /// Checked and listed, ready to be opened.
    Ready { copy: DatabaseCopy },
    /// Not a job database of Kalamu's.
    NotKalamu { detail: String },
    /// Made by a newer version of Kalamu.
    Newer,
    /// SQLite's check found it damaged: half synced, say.
    Damaged { detail: String },
    /// The disk of the copies folder would have been left too full.
    TooLittleRoom {
        #[ts(type = "number")]
        needed: u64,
        #[ts(type = "number")]
        free: u64,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct DatabaseCopy {
    pub name: String,
    pub kind: DatabaseCopyKind,
    pub made: Timestamp,
    #[ts(type = "number")]
    pub bytes: u64,
    /// Its full path, as File Explorer or Finder shows it, to show it there.
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DatabaseCopyKind {
    /// Made after a launch whose check passed, at most one a day, the last three kept.
    Daily,
    /// Made before an update changed the tables.
    BeforeUpdate,
    /// A database that could not be read, or was replaced by a copy: kept, never deleted.
    SetAside,
    /// Brought in from another folder (a second place, after a loss), checked; never offered
    /// by itself after damage.
    BroughtIn,
}

/// A copy as Settings lists it, its path as File Explorer or Finder shows it.
fn shown_copy(folder: &Path, c: Copy) -> DatabaseCopy {
    DatabaseCopy {
        path: folder.join(&c.name).display().to_string(),
        kind: match c.kind {
            CopyKind::Daily => DatabaseCopyKind::Daily,
            CopyKind::BeforeUpdate => DatabaseCopyKind::BeforeUpdate,
            CopyKind::SetAside => DatabaseCopyKind::SetAside,
            CopyKind::BroughtIn => DatabaseCopyKind::BroughtIn,
        },
        name: c.name,
        made: c.made,
        bytes: c.bytes,
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct SkippedCopy {
    #[ts(type = "number")]
    pub needed: u64,
    #[ts(type = "number")]
    pub free: u64,
}

#[tauri::command]
pub async fn database_copies(app: AppHandle) -> CmdResult<DatabaseCopies> {
    super::off_thread(move || Ok(copies_view(&app.state::<Database>()))).await
}

fn copies_view(database: &Database) -> DatabaseCopies {
    let protection = &database.protection;
    let folder = platform::shown_path(protection.folder());
    let copies = protection
        .copies()
        .into_iter()
        .map(|c| shown_copy(&folder, c))
        .collect();
    let launch = crate::lock(&database.launch);
    let second_place = protection.second_place().map(|place| SecondPlaceView {
        folder: platform::shown_path(&place.folder).display().to_string(),
        there: place.sent.map(|s| SentCopy {
            name: s.name,
            made: s.made,
            bytes: s.bytes,
        }),
        status: launch.second.as_ref().map(SecondStatus::from),
    });
    let mut out = DatabaseCopies {
        folder: folder.display().to_string(),
        copies,
        damaged: None,
        checked: launch.checked.is_some(),
        skipped: None,
        restored: None,
        restore_failed: None,
        started_empty: false,
        second_place,
    };
    for note in &launch.notes {
        match note {
            Note::Skipped { needed, free } => {
                out.skipped = Some(SkippedCopy {
                    needed: *needed,
                    free: *free,
                });
            }
            Note::Restored { copy, .. } => out.restored = Some(copy.clone()),
            Note::RestoreFailed { copy, .. } => out.restore_failed = Some(copy.clone()),
            Note::StartedEmpty { .. } => out.started_empty = true,
            Note::CopiedBeforeUpdate(_) | Note::CopyFailed(_) => {}
        }
    }
    match &launch.checked {
        Some(Checked::Damaged(reason)) => out.damaged = Some(reason.clone()),
        Some(Checked::Sound(Daily::Skipped { needed, free })) => {
            out.skipped = Some(SkippedCopy {
                needed: *needed,
                free: *free,
            });
        }
        _ => {}
    }
    out
}

/// Opens the copy `name` in place of the job database: Kalamu restarts, and the database is
/// set aside in the copies folder before the copy takes its place, so nothing is deleted.
/// Refused while a job runs. The interface asks the researcher first.
#[tauri::command]
pub async fn open_database_copy(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> CmdResult<()> {
    if super::window::jobs_running(&state) {
        return Err(AppError::new(
            id::JOBS_RUNNING,
            "open a copy of the job database",
        ));
    }
    let handle = app.clone();
    let copy = super::off_thread(move || {
        handle
            .state::<Database>()
            .protection
            .open_at_next_launch(&name)
            .map_err(|e| AppError::new(id::FILE, e))
    })
    .await?;
    tracing::warn!(copy = %copy.name, "a copy of the job database will open at the restart");
    // Files left out of date are written, and Whisper let go, as at any exit.
    app.request_restart();
    Ok(())
}

/// `folder` checked as a second place against the places this system knows.
fn second_checked(data: &Path, folder: &Path) -> Result<SyncedBy, SecondRefusal> {
    let synced = platform::synced_folders();
    let maybe = platform::maybe_synced();
    let refused = platform::redirected();
    kalamu_storage::second_place::check(
        &SecondPlaces {
            data,
            synced: &synced,
            maybe_synced: &maybe,
            refused: &refused,
        },
        folder,
    )
}

/// The projects kept on this computer, by name, which refuse a second place.
fn kept_here(app: &AppHandle) -> CmdResult<Vec<String>> {
    crate::database::kept_projects(app).map_err(|e| AppError::new(id::INTERNAL, e))
}

/// Checks `folder` as a second place for the copies, before the researcher agrees: the folder
/// the copy would go to, who syncs it as its path says, or why it is refused. Writes nothing.
#[tauri::command]
pub async fn check_second_place(
    app: AppHandle,
    state: State<'_, AppState>,
    folder: String,
) -> CmdResult<SecondPlaceCheck> {
    let data = state.paths.data.clone();
    super::off_thread(move || {
        let kept_here = kept_here(&app)?;
        let chosen = PathBuf::from(&folder);
        let checked = second_checked(&data, &chosen);
        Ok(SecondPlaceCheck {
            folder: platform::shown_path(&kalamu_store::protect::copies_folder(&chosen))
                .display()
                .to_string(),
            synced: checked.as_ref().ok().cloned(),
            refusal: checked.err(),
            kept_here,
        })
    })
    .await
}

/// Keeps a copy in `folder` from now, the newest sent there at once, off the window's thread;
/// or, with none, no longer (the copy there stays). Refused for a folder the check refuses
/// and while a project is kept on this computer; the interface checks and asks first.
#[tauri::command]
pub async fn set_second_place(
    app: AppHandle,
    state: State<'_, AppState>,
    folder: Option<String>,
) -> CmdResult<DatabaseCopies> {
    let data = state.paths.data.clone();
    let grants = state.grants.clone();
    super::off_thread(move || {
        let database = app.state::<Database>();
        let Some(folder) = folder else {
            database
                .protection
                .forget_second_place()
                .map_err(|e| AppError::new(id::FILE, e))?;
            crate::lock(&database.launch).second = None;
            tracing::info!("no second place for the copies any more");
            return Ok(copies_view(&database));
        };
        let chosen = PathBuf::from(&folder);
        if let Err(refusal) = second_checked(&data, &chosen) {
            return Err(AppError::new(id::FILE, format!("{refusal:?}")));
        }
        let kept = kept_here(&app)?;
        if let Some(project) = kept.first() {
            return Err(AppError::new(
                id::FILE,
                format!("{project} is kept on this computer"),
            ));
        }
        // In the Mac App Store's build, reached again after a restart.
        grants.keep([&chosen]);
        database
            .protection
            .set_second_place(&chosen)
            .map_err(|e| AppError::new(id::FILE, e))?;
        tracing::info!("a second place chosen for the copies");
        crate::database::send_second(&app);
        Ok(copies_view(&database))
    })
    .await
}

/// Brings the copy at `path` into the copies folder, checked before it is listed, off the
/// window's thread: copying a file a cloud service keeps online only waits for it to arrive.
/// The interface then offers it as any copy (*Open this copy…*).
#[tauri::command]
pub async fn bring_in_database_copy(app: AppHandle, path: String) -> CmdResult<BringIn> {
    super::off_thread(move || {
        let database = app.state::<Database>();
        let brought = database
            .protection
            .bring_in(Path::new(&path))
            .map_err(|e| AppError::new(id::FILE, e))?;
        Ok(match brought {
            Brought::Ready(copy) => {
                tracing::info!(copy = %copy.name, bytes = copy.bytes, "a copy of the job database brought in");
                let folder = platform::shown_path(database.protection.folder());
                BringIn::Ready {
                    copy: shown_copy(&folder, copy),
                }
            }
            Brought::NotKalamu(detail) => BringIn::NotKalamu { detail },
            Brought::Newer { .. } => BringIn::Newer,
            Brought::Damaged(detail) => BringIn::Damaged { detail },
            Brought::Skipped { needed, free } => BringIn::TooLittleRoom { needed, free },
        })
    })
    .await
}
