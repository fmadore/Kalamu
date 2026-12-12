# 2026-12-12 · A project file carries its photographs' preparations, and its originals are found again

## Context

Two gaps were left in a project saved as one file
([decision](2026-11-20-project-file.md), [#213](https://github.com/fmadore/Kalamu/issues/213)):

1. **Photographs' preparations stayed behind.** A preparation (*Turn or crop…*, #53) is kept in
   the job database's `page_preparations`, keyed by the photograph's SHA-256 and the page's
   frame, apart from any project ([decision](2026-12-02-image-preparation-kept.md)). The project
   file listed that table among those it leaves empty. The jobs it carries keep the
   preparation they froze (`SourceFile::prepared`), so their review and exports were right on the
   other computer; but New job there found no preparation for the same photographs, so a new
   job on a document read its pages as photographed, under other cache keys, and *Turn or
   crop…* showed them unprepared.
2. **Nothing found missing originals again.** A project opened from a file saved without its
   originals, or whose files were moved, shows its documents as *File missing* (the documents'
   paths, checked with `Path::exists` in `kalamu_projects`), and the decision of 20 November
   left "pointing a document at a file found on this computer" for later.

## Decision

### Preparations in the file

- **`page_preparations` is carried**, last in `TABLES`, for the fingerprints of every original
  the project's documents and jobs name (a photograph, each page of a document of images, and
  the pages a job froze): `WHERE sha256 IN (:photos)`. A preparation of another project's
  photograph stays behind.
- **On opening, this computer's own preparation wins.** The rows are put in with `INSERT OR
  IGNORE`: a page (same SHA-256 and frame) this computer already has a preparation for keeps
  it, and the file's is left out; nothing prepared here is overwritten. The rows are taken as
  they are, never passed through the identifiers' remapping (they hold none). The sentence after
  opening says how many pages' preparations came in and how many were kept as they were here
  (`ProjectFileOpened::preparations`, `preparations_kept_here`). A page this computer once
  prepared and then set back *As photographed* has no row, so the file's preparation comes in:
  only a preparation kept here is taken to be the researcher's choice. *This rule is an
  assumption for the maintainer*: the other one (the file's wins) would make the other
  computer's next jobs read the pages as the colleague did, at the price of changing what the
  researcher had set here without asking.
- **No new format version.** The table is part of the job database's schema since its migration
  for preparations (1.13.0), and the file is that schema: a file saved before this change opens
  with no preparation, as before (tested on a file wound back to before that migration); a file
  saved now opens in a Kalamu of the same schema that predates this change, which leaves the
  preparations out. Raising `version` would have refused it there for nothing. As every file
  saved since `jobs::ERROR_REASON`, it is refused as newer by 1.14.0 and earlier, whose schema
  is older; that is the schema's doing, not this change's.
- All or nothing as before: the rows go in the same transaction as the project's.

### Originals found again

- **Where the missing state lives.** A document is missing when one of its files is not on the
  disk (`kalamu_projects::documents::is_missing`); a job's source is read from the path its row
  keeps (`media::check_unchanged`, which hashes a file again whose modification time differs, and
  refuses one whose bytes differ). So pointing the paths is all the engine needs: the review's
  scan, a retry and a new job on the document all read the path, and the cache keys hold the
  fingerprint, never the path, so nothing is read again that was read.
- **Listed by `kalamu_projects`** (`Projects::missing_originals`): each file missing once, a page
  of a document of images on its own, with its fingerprint, size and the documents naming it.
- **Looked for by `kalamu_media`** (`look_for`): the folder chosen and its sub-folders, depth
  first in name order, at most 12 folders down and 200,000 files (`originals::MAX_DEPTH`,
  `MAX_FILES`), links never followed, a folder that cannot be read passed over. Only a file of a
  missing original's size, or of its name, is read to its SHA-256, so a large folder of other
  files costs a listing. A `StopSignal` stops it between files and between chunks of one file;
  the shell runs it off the window's thread, says how far it is a few times a second
  (`originals-progress`) and stops it with `stop_finding_originals`. A search started while one
  runs stops the first.
- **Matched by fingerprint, never by name** (`kalamu_core::originals::set_against`, no I/O). Of
  several files with the right bytes, the one with the original's name is taken, else the first
  seen. A file with a missing original's name and other bytes is listed as *Same name, other
  content: not used* and never linked. What is still missing is listed.
- **Pointed only on confirmation, by the store** (`ProjectArchive::relink_originals`, command
  `relink_originals`): a found file replaces a path only when one of the project's documents
  names that path with that fingerprint, the path is still missing and the file found is there.
  In one transaction, every cell of the project's rows (the rows a project file of it would
  carry) that is wholly such a path, or a JSON string that is, takes the new one, as opening a
  file points paths at the originals it carried: documents, jobs (only the sources with that
  path), snapshots' `original_path`, units, passages, regions. A document of images follows its
  first page's folder. The models' answers, the corrections and the preparations are never read.
  The files are never moved, copied or changed.
- **In the interface**, the project's documents pane says how many documents miss their file,
  with *Find the files…*, which opens a dialog: *Choose a folder…*, the count of files looked at
  with *Stop*, then what was found, what is not used and what is still missing, and *Use these
  N files*.

## Consequences

- No migration of the job database. `ProjectFileOpened` gains two numbers; core gains
  `originals` (types and the match), media `look_for`, projects `missing_originals`, the store
  `project_file/relink.rs`; the architecture test is unchanged.
- Three commands: `find_originals`, `stop_finding_originals`, `relink_originals`.
- The privacy policy says that a project file holds the preparations, and that *Find the
  files…* reads a folder's files on the computer and writes the paths found into the job
  database once confirmed.
- Not done: a modification time written with the path found, so the first run after hashes the
  file once more (`check_unchanged`); finding originals from *Check a project file…* before
  opening; the pseudonym table and workflow runs in the file, a merge, the file association,
  which #213 keeps.
