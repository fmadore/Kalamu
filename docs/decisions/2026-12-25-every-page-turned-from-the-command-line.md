# Every page turned from the command line

**Date:** 25 December 2026
**Issue:** [#607](https://github.com/fmadore/Kalamu/issues/607), a comment on it

## Context

A user traced a model's wrong spellings to their scans: open books, saved lying on their side. In the app,
*Turn or crop…* turns and splits them. They read their folders with `kalamu-cli run`, where nothing could.

## Decision

- **`--turn 90`, `180` or `270`** turns every image of the job clockwise. **`--split-double-pages`** reads
  each double page as two, and **`--fold`** says where the two meet. `run`, `runs start` and `watch` take
  them.
- **The turn is counted from how the file shows**, not from how the page was last turned: a command given
  twice, or a watch started again, turns nothing twice. `--turn 0` puts the images back.
- **It is the app's own preparation** ([decision](2026-12-02-image-preparation-kept.md)), kept with the
  image: later jobs, in the app too, read it the same way, and ALTO and PAGE XML place their text on the
  image as it was taken. A split asked alone is the file's *Split double pages*, for that job only.
- **What was done by hand stays.** A crop turns with its page. A double page kept whole stays whole. A
  fold stays until the page is turned by a quarter, which makes it another page.
- **A double page is one that would be, once turned.** A page saved on its side is not wider than it is
  high, so asking the file would find none.
- **Without a job, nothing is kept.** The pages are prepared before the estimate, which has to count
  them, and put back on a dry run, a refusal or a stop.
- **Asked of what cannot be turned, it is refused**, not passed over: a PDF, whose pages Kalamu cannot
  prepare yet, or a photograph in a format it does not decode. With `--only-new`, and so in a watch, that
  file is named and the others are read.

## Consequences

- `Engine::prepare_every_page` does it for a source, whatever asks: the app could offer it too.
- **Left out**: finding by itself which way a page lies. A wrong guess would turn pages that are right.
