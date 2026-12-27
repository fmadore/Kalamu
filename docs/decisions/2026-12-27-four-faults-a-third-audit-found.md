# Four faults a third audit found, and fourteen others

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

## The nine others

They could wait, and each had an issue. They were fixed before the release all the same.

- **The same names in two fields are two proposals** ([#648](https://github.com/fmadore/Kalamu/issues/648)).
  Two spellings listed among the people and among the places could be proposed as one name in one of the two
  alone. What is typed, or turned down, now stays with its field. `kalamu-cli` gives each a reference of its
  own, so one noted before the update finds nothing: `proposals` lists the new one.
- **A BibTeX entry begins where `@` opens one** ([#649](https://github.com/fmadore/Kalamu/issues/649)):
  a type, then a brace. A line of an abstract that starts with the name of an account (`@radio_faso`) ended
  its reference there, and the reference was set aside.
- **A right-to-left line is cut around a drawn region** ([#650](https://github.com/fmadore/Kalamu/issues/650))
  in a searchable PDF, as any other line is.
- **Escape is for the dialog on top** ([#651](https://github.com/fmadore/Kalamu/issues/651)). The one beneath
  closed too, and a region being drawn was left.
- **The website's search cuts what is typed where its index does**
  ([#652](https://github.com/fmadore/Kalamu/issues/652)). *"quick"* and *l'archive* found nothing.
- **Restarting to use a moved data folder asks first** ([#653](https://github.com/fmadore/Kalamu/issues/653))
  about what is typed and not sent, as closing the window does.
- **The engine has a step's job tied to its project** ([#654](https://github.com/fmadore/Kalamu/issues/654)),
  through `SourceDocuments::tie`, as it makes the job. Each shell tied it on hearing that the step had
  started, and missed that when it fell behind. The issue proposed that each catch up on what it missed:
  the tie would have stayed in two places, and depended on both listening. A crash between the two writes
  still leaves a step untied. Its job is in Jobs, to be added to the project by hand.
- **The model that finds speech is checked before use** ([#655](https://github.com/fmadore/Kalamu/issues/655)),
  as the others are ([decision](2026-12-20-model-files-verified-once.md)).
- **The release workflow** ([#656](https://github.com/fmadore/Kalamu/issues/656)) checks that
  `transcribe-helper` is signed and starts in the Mac's disk image, and publishes when the Linux packages are
  turned off.

## Five more

The first is the audit's third finding, left for later because what it proposed does not close it. The
others were found while the thirteen above were fixed.

- **The answers of a project file serve the jobs that came with them.** An answer is kept by what was asked:
  the page, the model, the instructions. Those of a file were put with this computer's own, so a job that
  asked the same was given them, and nothing in a file shows that a model gave what it holds. Each now has a
  key of its own, the one it had marked with the project it came in as (`kalamu_core::brought`), which no
  request made here gives. The jobs that came with it hold that key: they resume, are checked and are
  exported without paying again, and so are the rest of a sample and a comparison made from them.
  - The audit proposed to leave out the answers that no record of the file names. Kalamu does it too, and it
    is not enough. A column saying where an answer comes from would have changed the database, and every
    read of the answers would have had to look at it.
  - It has a cost: a new job in an opened project pays for pages that the file's own jobs had read. Its
    estimate says so before it starts.
  - The answers of a file opened before the update stay with this computer's: nothing says which they are.
  - How a photograph is turned, cropped or split still comes with the file where this computer has nothing
    for it ([decision](2026-12-12-project-file-preparations-and-originals-found.md)): the review shows it.
- **A page read again is asked about first.** A job whose answers all seem to be here starts without a
  question. When one has to be asked for again, as the model of the researcher's own server changed under
  its name, its page was sent without consent, even from a project kept on this computer since. A run now
  asks before it sends to a provider that its start did not name (`Engine::agreed_to_send`), and pauses the job
  when it may not.
- **A name ends where `ﷺ` or `ﷻ` begins.** Written against one of them, without a space, it was taken for a
  longer word: it stayed readable in a pseudonymised copy, and a glossary's term was not sent. The two are
  now read as if a space parted them, in the text and in the dictionary. The marks that a PDF writes in
  shapes of their own (`ﱠ`) hid the name that holds them in the same way, and now belong to the letter
  before, as typed marks do.
- **The search by meaning follows its preparation with the set-up folded.** It listened only while the
  set-up was open, and *Pause* could stay after the end.
- **An address the website cannot read** (`#100%`) leaves a page of the guide its buttons.

## Consequences

- No new column. A job made from one that came in a project file names that job in its settings
  (`JobSettings::answers_of`). A date is read when it is shown: the bars of a project change at once.
- A job on a picture of a kept project that was sending when the app is updated is refused when it is
  resumed. What it had read stays.
- Each fix has a test that fails without it, but the release workflow's: its condition was tried by hand on
  thirty cases of a release, and its check of the disk image runs with the next candidate.
- None has been tried on a real Windows PC or a real Mac: the folder asked for before an export can only be
  tried in the Mac App Store's build.
