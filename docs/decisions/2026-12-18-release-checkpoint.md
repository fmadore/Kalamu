# Architecture checkpoint before the next candidate

18 December 2026

## Context

From `v1.16.0` to `159fa54d`, the CLI gained access to most of the desktop app's work.
Both programs can change the same database, send the same documents and advance a workflow.
Quick decisions also introduced a path from model probabilities to project tags.

## Decision

Keep the two shells thin. The engine owns workflow progression and the shared startup code
owns consent persistence. The desktop app must hold the data folder lock before opening
the database. Both shells revoke consent before publishing a changed destination. If a
later write fails, the researcher may need to consent again to the original destination.

The keychain and the server file commit separately. For a change of address with a
replacement key, both shells use `ToSave::publish`. Clear the keychain entry, publish
the address and only then save the replacement. If publication fails, restore the old key
at the unchanged address. If key storage fails after publication, keep the new address
without a key. An interrupted save may require a key to be entered again.

The Windows installer reads the type and unexpanded text of the user PATH together.
It preserves that type and checks space for the actual installation folder. To test both
hooks without changing PATH, run `scripts/test-command-line-hooks.ps1` with Tauri's NSIS
installed. The script compiles a test program using a disposable registry key.

Recover only the requested run in the CLI. After reporting a resumed step's completion,
keep listening for dependent jobs with the same subscription. Leave launch recovery of
all runs to the desktop app. Resolve a relative data folder before recording frozen paths.

Validate probability distributions in core and preserve the number of levels returned by
the server. Group pieces and project documents by source while preserving their order.
Discard superseded table and sort responses. Only a current preview can be confirmed.
Record the thresholds actually used, including extra precision entered at the command line.
The [ordering fix in #515](https://github.com/fmadore/Kalamu/pull/515) handles successive
records in the same millisecond. Both changes were tested together at `3b88a346`.

## Consequences and candidate checks

- Upgrade a copy of a 1.16.0 data folder. Start each shell while the other holds the folder,
  then repeat during shutdown. Resume a paused workflow from another directory and check
  project links, frozen inputs, provider call counts, spending and the final JSON event.
- Change a server address and its tunnel setting. Check file and embedding consent after
  restart, including a failed settings write. Try a kept project with each destination.
- Repeat the stand-in server tests with a locked system keychain. Check that neither
  server receives the other server's key after a restart.
- With a large job, move thresholds while pages arrive. Check the preview, applied tags,
  memo, CSV and workbook against each other. Include a blocked page and a model change.
- Exercise installer updates with a long Windows user PATH, the signed Mac bundle and
  its offline server, and the Linux package. Test packaged helpers on each architecture.
  Check PATH entries containing literal percent signs through a full uninstall and reinstall.

The shared model-choice fixture remains the guard for [#498](https://github.com/fmadore/Kalamu/issues/498).
Moving the entire New job form to asynchronous Rust calls warrants its own change.
The [removed-server comparison](https://github.com/fmadore/Kalamu/issues/497) remains open.
