---
title: Your data and safety copies
lede: Where Kalamu keeps your work, how to move it, and how to get it back.
description: What Kalamu keeps on your computer and how much room it takes, moving the data folder to another disk, and restoring your work from a safety copy.
---

[Français](fr/data.md)

## What Kalamu keeps, and how much room it takes

**Settings › Storage** shows Kalamu's data folder, with **Show in File Explorer**
(**Show in Finder** on a Mac, **Show in File Manager** on Linux), and what each part takes: offline
models, original files from
project files, jobs, answers and corrections, frozen texts, the search's index and vectors,
safety copies, logs and working copies. Under each, a line says what clearing it costs and
where it is done: removing an offline model is free to undo by downloading it again, while
the search by meaning's vectors can only be made again by paying for the embedding again.
**Clear the copies for listening** frees the copies of recordings converted for the review's
player; they are made again, on your computer, when played. Measuring sends nothing.

## Moving Kalamu's data to another disk

When the system's disk is small, or you want your data on an encrypted disk, use **Move…**
under **Settings › Storage**. Choose a folder: Kalamu says how much it will copy and
how much room the disk has, then copies everything and reads each file back to check it. You
can keep working meanwhile, or press **Stop**. Once the copy is checked, **Restart now** (or
whenever you next open Kalamu) switches to the new folder: Kalamu brings in what changed since
the copy, copies the job database whole and checks it, and only then uses the new folder. If
anything fails on the way, Kalamu keeps using the old folder and says so. **Cancel the move**
forgets a copy waiting for the restart and removes it.

The old folder is left as it was, with a short `MOVED.txt` inside, until you delete it. Your
logs and the copies for listening are not copied. Moving waits until no job is running.

To come back to the folder the data was moved from, rename that old folder or move it elsewhere
first, keeping it until you are sure you no longer need it, then use **Move…** and choose the
folder that held it: Kalamu copies the data folder in use there, as for any move. Kalamu refuses
to copy over the old folder while it is there, since work done in it when the moved folder could
not be found is only there.

Kalamu refuses a folder that OneDrive, Dropbox, Google Drive, iCloud Drive or another service
syncs, as far as it can tell: a service copying the job database while Kalamu writes to it can
damage it. On a Mac it warns about the Desktop and Documents, which iCloud may sync. If the
moved folder is on a disk that is not connected when Kalamu opens, Kalamu asks whether to
**Use the folder on this computer** for now or **Quit**, so you can connect the disk first.
Quitting Kalamu while it asks, or closing the question, quits.
The Mac App Store's Kalamu cannot move its data folder, which macOS keeps for it; the copy from
the disk image can.

## Safety copies of your work

Kalamu keeps everything (your jobs, corrections, projects and the answers you paid for) in one
file, its job database. It copies that file by itself: once each day you open Kalamu, the last
three kept, and once before an update changes it. The copies stay on your computer. **Settings
› Storage › Safety copies** lists them with their date and size, shows the folder with **Show
in File Explorer** (**Show in Finder** on a Mac, **Show in File Manager** on Linux), and **Open this
copy…** opens one in place of
the database, after asking: Kalamu restarts, and the database as it was is kept in the same
folder, *Set aside*, so nothing is deleted. Work done after the copy's date does not show.
Opening a copy waits until no job is running.

A copy is not made when it would leave the disk with less than 1 GB free; Settings then says
so. Free some space and the next day's copy is made.

### A copy in a second place

These copies are on your computer, so a lost, stolen or broken computer takes them with it.
Under the list, **Also keep a copy in another folder…** asks for a folder: the folder that
OneDrive, Google Drive, iCloud Drive, Dropbox or Proton Drive keeps in sync, or a USB drive.
Before anything is written, Kalamu says which service syncs that folder, when the folder's
name tells it, and that the copy holds everything: the text of your sources, your transcripts
and corrections, your projects and your dictionary. Kept in a synced folder, the copy is sent
to that service's servers, as any file you put there is; Kalamu itself sends nothing and asks
for no account. Click **Keep a copy there** to agree.

From then on, each day you open Kalamu, the newest daily copy goes into a folder named
`Kalamu safety copies` inside the folder you chose, and the copy Kalamu put there before is
removed once the new one is whole. Only one copy is kept there, to spare your service's
space; Kalamu never touches the other files in that folder. Settings shows the folder, with
**Show in File Explorer** (**Show in Finder** on a Mac, **Show in File Manager** on Linux), and the
date and size of the copy
there. When the folder cannot be reached (a drive not plugged in, a service signed out),
Settings says so and Kalamu tries again the next time it opens; so too when the copy put
there before cannot be removed yet, as while its sync service still holds it. No copy goes there either
when its disk would keep less than 1 GB free beyond the copy, as on a small USB drive: the
folder is still kept, and Settings says how much is free. If you delete the copy from that
folder yourself, Settings no longer shows it, and Kalamu puts the newest copy there again the
next time it opens. **Stop keeping a copy there** turns it off; the copy already there stays
until you delete it.

If you have a project kept on this computer, Kalamu will not use a second place, because each
copy holds every project: it refuses to set one up and writes no copy while any project is kept
on this computer, naming which one. Settings says so as soon as you keep a project on this
computer, and once no project is kept, the newest copy goes there again at once.

### Opening a copy from another folder

On a new computer, after a loss, install Kalamu and let your service bring back its folder.
Then, in **Settings › Storage › Safety copies**, click **Open a copy from another folder…** and
choose the copy (a file named like `jobs-daily-2026-11-25-091204.sqlite`). Kalamu copies it
next to its own copies and checks it first: a file that is not a copy of Kalamu's job
database, one made by a newer version, or one not fully downloaded yet is refused, and nothing
changes. Once checked, the copy is listed as *From another folder* and Kalamu asks whether to
open it, as **Open this copy…** does: Kalamu restarts, and the database it replaces is kept.

From a terminal, `kalamu-cli copies` lists the copies, sets the second place and brings a copy in:
see [Safety copies](command-line-settings.md#safety-copies-copies).
