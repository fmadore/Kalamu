# 2026-12-04 · Reliability before the release: keys, batch files, copies, paths and paid answers

## Context

Two audits of `main` at the start of December (a reliability audit at `e6def6b9`, then a review
of the whole repository) were checked against the code before the next release. Most of what
they found held; a few findings were already guarded or deliberate (the job limits left out of a
project file, the diagnostics file's contents, the shortest search terms) and are left as they
are. What held, in order of what it could cost a researcher:

1. **A server's saved key could go to a new address.** Settings kept a server's key when its
   address was edited, and *Find* sent the saved key to whatever address was typed, so a key
   given for one machine could reach another, over plain `http` too.
2. **A Mistral batch's uploaded files could be lost track of.** The batch's request file and a
   transcription's audio segments were recorded only once the batch was created; a crash or a
   refused batch in between left files in the researcher's Mistral account that no later launch
   knew to delete.
3. **The second place could keep two copies.** The copy before was removed once, and a removal
   that failed (a file a sync client holds open) was forgotten, leaving an older copy beside the
   new one, unseen by the app.
4. **A project answer could be paid for twice, and past the ceiling.** Asking the same question
   again while the first call ran (after *Stop*, or a double click) made a second paid call; the
   month's ceiling was checked only before the first attempt, not between retries.
5. **A moved data folder still named the old one.** The job database keeps paths of files
   inside Kalamu's own folder (originals written when a project file was opened, texts frozen
   for a workflow's next step, a library's pages); after a move they still pointed at the old
   folder, which broke once the researcher deleted it.
6. **IPv6 addresses that carry an IPv4 one** (NAT64, 6to4, Teredo) could lead the fetch of a
   library's pages to the local network, and so could any name asked through a proxy, which
   resolves it in Kalamu's place.
7. Smaller ones: a page range past a source's end listed every missing page; the model list
   still named 1.11.0; no database fixtures for 1.11.0 and 1.12.0; a copy brought in from a
   database left open lost what its `-wal` held; a frozen text in a project file was kept
   without checking its fingerprint; exported records and the model list's cache were written in
   place; a move's folder was checked on the window's thread; a cited field's words kept runs of
   spaces; a preset's id read from a file could name a path; CI audited only the Rust
   dependencies.

## Decision

- **A server's key goes only to the address it was saved for**
  (`OwnServers::saved_key_goes_to`, both addresses read through the one address rule). Changing
  the address forgets the saved key, and the form asks for it again; the form says before
  connecting when a key would travel unencrypted.
- **Each uploaded file is recorded as it arrives.** `Provider::upload_batch` takes an
  `UploadLog`, and the engine writes each file's id into the batch's record
  (`requests_file`, then the segments) before the next upload, so cleanup after a crash or a
  refusal finds them. Mistral now uploads, then submits, in two steps like Gemini; its one-step
  submit still deletes at once.
- **The copy before is recorded as left over** before it is removed, and tried again at every
  send until it is gone; a removal that fails is reported as a failed send, so the researcher
  sees it.
- **One paid call per answer.** Asks of the same answer (the same cache key) share one call:
  a second waits for the first and reads its answer from the cache. The month's ceiling is
  checked again before every attempt after the first.
- **A move rewrites the stored paths** (`store::relocate_paths`) in the moved job database before
  it is checked, in one transaction: a text cell that is wholly a path inside the old folder,
  or a string of a JSON document that is, is pointed at the same place in the new one. The
  models' answers and the researcher's corrections are never touched, nor a path outside the
  data folder.
- **IIIF** reads the IPv4 address that NAT64 and 6to4 carry and judges it, and refuses Teredo and
  the local NAT64 prefix outright. Through a proxy, which resolves the name itself so
  `PublicOnly` never runs, every name is first looked up on this computer and refused when any
  of its addresses is not public, as an intranet's names are; a name this computer cannot look
  up within five seconds is left to the proxy, so a network reached only through one still
  works. A proxy that resolves a name differently from this computer is not caught: ignoring
  the system's proxy would be, but would stop every library on such networks.
- The smaller ones are fixed where they are: one unknown entry for a range past the end;
  catalogue revision 6 naming 1.12.0; fixtures added; the `-wal` folded in (`fold_log`); a frozen
  text checked by its SHA-256 before it is kept; whole writes (`write_whole`, a `.pending` file
  renamed); the check moved off the thread; spaces collapsed; `plain_id` on every id read from a
  file; `npm audit --audit-level=high` in CI and the weekly audit.

## Consequences

- A researcher who changes a server's address types its key again.
- Results cached for a cited field whose words held runs of spaces are asked for again once:
  their cache key changed.
- A failed removal at the second place now shows as a failed send until it succeeds.
- The privacy policy says where a server's key goes, that Mistral's uploaded files are recorded
  and deleted after a crash, that the second place's earlier copy is retried, and that a move
  rewrites the stored paths.
- None of this has been tried on a real Mac yet; CI builds and tests all three systems.
