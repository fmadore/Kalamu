# 2026-12-02 · The page before: records read with the last entry of the page before, what is written told apart from what is inferred

## Context

A register or a directory does not stop at the page's edge. An entry begun at the foot of a page
ends at the head of the next, and a clerk writes "the 14th of the said month" because the month
stands a few entries earlier, often on the page before. Records
([#171](https://github.com/fmadore/Kalamu/issues/171),
[first increment](2026-11-15-records-regions-batch-files.md)) read each page on its own, by
design: the two ready-made examples keep what is written, carry nothing down from a heading, and
give an entry cut by the page's end as the part on that page. The second increment's first item,
*entries that run over a page*, waits on the neighbouring pages' context of
[#54](https://github.com/fmadore/Kalamu/issues/54); the roadmap's fourth research workflow names
both ("the 14th of the said month" read with the page before it, what is written told apart from
what is inferred).

What the code held on 2 December:

- **Pieces are independent.** A source is planned into pieces, each piece × set-up recorded
  before anything is sent and keyed by its content, its place, the set-up (prompt, fields,
  options) and the job's languages (`CacheKey::compute`); the run sends them from one pool of
  calls across the job, a few at a time (`run.rs`, `run/opened.rs`). A resumed job skips a piece
  finished under the same key; an answer found under the key is taken from the cache.
- **A step that depends on others' answers** exists once: a table of contents' second step,
  whose key is made from its pages' keys once they are read (`CacheKey::merge`,
  `Engine::second_step`).
- **A check an answer must pass** (`AnswerCheck`, [19 November](2026-11-19-interview-analysis-design.md)):
  it may ask for its own fields, add a passage to the request and record what the request
  carried; the answer is kept as it gives it back. Quotations found word for word in the text
  are its model: what is shown as written must be found where it is said to be.
- **Set-up options enter the key only when set** (`SetupOptions` skips what is empty), so an
  option added later leaves every earlier key as it was; the question and themes of an interview
  analysis came in that way.
- **Economy mode** sends at once, at the usual price, the work whose answers are checked as they
  come in (`batched::at_once`), and the estimate says why.

Of the reference projects, `iwac-ai-pipelines` and `zmo-ai-pipelines` read every page alone and
hold nothing to port. `Live-translation` gives Whisper the text heard just before as its prompt,
cut to a bounded tail: the pattern taken here, a bounded piece of what came before sent as
context and never as the thing to read.

## Decision

### One choice, for records, off by default

*Read each page with the page before*, a box in New job's reading options, offered only when
every set-up's analysis is records. Ticked, every set-up of the job carries `page_before` in its
options; the engine keeps it only for a records analysis and drops it for any other, so it
changes no other job. Nothing else on the default path moves: a job without it sends the same
requests, byte for byte, and finds the same cache entries (a test holds both).

### What a page carries: the last entry of the page before, as Kalamu read it

Each page after the first is sent with **the last entry the model read on the page before**: its
columns as written, and for a cell the reading had completed, that value marked as Kalamu's
inference with its words. Not the page before's image, nor all its rows:

- **Cost.** A page's image is some 1,000 to 1,500 tokens, and sending it would nearly double a
  records job. One entry is a few dozen tokens; with the instructions that frame it, about 300
  input tokens a page and some 60 more written for the values completed. The estimate prices them
  (`PAGE_BEFORE_INPUT_TOKENS`, `PAGE_BEFORE_OUTPUT_TOKENS` in `core::records::context`) and New
  job says what they add to the job before Start.
- **It is what both questions need.** An entry cut by the page break continues the page before's
  last entry; a date or a place left incomplete is completed from the entries just before, and
  the last entry carries forward what it was itself completed with, so "the said month" reaches
  across several pages without sending them.
- **It changes rarely**, so a page's key depends on little (below).

The model's answer is the context, never the researcher's corrections: the context is fixed when
the page is read, and a correction made later does not read the next page again. The entry is sent
inside `<page_before>` tags, introduced as context to read and never as instructions to follow,
and the request asks for this page's entries only, never the page before's again.

The first page of a document is sent saying there is no page before. A document is the boundary:
context never crosses from one file to the next, nor from one document of images to another,
whose pages follow the order the researcher gave. A page whose page before is not in the job (a
sample spread through the document) or could not be read is sent saying so, read alone, and its
result records why (below).

### The cache key: what was sent, and nothing else

- `page_before: true` is in the set-up's options, and so in every key of such a set-up; an option
  left off is not written, and every other key is unchanged.
- Each page adds one fix to its key: `page_before:first`, `page_before:read:<sha256>` of the
  entry exactly as sent, or `page_before:none:<why>` (not in the job, not read, cut off, no
  entries). Not the page before's number, its key or its whole answer: a page before read again
  that gives the same last entry leaves this page's key, and its cached answer, as they were.
- **What can read a document again.** Within a job, nothing: a page finished under its key is
  skipped on resume, and its page after finds the same context. A page is read again only when
  its own content changes (an image replaced in a document of images) or when it failed and is
  read again; its page after is then read again only if the last entry now reads differently, and
  so on, the chain stopping at the first page whose last entry is unchanged. In the worst case
  that is every page after it, one call each at the price shown per page; the guide says so. A
  page read alone because its page before had failed is read again once that page is read: one
  more call, so that it has its context.

### Order: one page after another within a document

A page cannot be sent before the one it follows has answered. The pages of one document and
set-up are sent in order, one call at a time (`Unit::Chain`); other documents and other set-ups
go on beside it from the same pool, up to the usual limit. A folder of registers keeps every call
busy; one long register is read at one call at a time, which the box's hint says.

- **Several pages per call** does not apply: it is for text extraction alone.
- **Economy mode** sends such a set-up at once, at the usual price (`AtOnce::PageBefore`), as it
  does a cited analysis: a batch holds requests made before any answer, and a page's request
  needs the answer before it. The estimate prices it so and says why.
- **A second pass** (every page read alone, then the pages flagged as continued read again with
  their page before) was set aside: it pays twice for every flagged page and still needs the
  order for the pass that completes values. Ordered reading costs no more calls than today, only
  time.
- **The spending ceiling** is checked before every page of the chain, as before every call.

### Resume after a stop

The chain reads its context from the store, never from memory: a page's page before is the piece
before it in the plan, its answer the result stored under that piece's key. On a stop the pages
not yet answered stay pending; the next run walks the chain, recomputes each key from the stored
answer before it, skips every page finished under that key, and sends from the first that is not.
Nothing answered is sent again, nothing is lost (a test stops a register mid-run and resumes it).
A page that fails is recorded failed and the chain goes on: the page after is read with the page
before marked as not read.

### What is written, what is inferred, and the evidence

- **The rows stay what is written.** Every cell is the page's own reading, as the first increment
  keeps it; nothing completed is ever put in its place.
- **A value completed sits beside its cell** (`FieldAnswer.inferred`): the value, where its words
  are (`page_before` or `this_page`) and the words themselves. Only text columns are completed (a
  date, a place, a name); choices and lists are not.
- **Evidence or nothing.** The words must be found, case, spacing and the form of accents set
  aside, in the entry sent from the page before, or in another cell of this page's rows. A
  completion whose words are found in neither is left out and counted, as quotations are; the
  page's result says how many. A page's image cannot be searched, so words seen on the page and
  not read into a row (a heading above the entries) cannot back an inference yet.
- **Continued entries are marked, not joined** (`PageContext.continues`, on the page's rows):
  the model says whether the first entry on the page is the rest of the page before's last; that
  is kept only when the page before was read. The first row stays a row of its page, marked, and
  the export says which page it continues.
- **What the page was read with** is kept with the page's rows (`PageContext.before`: first page,
  read, no entries, not in the job, not read, cut off), so missing context stays explicit in the
  review and the provenance.
- **All of it is the model's answer**, immutable and cached as any answer. The researcher's
  changes go in the correction layer like any other row edit: a completed value removed
  (`RowEdit::DropInferred`), a row marked or unmarked as continued (`RowEdit::Continues`). A cell
  typed anew keeps its completed value beside it, which the researcher removes if it no longer
  holds.

### Review and exports

- **Review.** Above a page's rows, one line says what the page was read with; the first row of
  a continued entry says which page it continues, with a button to say it does not; a completed
  value shows under its cell as *Inferred*, its words and where they are, with a button to remove
  it.
- **Table (`.csv`, `.xlsx`)**, for a set-up read with the page before only: after the columns, a
  `<column> (inferred)` column for each text column, `inferred_from` (each value's column, page and
  words) and `continues` (the page it continues). Every other table is unchanged.
- **JSON** rows gain `inferred` and `continues` where there are any; the parts' answers carry the
  same fields. `provenance.json` records the option among the set-up's and what each page was
  read with among its request's settings.

### Older builds

`FieldAnswer`'s two new fields and `SetupOptions.page_before` are left out when empty and
unknown fields are skipped, so an older build reads a result, a prompt or a pipeline written with
them and shows the rows without the inferences. No migration.

## Consequences

- A records job read with the page before is slower on one long document (one call at a time)
  and costs about 300 tokens more a page; one without the choice is as it was.
- The second step of a table of contents is no longer the only answer whose key depends on
  another's: the chain is the second, and its keys are made at run time.
- A project kept on this computer gains no new path: the chain is a job's pieces, refused or
  allowed with the job when it is made and started.

## Left for later

- **Joining** a continued entry into one row in the exports, both pages cited; the regions of a
  row over two pages (#171's third item, with #84).
- **The page after**, and the page images of a bounded window rather than an entry, for readings
  the page before's text cannot help (#54's first increment as the issue states it).
- **The researcher's corrected rows as context**, once a page is reviewed ("previously approved
  metadata", #54), with its own key.
- **Inferences from a heading** or from entries earlier than the last: a page-level field, which
  records still refuse, and words on the page that are in no row.
- **Normalised values** (a date as `1897-03-14`), unknown dates, ranges and ambiguous readings as
  their own kinds, and the export profile column for them (#55's part, carried by #54).
- **Evaluation**: contextual gains, hallucinated details and propagated errors measured on a
  register read both ways.
- **Economy mode** for such set-ups (a batch per position in the documents, or a second pass),
  and the page before for other tasks (an extraction whose sentence runs over the page).
- **Dossier boundaries** within one document (a new register bound into the same volume): the
  file is the only boundary for now.

## Untried

No real model has read a register with the page before; the requests are tested against recorded
answers only. Nothing was tried on a Mac.
