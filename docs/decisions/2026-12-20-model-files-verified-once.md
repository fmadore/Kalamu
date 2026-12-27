# Model files verified once, not each session

**Date:** 20 December 2026

## Context

Every offline model file is pinned by size and SHA-256, checked as it downloads, and checked again
before an engine opens it, so a damaged or replaced file never reaches native inference. Since
[the OCR vision models](2026-11-06-ocr-vision-models.md) that second check was made once per
session for each file: the first run after a launch read the whole file to hash it, unless its
size and write time were those already seen in that session.

That was written when the largest file was about a gigabyte. The offline language models now run
to 37 GB ([server and tiers](2026-12-19-offline-language-models-server-and-tiers.md)). Hashing one
took minutes on a laptop's disk, through an 8 KiB buffer, at the first request of every session,
with the host's turn held, so every other offline request waited behind it. The same stamp was
also kept twice in memory, by the host (`Checked`) and by the model manager (`verified`).

## Decision

- **The verified stamp is kept beside the files.** Each models folder holds `verified.json`: for
  each file name, the length and last write time the file had when its hash was found right, and
  the SHA-256 it was checked against. It is written when a download installs a file (its hash was
  checked as it came) and when a later check hashes it.
- **A file is hashed again only when the record does not vouch for it**: no record, another
  length or write time, a record made against another hash (a release that pins another file
  under the same name), a write time the system does not report, or a record that cannot be read.
  A hash that fails removes the file's line; so does removing the model in Settings.
- **One cache in memory.** `ModelManager` answers for both (`verified_leases`); the host's
  `Checked` is gone.
- **The hash reads a megabyte at a time**, as `media::hash_file` does.
- **The voice-activity model is checked too** (added on
  [27 December 2026](2026-12-27-four-faults-a-third-audit-found.md)). Only its length was, and a
  damaged one could take speech for silence. One that fails is logged and removed: recordings are
  decoded whole, as without it, and the next speech model downloaded brings it back.

## Consequences

- The first request of a session starts at once; a model is read whole only by `llama-server`
  loading it.
- What is given up: a file whose bytes change while its length and write time stay the same is no
  longer caught at the next launch. Disk corruption does that, and so does a program that sets
  the time back on purpose. The first is rare and shows as a model that fails to load or answers
  nonsense; removing the model and downloading it again hashes it afresh. The second was never
  what the check defended against: whoever can write in the models folder can write the record
  too, as they could already replace the program that reads them. The check is for damaged and
  mixed-up files, and it still catches every file written since it was last checked.
- A models folder copied to another computer or moved with the data folder keeps its record
  where the copy keeps write times, and is hashed once more where it does not.
- The record names files only (file name, length, time, hash): nothing of the researcher's
  material, and it is not sent anywhere.
