# What is new in a project's folders

**Date:** 28 December 2026
**Issue:** [#589](https://github.com/fmadore/Kalamu/issues/589)

## Context

A folder added to a project goes on growing: the photographs of the next visit, the next recordings. To add
them, the researcher had to remember which files were in the project already. The command line could read what
is new in a folder ([decision](2026-12-25-a-folder-watched-from-the-command-line.md)), but knew nothing of a
project's documents.

## Decision

- **Said, never done.** As a project opens, its folders are looked in, in the background, and a line says how
  many files are new. *Add what is new…* lists them. Adding them and starting a job stay the researcher's.
  No folder is watched.
- **Which folders.** One the researcher added or chose is looked through with its sub-folders. One known only
  from its files is a guess: *Downloads* may have given two PDFs of sixty. It is looked in only when it gave
  two files or more and the project holds at least as many of its files as it does not, and never in its
  sub-folders. The others are listed as not looked in, with a button. *Stop looking here* holds until taken
  back.
- **What is new.** A file of a kind Kalamu reads that the project does not hold. The project holds a file when
  the path is one of its documents', or the name, size and date, or the content. The content is read only
  when the size and the date, or a size few documents share, make it possible: scans saved uncompressed all
  have one size, and reading each would take as long as adding it.
- **What was already there is not new.** At the first look, a file that is no newer than the last document
  added from its folder was left out by whoever added the others. Else each project made before this version
  would open on every file its researcher once chose not to add. For a folder chosen in the list itself, all
  that the project does not hold is new.
- **Left out is remembered** by path, and by size and date, so that a file moved afterwards is not offered
  again. A document taken out of the project leaves its file out too.
- **Never listed**: hidden and temporary files, empty ones, results Kalamu wrote (their `provenance.json` or
  the list of exports says so), links, and what is in Kalamu's own data folder.
- **A look has bounds**, in files and in depth, those of *Find the files…*. Past them, the folder says it was
  not looked through whole. It stops when the project's page is left.
- **Read as the others were.** The files added can open New job with the task and the set-up of the project's
  last job that read files of that kind. That set-up is a pipeline that is not saved (`Engine::pipeline_of`),
  which `kalamu-cli run --like <job>` uses too.
- **The same code for both shells**: `kalamu_shell::new_files`, called by the project's page and by
  `kalamu-cli projects new-files`.

## Consequences

- The job database gains two tables: the folders asked about, and the files met there that the project does
  not hold. They stay on this computer: a project file does not carry them, as its paths are another's.
- A project file saved by this version is not opened by an older one, as after every change to the database.
- In the Mac App Store's copy, choosing a file gives access to that file, not to its folder. Such a folder is
  said to be out of reach until the researcher shows it once; it is then kept for later launches. The folder
  chosen in *Find the files…* is now kept too, which nothing did before.
- `kalamu-cli projects add` takes folders.
- **Left out**: a document whose file changed since it was added, and files that land while the project is
  open.
