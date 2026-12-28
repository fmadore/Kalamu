# A merge asks for no Mac that its pull request passed on

**Date:** 28 December 2026
**Issues:** [#586](https://github.com/fmadore/Kalamu/issues/586),
[#559](https://github.com/fmadore/Kalamu/issues/559)

## Context

Every push to `main` ran the whole of CI and drove the app again, on files their pull request had
just passed with: the last ten merges held exactly the files of their pull request's last commit.
The second run could show nothing new, and it asks for two Macs, which GitHub is short of. Over the
last eight merges (26 and 27 December 2026), CI's Mac job ended eight times without ever being
given a machine, for five of them.

Two other waits were found with it. The Rust job's `apt-get` step had no limit of time, and took
11.7 minutes once where 30 seconds are usual. And the weekly live check of 21 December never got its
machine: nothing was checked, but an issue said it had failed.

## Decision

- **A merge leaves out the Mac when the Mac has passed on the same files.**
  `scripts/already-passed.sh` finds the pull request a commit was merged as, compares the two
  trees, and reads how the job of that name ended on the pull request's last commit. Anything but
  a clear yes (a direct push, a merge before the checks had ended, other files, GitHub not
  answering) is a no, and the Mac runs. CI and the driven app both ask it.
- **`main` runs whole every Sunday**, on every system, and by hand. Rust's cache is saved from `main`
  alone and restored by every pull request; the Mac's is now written by this run, and by any merge
  the Mac still runs on.
- **Ubuntu's packages are fetched within a limit**: four minutes, then a second try from the next mirror
  (`scripts/apt-install.sh`), as the WebKit job already did. Installing what was fetched has no
  limit, so that nothing is left half installed. What Tauri links on Linux is listed once, in
  `.github/actions/linux-libraries`, for CI, the live check and the Linux packages.
- **A live check that never started is asked for again and reported only at its last attempt.** The rule
  that says so (`scripts/unstarted.sh`) is the one `rerun-unstarted.yml` applies, six attempts in all,
  and *Live check* joins the workflows it answers.

## Consequences

- A change of the runner's own image, or of anything outside the repository, is seen on a Mac by the
  next pull request or the next Sunday, no longer by the next merge.
- After an update of the dependencies, the Mac's cache follows on Sunday. Until then its pull
  requests build what changed; running CI by hand on `main` writes it at once.
- The Vulkan SDK's action keeps its own `apt-get`: a pull request that touches it builds llama.cpp
  and publishes it. CI installs the package it asks for beforehand, within the limit.
- The test on the trees looks at the pull request's last commit, which GitHub tested merged into
  `main` as it was. They could differ only if `main` had taken something and dropped it again in
  between, which Sunday's run would show.
