# 2026-12-02 · Safety copies in a second place: a folder the researcher chooses (#304)

## Context

The job database's safety copies ([#275](2026-11-25-job-database-protected.md)) protect it from a
damaged file and a bad update, but they live in the data folder's `backups`, on the same disk as
the database. A laptop lost, stolen or dead takes every correction, project and paid answer with
it. Researchers already keep their work in a folder that OneDrive, Google Drive, iCloud Drive,
Dropbox or Proton Drive keeps in sync, and asked for Kalamu's copies to go there too (#304).

[Storage](2026-11-28-storage.md) refuses to move the data folder into such a folder, and that
still holds: a sync client reads `jobs.sqlite` and its write-ahead log while Kalamu writes them,
and what it uploads, or brings back from another computer, is a damaged file. A safety copy is a
different kind of file. It is written once, whole (`VACUUM INTO`, flushed, then given its name),
and never written again; a sync client sees one finished file appear and uploads it. So a
finished copy may go where the live database must not.

Talking to each service's own interface (sign-in per service, upload code, tokens in the
keychain, upkeep as those interfaces change; Proton Drive has none that is public) is not
needed for that: the services sync a folder, so Kalamu only has to write to a folder.

## Decision

**A folder, chosen once, off until asked for.** Settings › General › *Safety copies* gains a part
of its own, *A copy in a second place*, with one button, *Also keep a copy in another folder…*.
Nothing changes for a researcher who never presses it. It asks for a folder (the folder of their
cloud service, a USB disk, a network folder), checks it, then asks plainly before anything is
written: the copy holds everything (the sources' text, transcripts, corrections, projects, the
dictionary), and a folder a service syncs sends it to that service's servers. When the folder's
path names a service (as Storage reads it: `OneDrive`, `Dropbox`, `Google Drive`, `iCloud Drive`,
`CloudStorage`, `Proton Drive`…, or the OneDrive folders Windows names), the question names it;
when the path names none, the question says that Kalamu cannot tell whether one syncs it, and
that a copy on the computer's own disk is lost with the computer. *Stop keeping a copy there*
turns it off again, after asking; it says that the copy already there stays.

**What goes there, and how many.** Only the newest **daily** copy, and only **one**: a large
database gives copies of gigabytes, and the free plans of these services hold a few. The copies
before an update stay on the computer, where opening one after a bad update is wanted. Each day a
new daily copy is made (after the check that follows each launch passed), it is copied into the
folder; the copy Kalamu put there before is removed only once the new one is whole. The services
keep a deleted file for some weeks in their own bin, which is history enough for a lost laptop.

**Into a folder of Kalamu's own.** Copies go into `Kalamu safety copies` inside the chosen folder
(the chosen folder itself when it already has that name), made when first needed. Kalamu removes
there only the file it put there itself, named in its record: never a file the researcher put
there, nor another computer's copy when two computers send to the same synced folder.

**Written as a synced folder needs.** The copy is written under a temporary name (`~` before it,
`.tmp` after: names most sync clients leave alone), flushed to the disk, and renamed only once
whole, so a client never uploads half a copy. A copy is made only when that disk keeps **1 GB**
free beyond it (the rule of the copies on the computer, `SPARE_BYTES`); one skipped is said in
Settings with what was free.

**What Kalamu remembers.** `second-place.json` in `backups`, beside `open-at-next-launch.txt`:
the folder chosen, the copy last put there (its name, the date of the database it holds, its
size, when it was sent), and the name being written, so a copy cut short is removed at the next
send. Not in `settings.json`: the interface saves a whole copy of the settings it read, which
could bring a forgotten folder back; and the record moves with the data folder. No schema change.

**Never reading the copies there.** OneDrive's Files On-Demand, iCloud's optimised storage and
Dropbox's online-only files show a file that is not on the disk, which reading would download.
Settings shows the copy there from the record, not from the file; whether a copy is already
there is told by its name in the record. An online-only copy is never opened by Kalamu unless
the researcher brings it in (below).

*Amended 10 December 2026 (#381):* a copy the researcher deleted from the folder by hand was
still shown as there, and never sent again. Whether the copy's name is still listed in the
folder is now asked of the system (a `stat`, which reads no content: OneDrive, Dropbox and
iCloud's placeholders are listed without being downloaded; iCloud's older `.name.icloud`
stand-in counts as the file). A copy gone is no longer shown in Settings and is put there
again at the next send. Nothing is said gone while the folder chosen cannot be reached, nor
when the system cannot tell.

**A folder gone is said, never an error.** A service signed out, a USB disk unplugged, a network
folder not connected: the copy is not sent, Settings says the folder cannot be reached, and the
next launch tries again. Nothing at launch waits on that folder: the copy is sent from the thread
of the check after launch, once the check is done.

**A project kept on this computer (#282).** A copy holds every project; one kept on this
computer must not leave it. So the second place is refused while a project is kept on this
computer (the refusal names the projects), and once on, no copy is sent while one is: Settings
says which projects hold it back, and that the copy already there stays (it holds what it held
before the project was kept; deleting it is the researcher's choice, by *Show in File Explorer*).
*Amended 10 December 2026 (#381):* Settings says so as soon as a project is kept, not at the
next launch; and once no project is kept, the newest copy is sent at once, as a launch would.
The engine's rule (`kept.rs`) is about work sent to a provider; this check lives in the shell,
which asks the projects (`KeptHere::projects`) before each send and when the folder is chosen.

**Opening a copy from another folder.** On a new computer, after a loss, the copy is in the
synced folder and Kalamu knows no second place. *Open a copy from another folder…*, under the
list, asks for a file, then **brings it in**: copied into `backups` under a name of its own
(`jobs-brought-in-<date>.sqlite`, the date of the copy when its name gives one), flushed, then
checked, and named only once it passed: a file SQLite cannot read, one with no table of jobs,
one made by a newer Kalamu, or one SQLite's `quick_check` finds damaged is removed and refused,
and nothing changes. Copying waits for an online-only file to arrive; one that cannot (no
connection) fails with the system's words. A copy brought in is then offered as any copy is
(*Open this copy…*, the restart, the database set aside, never deleted). A conflict file a
service made (`jobs-daily-… (1).sqlite`) is a file like another: it is brought in only if it
passes the same checks. Copies brought in are listed as *Brought in*; the newest is kept, older
ones removed after the next check; one is never offered by itself after damage, since its date
is not this computer's.

**Both systems.** The folder is a `Path` throughout; the subfolder's name is plain ASCII. In the
Mac App Store's build the chosen folder is kept as a security-scoped bookmark (`grants`), opened
again at launch before the check sends anything. In the Microsoft Store's package a folder inside
`%LOCALAPPDATA%` or `%APPDATA%` is refused, as for moving the data folder: the package redirects
writes there into its own folder, which no service syncs. A folder inside the data folder is
refused too: it would be lost with it. The check of the folder is `kalamu_storage`'s
(`second_place::check`), which already reads paths for services; sending, pruning and bringing
in are the store's (`protect::second`), beside the copies they read.

## Consequences

- Three commands: `check_second_place` (the folder checked, the service named, the projects kept
  here listed, nothing written), `set_second_place` (a folder saved and the newest copy sent at
  once, off the window's thread; none to stop), `bring_in_database_copy`; `show_folder` gains
  `second_place`; `database_copies` gains `second_place`, the folder and the copy there.
- `CopyKind` gains `BroughtIn`. Copies offered after damage are the daily ones and those made
  before an update only (`CopyKind::offered`), as before.
- The event `database-checked` is sent a second time once the copy has been sent, so Settings
  shows it.
- The check after launch is started once the app's state is managed, since sending asks the
  projects.
- The privacy policy names the second place (effective 2 December 2026).

## What is left

- **Encryption** of the copy sent (a passphrase the researcher keeps). Not in this increment: a
  passphrase lost loses the copies, and the services already encrypt what they hold; the
  question in Settings says plainly what is sent.
- **Choosing what goes** (a project file of #213 instead of the whole database; the originals,
  scans and recordings, too). Not now: one whole copy is what brings everything back after a
  loss.
- **More than one copy there**, or a weekly one besides the daily: the service's bin keeps the
  copies replaced for some weeks.
- **A copy sent when the researcher asks** (*Send a copy now*), and after a long session without
  a restart: a copy is sent once a day, after the launch's check, as the copies on the computer
  are made.
- **A project file or a moved data folder**: unaffected; the record moves with the data folder,
  and the folder chosen is kept as it was.
- **Untried**: the shell's new code is compiled and tested on Windows ARM64 here; the Mac's
  (the bookmark at the next launch, iCloud Drive's folder in `~/Library/Mobile Documents`) is
  compiled by CI only. To try by hand: OneDrive (installer and Store package), Google Drive for
  desktop, Dropbox and Proton Drive on Windows; iCloud Drive and Dropbox on a Mac, in the disk
  image and the store build after a restart; a USB disk unplugged (the notice, no error at
  launch); a copy brought in from an online-only file, with and without a connection; a conflict
  copy brought in.
