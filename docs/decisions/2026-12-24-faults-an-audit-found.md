# Faults an audit found, fixed before 2.3.0

**Date:** 24 December 2026
**Context:** an audit of the whole app before the tag of 2.3.0 found faults that 2.2.0 has too.
Those where words are lost, a name goes out, money is spent past a ceiling, or a file from someone
else is trusted too far were fixed first, then those that cost money
([#580](https://github.com/fmadore/Kalamu/issues/580)), then those that spoil a result
([#581](https://github.com/fmadore/Kalamu/issues/581)), then the app's smaller ones
([#582](https://github.com/fmadore/Kalamu/issues/582)) and the command line's
([#583](https://github.com/fmadore/Kalamu/issues/583)), with what two users reported meanwhile
([#606](https://github.com/fmadore/Kalamu/issues/606),
[#607](https://github.com/fmadore/Kalamu/issues/607)). Speed, a pass over the screens and upkeep
are in issues ([#584](https://github.com/fmadore/Kalamu/issues/584) to
[#586](https://github.com/fmadore/Kalamu/issues/586)), and the features the audit proposes in
[#587](https://github.com/fmadore/Kalamu/issues/587) to
[#591](https://github.com/fmadore/Kalamu/issues/591).

## Decisions

### Work kept

- **The review saves its changes one after another.** A cell typed just before *Mark as reviewed*
  was sent and then overwritten by the page as it stood before. A page is now marked reviewed once
  the changes asked for before are kept, and stays unmarked when one of them fails.
- **A saved item never takes another's place in silence.** A new item saved under a name already
  used took the id of the one that had it, so a second *My questions* replaced the first. A new
  question set, export profile or workflow is now numbered, and a pipeline, found by its name, asks
  before saving over one (`--replace` on the command line).
- **What is typed is kept, or asked about before it is lost.** Leaving a screen dropped the changes to
  an analysis and the speakers' names, which now ask as a correction does. What the next interview's
  brief is made from stays with its project until Kalamu closes, which asks: it is not a draft of
  anything saved.
- **An import adds everything or nothing**, each prompt checked before the first is written. A prompt
  already here is used whatever file it came from, so a pipeline run again from its file adds none.
  A default is matched by its id alone, never by its words, which a later version may change.
- **A decision and its record are one write.** A sort's tags are told from the researcher's by the
  record, so a tag without one read as theirs, and a later sort left it.
- **The data folder is not moved while any of it cannot be read**, rather than moved without it.
- **A list of servers that cannot be read stops `kalamu-cli`**, which leaves the file where it is. The
  app sets it aside at launch and says so; a command in a script would have gone on as if there were
  no server.
- **How a text file's bytes are read is found when it is added**, and kept with the job's source:
  UTF-16 by its mark, Windows-1252 when its accents are not UTF-8's. A job made before reads its
  files as it did, since its quotations are places in that text.
- **A job never writes over a file of the researcher's.** Names were settled from the jobs kept
  alone, so a transcription of one's own beside its scan, `letter.txt` beside `letter.pdf`, was
  replaced by the first job that wrote text there. A file already there under one of a job's names
  now takes that name from the job, which writes under its model's, unless a job's
  `provenance.json` is beside it and it was not changed since. Settled when the job is recorded, or
  when a project file brings it: a file made between then and the first write is not seen, and
  another computer's results in a shared folder, which no job kept here wrote, are still replaced.
  (Amended on [26 December](2026-12-26-eight-faults-a-second-audit-found.md): a file is a job's when that
  record lists it as it now is, whatever its date.)
- **A file changed while its job runs is not sent.** A text, a recording or a PDF sent whole is read
  again for each piece, up to a day later in economy mode, and its answer was kept as that of the
  file that was added. It is now refused with the reason a new run already gave.
- **Word sources go through the reader that already served a draft's quotations**, with the notes,
  text boxes, equations, tables in a cell and no-break hyphens `docx-rs` leaves out. A file that
  holds none of them reads the same to the character, which adding it checks against `docx-rs`, so
  nothing answered to it is paid for again. One that does says so in `provenance.json`
  (`word_in_full`). `docx-rs` is given the text alone, never a file cut short or its elements deep
  in one another: it waits for ever on the first and runs out of stack on the second.

### Files read

- **A passage's key says how its text was cut.** A passage is known by its number, so a long text
  written on Windows, now cut at its paragraphs, would have been given the answers to the passages it
  was cut into before. A job made before goes on with those, and a text sent whole is unchanged.
- **A recording that does not say how long it lasts has it measured**, its sound read to the end
  without being decoded: an hour takes a few seconds. The last piece of any recording now runs to the
  end of the file, whose own word on its length can fall a little short.
- **A Word file is held to its model's limit by what it says its text unpacks to**, and read only when
  that may be too long: it is compressed, so its size says nothing.
- **A Word file is estimated by its text**, read once while Kalamu is open, since its size also counts
  its pictures. The same measure tells an answer that rightly found nothing in a short text from one
  that failed: by its size, a short Word file passed for a long one, and failed in economy mode after
  it was paid for.
- **A TIFF's page is turned upright when its scanner marked how it lies**, as a photograph is by its
  EXIF data. The turn is the page's preparation until the researcher gives it one
  (`PreparedPage::by_file`), so a job made before goes on reading the page as it is stored, with its
  text placed there. A new job reads such a page again. A mark that also mirrors the page is ignored,
  as all of them were.

### Quotations, references and records

- **A quotation is looked for in the document's words alone.** The passages of a synthesis are each
  sent after their interview, their speaker and what the analysis that found them wrote. The model
  still reads that introduction, and a quotation taken from it is now left out as one found nowhere
  is, in the answers already kept too.
- **A Word file is cited by its paragraphs, its text unchanged**, since a blank line between them
  would have every one of them paid for again. An answer names its passages by number, so a job made
  before keeps the numbers it was given.
- **What a bibliography file says is kept where it cannot be resolved**: an abbreviation the file
  does not define stays as written, and a month's number is given to a month alone.
- **A record holds each prompt as it was sent**, headings included, since its fingerprint is printed
  beside it: a workflow's record sets its own headings a level lower instead.
- **What a server of the researcher's own was asked is recorded once it answered**, since a server
  that refuses timed segments is asked again for the text alone.

### Files written

- **A searchable PDF's text is set as it is seen.** Chrome, Edge and Firefox take a page's text in the
  order it is drawn and turn right-to-left words back into the order read, so Arabic set in the order
  read came out backwards. The Unicode algorithm places it (`kalamu_core::direction`, the
  `unicode-bidi` crate). A Latin name in an Arabic line is found word by word in Chrome and Edge,
  which give its words back in the other order; Firefox finds it whole.
- **A searchable PDF is made of the PDF that was read**, known by its fingerprint. What a program adds
  at the end of the file, as many do when a note is saved in it, is left out: the pages before it are
  those that were read. Any other change is refused, since nothing says which page is which any more.
- **A subtitle line without spaces is cut between characters**, never before a stop or a small letter,
  and without a dictionary: a word of Japanese, Chinese or Thai can be cut in two. A dictionary for
  each language would weigh more than the fault.

### What goes out, and what stays

- **A pseudonymised copy goes out under the document's title with its replacements applied**, and
  its provenance names neither the original file, the title, the description nor the project. The
  ids stay, so that the file can be matched. The title was the person's name in most projects of
  interviews.
- **A copy finds more, and says what it leaves.** Names cut by a hyphen at a line's end, touched by
  a note's number or written with characters nobody sees are replaced. A surname or a first name
  alone is still never replaced by rule, as someone else may bear it: it is underlined and listed,
  with a button to replace it everywhere. A translation's glossary finds its terms by the same
  rules. They are part of a page's cache key, so finding more has a page translated, and paid for,
  again: it was done before 2.3.0, the first release with a glossary
  ([#581](https://github.com/fmadore/Kalamu/issues/581)).
- **Keeping a project on this computer stops what is sending its files**: recorded with
  [the lock](2026-11-28-a-project-kept-on-this-computer.md).
- **A server on the internet is asked nothing until work needs it.** Settings › *Ollama and other
  servers*, a job's page with failed pages and the diagnostics file each asked the saved servers what
  they hold, and one that starts when it is asked, as a rented graphics card can, was started and paid
  for by a screen being opened. Now only a server on this computer or its network is asked
  (`kalamu_core::address::on_this_network`, which takes any doubt for the internet), and only where the
  answer can tell that a model changed. Before a job Kalamu still asks, since the job needs the server.
- **A log line is never handed a document's words or title.** A test reads every log line in the
  code. The diagnostics file cuts them out of the lines earlier versions wrote.
- **What is deleted leaves the search with it.** A job deleted with `kalamu-cli` leaves the index at
  once, as in the app. The vectors made of a picture or a recording itself, which no job holds,
  leave with its document or its project; those earlier versions left go when the index is next
  opened (`Search::forget_deleted_documents`).

### The command line

- **`kalamu-cli` keeps the computer awake by itself**, by the app's own code, which moved to
  `kalamu-shell` (`awake/`). On Linux the inhibitor is a process that Ctrl+C in the terminal would
  end too, before the pages in progress are in: it now has a process group of its own.
- **A job the open app runs is paused and cancelled from a terminal**, as its page does it. With the
  app closed there is still nothing for a second command to reach: a job runs in the `kalamu-cli`
  that follows it, which holds the data folder.
- **A copy of a job's results never takes a file's place unasked.** The app asks. The command line
  refuses, names the files and wants `--replace`, so a script that exports again into the same
  folder has to add it: silence was what lost the file. One that the job read is never replaced.
- **A file name that is not UTF-8 is refused by name.** The job database keeps names as text, and one
  kept altered would point to no file.
- **What a handed command changes is told to the window**, the lists of jobs and projects as the
  settings were.
- **The logs' place is worked out from the data folder** in one function that both shells call. The
  command line read the logs of the folder the data had left.

### The first launch, and what users reported

- **Kalamu opens on its welcome again.** The list of keys counted the engines on this computer as
  keys saved, so since 1.10.0 a first launch opened on New job, where nothing could run. An engine
  here is now told from a key (`KeyStatus.local`). The browser tests had passed all along: their
  sample data answered as the interface expected, not as the app did. It now answers as the app
  does, and the driven app opens with nothing set up.
- **A server that starts only when it is asked is waited for**, up to three minutes
  ([#606](https://github.com/fmadore/Kalamu/issues/606)). One that answers that it is not ready is
  asked again, then said to be there but not ready, no longer absent. When Settings opens, each
  saved server still has ten seconds: nobody asked for it.
- ***Compare with another model* opens on a model the job has not used**
  ([#607](https://github.com/fmadore/Kalamu/issues/607)): one that can run now, else one that a key
  or a download would let run. Whether a choice only asks again what the job has asked is the
  engine's to say (`CompareEstimate::same_setup`), before a price is shown.
- **A format left out for want of the text's place is said**
  ([#607](https://github.com/fmadore/Kalamu/issues/607)), for each model, before the job starts and
  once it has written its files (`Engine::unplaced`), with the workflow that gives it. Setting a
  model's text on the places Tesseract found, which the report also asks for, would be a feature.
- **An accent a model writes apart from its letter is joined to it** before its answer is stored
  ([#607](https://github.com/fmadore/Kalamu/issues/607)): a search, a count of words or a table took
  *ró* written both ways for two spellings. Only a letter that can take one of its marks is
  rewritten. Unicode's composed form would also put Hebrew's points and Arabic's vowels in another
  order, and write some characters as others. Answers kept already stay as they are, since
  corrections and frozen copies rest on them, and nothing is paid for again. A document's own text
  is never rewritten, so a comparison, the error rates, a choice and a quotation now take the two
  ways as one: a quotation written the other way was left out as found nowhere.

### Files from elsewhere

- **A project file is read as a file from elsewhere**, whoever sent it. Its database is held to the
  one the release that saved it makes, every record in it is read as the store reads its own, and
  the paths, names and addresses it gives are settled for this computer before anything is put in
  the store ([what opening settles](../formats.md#what-opening-settles), `SECURITY.md`). Saving ends
  with the same reading, so a file Kalamu saved is one it opens: the databases of every release
  from 1.0.0 are saved and opened in the tests.
- **What was opened before is not trusted either** where it is used: a name in a record is never a
  path, a frozen text is written only under its own fingerprint, a folder is not taken for a
  document, and only a video's address is opened as one.

### Spending

- **Nothing to pay is said in words wherever work is priced** (`nothingToPay`): proposed merges, a
  workflow's steps, the rest of a sample and the page before said *about $0.000* for a model on this
  computer.
- **A job in economy mode keeps to its ceiling**: recorded with
  [the rest of spending](2026-11-28-spending.md).
- **A batch is sent again only where none can exist**: after a refusal for the rate, a connection
  never made, or an upload cut short. The request for the batch itself, left without an answer, may
  have made it, and a second would pay twice. A connection lost pauses the job, as it does for any
  call: the pages of a batch failed instead.
- **A batch nobody will read is stopped at its provider.** One given up on was left there, billed
  and never collected; so was one whose job was deleted while it was on its way, of which Kalamu
  kept no record at all. A deleted job's batch now keeps its record apart, where only files still to
  delete were kept, until the provider has stopped it, at the next launch if it does not answer now.
- **What a provider bills is counted even when none of it can be kept**
  (`ProviderError::Unusable`): an answer with no text, a text a server of the researcher's own read
  in part, a video longer than one answer. It is not asked again at once, since it would most often
  come back the same and be billed again.
- **An answer the provider says is finished is kept whatever becomes of the connection after it.**
  Mistral's chat is now streamed as the other clouds' are, so that a long analysis is not stopped
  at the quarter of an hour an answer sent whole may take. This follows Mistral's API description
  and was not tried with its real service.
- **A server's error passes whatever its number**: every code from 500 up is tried again but 501 and
  505, which say that the service will never do what it is asked. Only the codes known by name were,
  so one of Cloudflare's own, met once while a batch was waited for, gave the batch up.

## Consequences

- No new column. Two stored records gain optional fields (`SourceFile::read_as` and
  `origin_path`, `BatchRecord::estimate_usd`), read as absent in what was written before. The
  release adds its database to the fixtures CI migrates.
- A copy made for a job by 2.2.0 keeps the name it was given: resuming that job sends it as before.
  A new job makes a new copy.
- The estimate of a Word document added before 2.3.0 does not count its notes.
- Each fix has a test. None has been tried by hand on a real Windows PC or a real Mac, nor with a
  provider's real service.
