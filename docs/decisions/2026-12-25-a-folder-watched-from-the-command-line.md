# A folder watched from the command line

**Date:** 25 December 2026
**Issue:** [#589](https://github.com/fmadore/Kalamu/issues/589), a comment on it

## Context

A user's scanner saves every scan in one folder, and a script of their own starts `kalamu-cli run` for
each file that lands. They asked for that in Kalamu. The issue itself, *what is new in a folder*, is
about the documents of a project, and puts a job started on its own out of scope.

Two things were missing: knowing which files of a folder a pipeline has read, and going on alone when a
file cannot be read or the connection drops.

## Decision

- **`kalamu-cli watch <folder> --pipeline <name>`** reads each file that lands, once it has stayed as it
  is for five seconds (`--settle`). It ends with Ctrl+C.
- **The app still never starts a job on its own.** Whoever types the command in a terminal has asked for
  it, has seen where the files go and what may be spent, and can see it run.
- **`run --only-new` is the same reading done once**, for whoever prefers to give the command each week.
  The watch is made of such runs.
- **What a pipeline has read is known by content**: a file's fingerprint, and a finished or unfinished
  job with the same task, models, prompts and settings, whichever shell started it. A file renamed is
  not read again, one changed is. A sample does not count, nor a job deleted. What Kalamu wrote from the
  files is known the same way, so results may lie beside the scans.
- **Each reading is a program of its own** (`kalamu-cli run --only-new`), started by the watch. The data
  folder is then free between two readings: Kalamu can be opened and closed, and other commands typed.
  While another command uses it, the watch waits, at its start too: several watches may be started
  together when a session opens.
- **The folder is looked at every two seconds**, without asking the system to tell of changes: that is
  not reliable on network folders and external disks, where scanners save.
- **One ceiling for the whole watch** (`--ceiling`), else the one that Settings gives a job. A ceiling a
  job would have said nothing of a hundred jobs.
- **Consent is asked once, and holds for the providers named then.** A pipeline changed meanwhile to
  another provider ends the watch.
- **What concerns one file does not end it**: a page failed, a file refused or unreadable. When a group
  of files is refused, its halves are tried, so that one file does not hold back the others.
- **A lost connection is waited for**, as in the app (`--wait-for-connection`, for `run`, `resume` and
  `retry` too).

## Consequences

- A job in the list for each group of files, not one job that grows: a job's files are fixed when it is
  made, and its estimate and record with them.
- `JobSettings` gains the pipeline a job was started from, which older jobs do not have. They are
  recognised by their models and prompts.
- On Windows, a watch holds `kalamu-cli.exe`, so it has to be ended before an update.
- **Left out**: the cheaper mode, whose answers can take a day; a workflow; files added to a project as
  they land; a program that starts with the computer, for which the guide says how.
- #589 stays open for its own subject: *Add what is new* on a project's page.
