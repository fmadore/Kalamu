---
title: Save and share a project
nav: Save and share
lede: One file holds a whole project, to take to another computer, to share the checking with a colleague, or to keep in a safe place.
description: Save a Kalamu project as one file with its texts, corrections and descriptions, check it, open it on Windows, macOS or Linux, and find moved files again.
---

[Français](fr/project-files.md)

## Save a project to a file

Under **Project**, **Save to a file…** writes the whole project as one file ending in `.kalamu`.

![Save this project to a file: what the file holds, what it never holds, and its size](images/en/project-file.png)
*What goes into a project file, and what never does.*

| In the file | Left out |
| --- | --- |
| The text read from your documents | Your API keys, always |
| Your corrections, and what you marked as reviewed | Your scans and recordings, unless you tick **Include the original files (scans, recordings)** |
| Tags, descriptions and the dictionary | |
| How you turned, cropped or split your photographs | |

Kalamu shows how large the file will be. Once written, it is read back and checked before it takes its name: *The project is saved in
… and checked: everything in it can be opened.* If anything is wrong, Kalamu says which document it concerns, keeps nothing half
made, and leaves the file you saved earlier as it was.

Anyone who has the file can read everything in it. Look after it as you do the documents.

## Check a project file

Before you rely on such a file as your only copy, or move to a new computer, choose **Check a project file…** in the list of projects.
Kalamu reads the file on your computer without opening it as a project. It says first whether the file is whole, then:

- which version of Kalamu saved it, and how many documents and jobs it holds;
- whether every corrected text and every original file in it is intact;
- which documents will show as **File missing** on another computer, because their files are not in it;
- which files would take another name here, because the system does not accept theirs.

If a copy was cut short or a disk is failing, the check says *This file is damaged*, and names the part concerned. Save it again, or ask
for it again.

## Open a project file

On the other computer, with Windows, macOS or Linux, choose **Open a project file…** in the list of projects. It opens as a new
project beside the others, and changes nothing you already have. A file saved by a newer version of Kalamu is refused: update Kalamu
first. So is a file that holds anything Kalamu does not save in one, such as a kind of file it does not read.

If the file holds the original scans and recordings, Kalamu copies them into its data folder, in a folder of the project's own.
**Delete project**, at the foot of the **Project** menu, removes that folder with it, with any results your jobs wrote there, and
says so before you confirm. Files you keep elsewhere are never touched.

A document shows **File missing** when its file on this computer is not the one that was read, or when it is in a network folder
(`\\server\folder`), until you [say where the file is](#find-missing-files-again). A network folder you opened the project file from is
read as usual.

The project's jobs go on writing their results beside the originals. Those that wrote in a folder of the other computer write in the
project's own folder instead: **Show in folder**, on a job's page, opens it.

The models' answers come with the project: its jobs go on, and their results are exported, without paying again. A **New job** on the same
documents asks its model again, and you pay for it, because Kalamu cannot tell whether a model gave the answers in a file.

> A file saved by Kalamu 1.10.0 may lack a corrected text that an analysis or a translation read. It still opens, and Kalamu names each
> text missing.

## Find missing files again

A document shows **File missing** when its file is no longer where it was: the project came from another computer without its
originals, or somebody moved or renamed them. Its results and your corrections are all there, but its pages cannot be shown or read
again until you say where the files are.

1. On the project's page, press **Find the files…**, then **Choose a folder…**, and pick the folder that holds the files now, or one
   above it.
2. Kalamu looks through it for files with exactly the same content, whatever their names. A renamed file is found. A file with the
   right name and another content is listed apart, and never used.
3. Press **Use these 3 files** (the button gives the number). The review shows their pages again.

Kalamu only reads the files to compare them. It never moves, copies, renames or changes them, and sends nothing. A very large folder is
looked through only in part, and Kalamu says so: choose one closer to the files.
