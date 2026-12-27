---
title: Your data and its safety copies
nav: Your data
lede: Your work is on your computer and nowhere else. Here is how Kalamu protects it, where it is, and how to move it.
description: Where Kalamu keeps your work, its daily safety copies, a copy in a synced folder or on a USB drive, and how to move everything to another disk.
---

[Français](fr/data.md)

Your jobs, your corrections, your projects and the answers you paid for are kept in one file, Kalamu's job database. It is on your computer, so a lost or broken computer takes it with it, unless a copy is somewhere else.

## Safety copies of your work

Kalamu copies that file by itself, once each day you open it. It keeps the last three copies, and makes one more before an update changes the file. **Settings › Storage › Safety copies** lists them.

To go back to one, press **Open this copy…**. Kalamu asks, restarts, and shows your work as it was that day. What you had is not deleted: it is kept beside the copies, *Set aside*.

### A copy in a second place

A copy on the same computer does not help if the computer is lost. Under the list, **Also keep a copy in another folder…** puts one elsewhere: in the folder that OneDrive, Google Drive, iCloud Drive, Dropbox or Proton Drive keeps in sync, or on a USB drive.

- **The copy holds everything**: your sources' text, your transcripts, your projects, your dictionary. In a synced folder it goes to that service's servers, like any file you put there. Kalamu says so before it writes anything, and itself sends nothing.
- **Only the newest copy is kept there**, in a folder named `Kalamu safety copies`. Kalamu replaces it each day, and touches nothing else in the folder.
- **If the folder cannot be reached**, because a drive is unplugged or a service is signed out, Settings says so and Kalamu tries again next time.
- **A project [kept on this computer](projects.md#keep-a-project-on-this-computer) blocks it**, because each copy holds every project.

**Stop keeping a copy there** turns it off. The last copy stays until you delete it.

### Opening a copy from another folder

On a new computer, install Kalamu and let your service bring back its folder. Then, under **Safety copies**, press **Open a copy from another folder…** and choose the file, named like `jobs-daily-2026-11-25-091204.sqlite`. Kalamu checks it first. If it is damaged, not fully downloaded, or made by a
newer version, Kalamu refuses it and nothing changes.

From a terminal, `kalamu-cli copies` does the same: see [Safety copies](command-line-settings.md#safety-copies-copies).

## What Kalamu keeps, and how much room it takes

**Settings › Storage** shows the data folder, and what each part of it takes: offline models, jobs and answers, the search's index, pages fetched from a library, safety copies, logs. Under each part, a line says what clearing it would cost you. An offline model can be downloaded again for nothing. The figures of a search by meaning
made online can only be made again by paying again.

**Clear the copies for listening** frees the recordings that Kalamu converted for the review's player. It makes them again when you play them.

Your own files stay where you put them, and Kalamu never changes them. The only originals in its folder are those that came inside a [project file](project-files.md).

## Moving Kalamu's data to another disk

If your system's disk is small, or you want your data on an encrypted one, press **Move…** under **Settings › Storage** when no job is running, and choose a folder.

1. Kalamu says how much it will copy and how much room there is, copies everything, and reads each file back to check it. You can go on working.
2. Press **Restart now**, or wait until you next open Kalamu. Kalamu asks before it drops anything you typed and have not saved. As it starts again, it brings in what changed since, checks the job database once more, and only then uses the new folder.
3. Delete the old folder when you are sure. Until then it stays as it was, with a short `MOVED.txt` inside.

If anything fails on the way, Kalamu keeps using the old folder and says so. If it cannot read a file or a folder, it names it and moves nothing.

- **Not in a synced folder.** Kalamu refuses one that OneDrive, Dropbox, Google Drive or iCloud Drive keeps in sync, as far as it can tell: a service that copies the database while Kalamu writes to it can damage it. Use a [second copy](#a-copy-in-a-second-place) instead.
- **On an external disk**, plug it in before you open Kalamu. If it is missing, Kalamu asks whether to **Use the folder on this computer** for now, or to **Quit**.
- **To move back**, rename the old folder first, or move it away. Kalamu does not copy over it.
- **The Mac App Store's version cannot move its folder**, which macOS keeps for it. The one from the disk image can.
