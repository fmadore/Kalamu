# Four faults a third audit found

**Date:** 27 December 2026
**Context:** an audit of the repository as it stood on 25 December (#617) named ten findings. Each was
checked against the first candidate of 2.3.0. These four were reproduced by failing tests, then fixed.
2.2.0 has the second and the fourth; the two others came with what 2.3.0 adds. An impossible day,
such as *1957-05-32*, was settled by [#657](https://github.com/fmadore/Kalamu/pull/657) meanwhile.

## Decisions

- **A name never starts or ends inside one character.** To compare names, some characters are read as
  the letters they stand for: `ﷺ` as four words, `½` as two figures. Two names that each matched a
  word of the same `ﷺ` stopped a pseudonymised copy, or a translation with a glossary, half-way, and
  one name replaced the whole of it. A match now covers a character or leaves it. A term written `ﷺ`,
  or in the words it stands for, is still found in both writings.
- **A document of several pictures is each of its pictures**, for a project kept on this computer. The
  lock knew it by the list of all its pages, in their order. One of its pages read alone, a few of
  them, or all in another order could be sent to a company's service, and so could a locked picture
  made the page of another document. The engine now compares every picture, on both sides, in the one
  place every path asks (`Engine::kept_source`).
- **A range of dates is read from its start**, in the timeline and in the concordance's *Over time*.
  Half of what was written could be lost without a word:
  - A year or century before 1500 and one some six centuries later were taken for the same date in
    two calendars, so *1300–1900* counted in 1900. The Hijri year is now converted
    (`y - y/33 + 622`, at most a year off) and has to give the other. *1344/1926* is still 1926. Of
    two centuries, only a slash says that they are one: *13th/19th century*.
  - *18th–19th century* counted as the nineteenth, since the word comes once. Centuries that share it
    are read together (*fin XVIIIe - début XIXe siècle*, *16th, 17th and 18th centuries*). Where one is
    left over (*18th or 19th century*), the date is listed as not read.
  - *du 1er au 5 mars 1957* was read as 5 March, and *janv.-mars 1957* as March: the ending or the full
    stop before the dash hid it.
- **Every file saved asks for its folder, in the Mac App Store's build.** Kalamu writes a file through a
  temporary one beside it, and macOS grants the file chosen without its folder. A prompt, an export
  profile and a set of questions were exported without asking, and could not be written.
  `savePanels.test.ts` now fails for a Save panel that does not ask. The workflow that starts this
  build in its sandbox looked in the log for two messages the app no longer writes, so a missing
  `llama-server` passed. A test holds its words to the app's.

## Set aside

- *No SQLite connection waits for another*: rusqlite sets five seconds on each it opens.
- *`<availability>` is not allowed in a TEI `<bibl>`*: it is, and moving it as proposed makes the file
  invalid.
- *Quit in the notification area leaves an unsaved draft without asking*: it does, on purpose
  ([decision](2026-11-25-fixes-of-the-review.md)).

What can wait has an issue: [#648](https://github.com/fmadore/Kalamu/issues/648),
[#649](https://github.com/fmadore/Kalamu/issues/649), [#650](https://github.com/fmadore/Kalamu/issues/650),
[#651](https://github.com/fmadore/Kalamu/issues/651), [#652](https://github.com/fmadore/Kalamu/issues/652),
[#653](https://github.com/fmadore/Kalamu/issues/653), [#654](https://github.com/fmadore/Kalamu/issues/654),
[#655](https://github.com/fmadore/Kalamu/issues/655) and
[#656](https://github.com/fmadore/Kalamu/issues/656).

## Consequences

- No new column, and no stored record changes. A date is read when it is shown: the bars of a project
  change at once.
- A job on a picture of a kept project that was sending when the app is updated is refused when it is
  resumed. What it had read stays.
- Each fix has a test that fails without it. None has been tried on a real Windows PC or a real Mac: the
  folder asked for before an export can only be tried in the Mac App Store's build.
