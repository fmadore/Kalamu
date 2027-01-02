---
title: Output formats
lede: Every file Kalamu writes, field by field, for those who read them with a program of their own.
description: "Every file Kalamu writes, field by field: text, Word, CSV and Excel, JSON, subtitles, searchable PDF, ALTO, PAGE and TEI XML, REFI-QDA and provenance.json."
---

Every result is written from the job database, with the user's corrections applied, into the
formats chosen for the job. Each source also gets a `provenance.json`. In comparison mode, file
names carry the set-up's label: `letter.gemini-4-hydrogen.txt`. Two sources that would share a
name in one folder (`scan.pdf` and `scan.tif`, or two `scan.pdf` sent to one folder) keep apart:
the later ones in the job are numbered, `scan (2).txt`, regardless of case. A numbered name is
kept too: a later `scan (2).pdf` in the same folder becomes `scan (2) (2).txt`. So is the name of
every file beside a result: `scan.provenance.pdf` after `scan.pdf` is numbered, as its `.json` would
take the place of the first's record. A name another job still kept writes, or that a file of the
researcher's own has, is left to it: the job's files take the set-up's label, then a number
(`letter.gemini-4-hydrogen (2).txt`). A file that the `provenance.json` beside it lists (`files`),
and that has not changed since, is the job's; any other is the researcher's.

Images read as the pages of one document ([#52](https://github.com/fmadore/Kalamu/issues/52))
give one result, as a PDF does: one `.txt`, `.md`, `.docx`, `.json`, `.xlsx` and `.csv`, its pages
numbered in the document's order (`--- Page 3 ---`), named after the document and written in the
folder of its first page (`Box 3.txt`, `Box 3.provenance.json`). The images themselves are never
copied, moved or changed.

A page given a label in New job (#52: `f. 12v`, `p. iii`, `plate 4`) is named by it where a
person reads a page's name: its marker in the text, Markdown and Word files (`--- f. 12v ---`,
`## f. 12v`), a file of several pages adding its page (`Letter (2)`) and a split spread its half
(`f. 12v (left)`). Where a program reads the page, its number stays and the label goes beside
it: a `page_label` column after `page` in the CSV and the workbook, and a `page_label` beside
`label` in the JSON, both only when a page has one; ALTO's `PRINTED_IMG_NR`; a `MetadataItem`
in PAGE XML. Ids, file names and `#page=` fragments never take a label. A label is written as
typed (its spaces and control characters made single spaces, 80 characters at most) and escaped
by each format, never stripped. A page fetched from a library is named by the library's label
only once the researcher takes it in New job (`provenance.json` records the library's as its
`origin`'s `label`), so a volume whose pages the library labels alike (`NP`) keeps its numbers.

A page or segment that could not be read after its retries does not keep the rest from disk: it
stands as `[Not read: reason]` in the text formats and the CSV, with a `failed` reason in JSON,
and `provenance.json` lists it under `failed`. Retrying it writes the files again.

In the CSV files a cell that begins with `=`, `+`, `-`, `@`, a tab or a carriage return, and is
not a plain number, is written with an apostrophe before it (`'- Oui`), so a spreadsheet shows
it as text instead of computing it as a formula. The JSON beside it keeps the text exactly. A
table written through an export profile is the exception: its cells are written as they are,
since another tool's import would take the apostrophe as part of the value
([decision](decisions/2026-11-10-fourth-round.md)).

Every table written as CSV is also offered as an Excel workbook (`.xlsx`) with the same
headings, rows and cells, for a spreadsheet: it opens by double-click whatever language the
spreadsheet is set to, where a CSV's commas may all land in one column. It has one sheet named
`Table`, the heading row in bold and frozen, columns as wide as their longest line (8 to 60
characters) and long text wrapped. Every cell is text exactly as written, so nothing is guarded
with an apostrophe and nothing is read as a number, a date or a formula; Excel is told not to
flag numbers held as text. A cell longer than the 32,767 characters a workbook's cell holds is
cut and ends with a note saying so; the CSV and JSON keep the whole text. The workbook's dates
are fixed, so the same table gives the same file
([decision](decisions/2026-11-20-xlsx-tables-corrected-per-row.md)). The workbooks written beside
a JSON export (descriptions, export profiles, the review manifest, the selection manifest, the
dictionary, a table of contents' items) are named as their CSV, with `.xlsx`.

## Text, Markdown and Word

- **`.txt`**: the text, with `--- Page N ---` before each page when there is more than one (as
  in zmo-ai-pipelines), or `--- <label> ---` for a page the researcher labelled. Transcriptions are written as `[hh:mm:ss] Speaker: text` turns when the
  model gave timestamps and speakers.
- **`.md`**: a heading with the file name and the model, then `## Page N` per page.
- **`.docx`**: the same structure as Markdown; line breaks inside paragraphs are kept, since
  diplomatic transcriptions rely on them. A paragraph mostly in Arabic, Hebrew or another script read
  right to left is marked so, and the runs in it.
- **A page's table**, when the model wrote it in HTML (Mistral OCR, LightOnOCR-3 and Soma-1X Lite do), is
  a table in Word: headings in bold, cells over several columns or rows as they were given, the caption
  above. In `.txt` each row is a line, a tab between two cells: a cell over several columns leaves the
  others empty, one over several rows leaves its place empty below it, and a line break in a cell becomes
  a space. `.md` and `.json` keep the HTML. What is not surely a table (another inside it, words that
  stand in no cell, more than 63 columns) is written as it stands in the text
  ([decision](decisions/2026-12-25-tables-a-model-writes-in-html.md)).

## Searchable PDF (`.searchable.pdf`)

The original PDF, unchanged, with an invisible text layer so it can be searched and its text
copied. Only models that report where text sits on the page can feed it: Tesseract, which
places every line and word, and Mistral OCR and LightOnOCR-3, whose block boxes are kept with
each page; and **Correct existing text** jobs derived from a placed extraction, whose corrected
text is laid back onto the extraction's frozen boxes ([#262](https://github.com/fmadore/Kalamu/issues/262)).
Text is set invisibly (render mode 3) in a glyph-less Unicode font, so any script stays
searchable: each of Tesseract's lines over its own box, and each of Mistral's or LightOnOCR's blocks spread
over the lines that fit its box; every line is stretched to its box's width. Arabic and Hebrew are set in
the order they are seen, as PDF readers expect. The PDF must be the one that was read: a file changed since
is refused, but for what a program added at its end, which is left out. A corrected page
keeps its words' places where the engine placed each word (see ALTO below); otherwise it is set
as one block over the page. Only PDF sources get one, not images, a document of images included; it is written as `<name>.searchable.pdf`,
never replacing the source. New job says before a job whether it will have one: the format is
offered, and the task's diagram draws ALTO XML and the searchable PDF as a second result, only when a
chosen model reports where text sits; under any other model, the diagram notes that it gives text only.

## ALTO XML (`.alto.xml`)

[ALTO](https://www.loc.gov/standards/alto/) version 4, as digital libraries, eScriptorium and
Transkribus read it: one file per document, a `Page` per page, then `TextBlock`, `TextLine` and
`String` for each word, with `SP` between words. Positions are in pixels (`MeasurementUnit`
`pixel`): those of the image for an image source, those of the page as it was drawn for a PDF
(as Tesseract reads it: at 300 dpi, or less for a page whose longest side would pass 7,000
pixels, the resolution its result records; a result that records none, read by 1.7.0 or
earlier, is measured at 300), the page's own `WIDTH` and `HEIGHT` given; for a document of images,
each page measured in its own image, the file named after the document. A word carries the engine's
confidence (`WC`, 0 to 1) where it gave one. `Description` names the source file, the date,
Kalamu's version and, in `processingStepSettings`, the provider and model, the resolution PDF
pages are measured at (naming the pages drawn at less than 300 dpi), and says when positions
are estimated. A page split into halves is put back together on the whole page. A page the
researcher labelled gives its label as `PRINTED_IMG_NR`, ALTO's place for the number printed on
a page; its `ID` (`page_N`) and `PHYSICAL_IMG_NR` stay its place in the document.

Offered from models that report where text sits, and from **Correct existing text** jobs
derived from a placed extraction ([#262](https://github.com/fmadore/Kalamu/issues/262)). Tesseract places every word. Mistral
OCR and LightOnOCR-3 place blocks only: a paragraph the model wrote on one line is wrapped into
as many lines as its block holds on the page (taking characters about half as wide as they are
tall, and lines 1.2 times their height apart), a line the model broke itself is kept, the lines
share the block's height and their words each line's width by their length, from the right edge
where the text reads right to left, as the review draws
them; the file says these positions are estimated. On a photograph turned before it was read,
these lines run as its text does. A corrected page (whether edited in the review
or produced by a **Correct existing text** job over a placed extraction) keeps its
words' places, as iwac-ai-pipelines' ALTO correction does: line by line first when line counts
match, then word by word, a word kept or changed staying in its box, words added sharing the
box before them, words removed leaving theirs; the engine's confidence is kept only for words
left as it read them. For a block-placed extraction, block boxes are kept when paragraphs still
match; a page rewritten past what its boxes can hold falls back to one whole-page estimated
block.

## PAGE XML (`.pNNNN.page.xml`)

[PAGE](https://github.com/PRImA-Research-Lab/PAGE-XML) content, the 2019-07-15 schema, as
Transkribus, eScriptorium and Aletheia read it: one file per page, `<name>.p0001.page.xml`,
`<name>.p0002.page.xml` and on (four digits at least), beside the ALTO file and from the same
places. Offered when ALTO is, and the same pages are written: every page of a PDF, one read
without text and one that failed included (an empty `Page`, the failure in `Comments`), and
each page of images that has regions.

`Page` gives `imageWidth` and `imageHeight` in the pixels ALTO measures in and, for a PDF
page, the resolution it was drawn at (`imageXResolution`, `imageYResolution`, in PPI).
`imageFilename` is the image file's name; a PDF page has no image file, so it names
`<file>.pdf#page=N`. A page the researcher labelled gives its label in the page's `Metadata`, as
`<MetadataItem type="other" name="page label" value="f. 12v"/>`: the schema has no attribute
for a page's own name. `ReadingOrder` lists the regions in the engine's order. Each block is a
`TextRegion`, its lines `TextLine`, and its words `Word` only where the engine placed each word
(Tesseract); `Coords` are rectangles as four points, in whole pixels kept within the page.
`TextEquiv/Unicode` holds the corrected text at every level, a corrected page keeping its words'
places as in ALTO; a word carries the engine's confidence (`conf`, 0 to 1) where it gave one.
No baselines and no region types are written, the engines giving none.

A block Mistral OCR or LightOnOCR-3 placed whole gets the lines ALTO estimates, each saying its
position is estimated, and no words: a word's place would be a guess within a guess. ALTO
writes those estimated words; this is the one difference between the two.

`Metadata` names Kalamu's version, the provider and model, and in `Comments` the resolution,
whether lines are estimated and whether the text was corrected. `Created` is when the page was
read and `LastChange` when it was last corrected, never when the file was written, so writing
the files again gives the same bytes.

### The researcher's regions in the searchable PDF, ALTO and PAGE XML

These three write the corrected view of where the text sits: the model's regions with the
boxes the researcher gave them in the review, and the regions the researcher drew that have
text. A file with none of either is byte for byte what it was.

- **Whose box.** A box the researcher gave a block, line or word of this set-up's reading
  takes the model's place. A box given to a reading no set-up shows any more is written as a
  region of the researcher's own; one given to another set-up's reading is left out, as in
  `provenance.json`, which lists the same regions.
- **Widened, never scaled.** A block moved while its lines were not keeps the lines where the
  model measured them and is widened just enough to hold them; a line or word moved outside
  what holds it widens that line, then that block. Each says which it is: the researcher's
  box, theirs widened, or the model's widened.
- **A corrected page.** The boxes are laid first, then the corrected words on them: a word
  given a box passes it to the word or words that replace it. Where the corrected text cannot
  be laid back on the model's words, the page is one block as before, and the researcher's
  boxes are written as regions of their own, without text.
- **A region the researcher drew** follows the model's on its page, in the order drawn. With
  text it is a block whose lines are estimated within its box and say so; a split spread's
  half is put back on the whole page. Without text, PAGE XML writes a `TextRegion` with its
  `Coords` alone, and ALTO and the searchable PDF leave it out.
- **ALTO** adds a second `Processing` step, `processing_2` (`contentModification`, dated by
  the last box), and every `TextBlock`, `TextLine` and `String` whose box is or involves the
  researcher's refers to it with `PROCESSINGREFS`. The researcher's own blocks have the id
  `researcher_<id>`.
- **PAGE XML** says it in each element's `comments`, where an estimated position is already
  said, naming the region's id as `provenance.json` lists it; in a
  `MetadataItem type="processingStep"`; and in `LastChange`, which counts the last box. The
  researcher's own regions have the id `researcher_<id>` and come last in `ReadingOrder`.
  `custom` is not used for this, since Transkribus reads tags there.
- **The searchable PDF** places its text by the corrected boxes and sets a drawn region's
  text invisibly over its box, so a marginal note is found by a search. A PDF does not say
  whose a box is.

Both XML formats were checked by hand against the official schemas (ALTO 4.4, PAGE
2019-07-15); no test does it. Not yet in the files: the reading's own identifier, which
`provenance.json` gives for each region.

### Importing PAGE XML and ALTO XML

Kalamu also imports existing PAGE XML (2013 and 2019 schemas, e.g. Kraken / eScriptorium and
Transkribus) and ALTO XML (v2–v4, e.g. Gallica, e-rara, Chronicling America) completely offline as
placed extractions ([#699](https://github.com/fmadore/Kalamu/issues/699)):

- **Coordinates and reading order**: region, line and word coordinates are normalised to fractions
  of each page's declared width and height. `<ReadingOrder>` / `custom` reading order, per-word
  confidences, printed page labels (`PRINTED_IMG_NR`, `MetadataItem name="page label"`), creator
  and software metadata, and right-to-left script direction are preserved.
- **Documented format loss**: non-rectangular polygons are simplified to axis-aligned bounding
  boxes (`polygons_simplified`), curved baselines are omitted (`baselines_omitted`), lines without
  word-level elements get proportionally spaced words along the line's box (`words_estimated`),
  block-only text is kept at block level (`region_only_text`), and non-pixel ALTO measurement units
  (`mm10`, `inch1200`) are normalised to page fractions (`non_pixel_units`). Each is reported before
  import and recorded in `provenance.json`.
- **Unpaired and paired exports**: the original imported text and geometry stay immutable;
  corrections live in the separate correction layer. ALTO XML and PAGE XML exports work even without
  a paired scan, using each page's stored pixel dimensions and `imageFilename`. Pairing a PDF or
  page images (on import or later) enables region overlays over the scan, drawing or adjusting
  boxes, and searchable PDF export (for paired PDFs). Page-count and proportion mismatches warn
  rather than distort coordinates.

## TEI XML (`.tei.xml`)

TEI P5, for a text extraction, a transcription, a correction or a translation, written by rule
from the text as corrected: no model is called and nothing is guessed.

- **Header**: the title and the source's description (without a fieldwork description's parts),
  the provider and model under `respStmt`, the encoding's rules under `editorialDecl`, the
  languages when known, and under `revisionDesc` what was corrected and reviewed.
- **Pages**: `<pb/>` at each page, `<p>` at each blank line, `<lb/>` at each line's end, and each
  page's image named in `<facsimile>`. Where the engine placed every line and the text still reads
  line for line, each line is a `<zone>` its `<lb/>` points to.
- **Speech**: a transcript with times has a `<u>` for each turn, its speaker in `<particDesc>`
  and its start and end on a `<timeline>`.
- **Marks**: `[illegible]` and `[inaudible …]` are `<gap>`, `[word?]` is `<unclear>`, emphasis is
  `<hi>`. Any other bracket is the text's.
- **Tables**: one that a model wrote in HTML is a `<table>` with its number of `rows` and `cols`, its
  caption as `<head>`, and a `<cell>` for each cell, its `cols` and `rows` when it covers several and
  `role="label"` when it is a heading.

## Analyses

Written as `<name>.analysis.txt` (and `.md`, `.docx`, `.json`, `.xlsx`, `.csv`) beside the
source, so an analysis of `interview.txt` never replaces it. The researcher's corrected answers
replace the model's where there are any.

- **Text formats** set out each field under its name: prose fields as a paragraph after their
  label, the others on one line (`Places: Bamako; Ségou`), and a field's reason on the next line
  (`Reason: …`).
- **JSON** adds to the part a `fields` object with each answer under its field's key (text for
  prose and single choices, an array for lists and several choices) and, when any field asked
  for one, a `reasons` object with the reasons by key. `provenance.json` records the fields
  asked for (`prompt.schema`).
- **CSV** has one row per document: `file`, then one column per field named as the researcher
  named it, a `<field> (reason)` column after each field that asks for a reason, then
  `corrected` and `reviewed`. List items are joined with semicolons.

### An analysis that quotes its text

An analysis whose fields include entries that quote the text (the interviews', *Does it speak of my
question?*, *Evidence for a literature review*, or any field answered with supporting passages) keeps,
for each quotation, where Kalamu found it in the text it read. Only quotations found word for word are
written as the text's; the researcher's corrections are applied. That a passage was found says that its
words are in the text, never that they support the answer: `review_status` says whether the researcher
said so.

- **Markdown** is a memo: each field under a `##` heading; an entry with several fields has
  its first as a `###` heading and the others below, or, for an answer with supporting passages, the
  answer as a paragraph and the others as `**Label:** value`; then its quotations as block quotes that
  end with `> — Speaker, [hh:mm:ss]` (the turn's speaker and the time the turn starts, when the
  text has them), or `> — page 3` for a passage of a text read from pages. An entry the researcher
  confirmed ends with *Confirmed by the researcher.*, and one with no quotation left with *No quotation
  of the text supports this entry.* A field from which quotations or answers were left out ends with a
  line in italics saying how many, and which answers. Text and Word write each quotation on a line,
  `"…" (Speaker, hh:mm:ss)`. A
  quotation the researcher added from the text ends with ` · added by the researcher` in the
  memo, and `, added by the researcher` in the brackets of text and Word.
- **JSON** gives such a field as `{ "entries": [{ "id", "answers": [{ "key", "value" }], "evidence":
  [{ "anchor": { "part", "start", "end" }, "quote", "turn", "speaker", "start_ms", "end_ms",
  "page" }] }], "left_out", "dropped", "unsupported", "numbered" }`, `page` (the piece, as `{ "kind":
  "page", "number" }`) only for a passage of a text read from pages. `start` and `end` count characters
  (Unicode scalar values, not bytes or UTF-16 units) in the text read, whose identifier and SHA-256 are
  in a top-level `"snapshot": { "id", "sha256" }`, written only for these analyses; `part` is the piece
  of that text, from 0; `turn` counts from 1, and `end_turn` is there for a passage that runs over
  several; `quote` is the text's own characters, never the model's copy. `"unsure": true` marks a passage
  whose words stand in several places, the model not having said which.
  `id` numbers a field's entries from 1, and an entry keeps its number whatever is corrected; `numbered`
  is the last one given. An entry has `"confirmed": true` once the researcher confirmed it, `"added":
  true` when they wrote it, and `rejected`, the words the model also gave as the text's and that are not
  in it. `left_out` counts the quotations a model gave that were found nowhere, `dropped` the entries
  left with none, which are listed in `unsupported` (`id`, `answers`, `rejected`). A quotation the
  researcher added from the text has `"added": true`; the model's have no `added`. Beside `parts`,
  `quotations` and `exceptions` hold the rows of the two tables below, each an object by their headings,
  the empty cells left out.
- **CSV**: the analysis's own file keeps one row per document, the field's column holding its
  entries' names joined with semicolons. An entry that is quotations alone (a screened document's
  passages) is named there by its quotations, each between quotation marks. Two tables stand beside it.
  Cells that a spreadsheet would read as a formula are guarded, as in every CSV Kalamu writes. The
  workbook does the same, as `<name>.analysis.xlsx` with `<name>.analysis.quotations.xlsx` and
  `<name>.analysis.exceptions.xlsx` beside it.

`<name>.analysis.quotations.csv` has one row per answer and passage:

| Column | What it holds |
| --- | --- |
| `file`, `field`, `entry` | The document, the question, and the answer: the entry's first field |
| `speaker`, `start`, `end` | Who said it, and when (`hh:mm:ss`), for a transcript that says so |
| `quotation`, `turn`, `page` | The passage as the text has it, its turn or paragraph (`4-5` when it runs over two), and its page for a text read from pages |
| `added_by` | `model`, or `researcher` for a quotation they added from the text |
| `details` | What else the entry says, `Label: value` joined with ` · ` |
| `answer_by`, `model_answer` | Whose answer it is: `model`, `corrected` or `researcher`; for a corrected one, what the model had written in the fields changed, a dash where it had written nothing |
| `review_status` | `confirmed` when the researcher confirmed or wrote the answer, `reviewed` when they marked the document as reviewed, `not_reviewed` otherwise |
| `place_unsure` | `true` when the words stand in several places and the model did not say which |
| `text_changed` | `true` when the text has been corrected there since the analysis read it |
| `citation_key` | The document's citation key in its projects, when it has one |
| `model`, `read_at` | The model, and when it answered (UTC) |
| `answer_id`, `passage_id` | Identifiers that stay the same from one export to the next, whatever is corrected in the answer: twelve characters, the same for the same reading of the same text |
| `text_sha256` | The text read |

`<name>.analysis.exceptions.csv` lists what the first table cannot show, so that nothing asked is
missing from both: `file`, `field`, `entry`, `problem`, `quoted` (the words the model gave as the
text's, each between quotation marks), `where` (what was not read), then `details`, `answer_by`,
`model_answer`, `review_status`, `citation_key`, `model`, `read_at`, `answer_id` and `text_sha256` as
above. `problem` is one of:

- `not_in_text`: an answer left out, none of its quotations being in the text;
- `no_passage`: an answer left out, the model having quoted nothing for it;
- `some_not_in_text`: an answer kept, with other words the model gave that are not in the text;
- `none_left`: an answer kept with no passage: the researcher removed them all, put it back, or wrote
  it without one;
- `not_read`: a part of the text that could not be read, or a page the text itself lacks.

It is written only when it has a row; once nothing is left to list, one already there is written again
with its headings alone.

`provenance.json` adds `cited`: for each such field, the quotations checked, those left out and the
entries left out; `source.derived_from` names the text read.

**A long text read in parts** writes the answer that brought the parts together, and only it; a part
that could not be read stands after it as `[Not read: part 3 (turns 48–71, 01:02:10 to 01:20:00):
reason]` in text, Markdown and Word (for a document read from pages, `part 3 (pages 4–7)`; for a text
file with neither pages nor speakers, `part 3 (passages 48–71)`), and in JSON as a part whose piece is
`{ "kind": "turns", "number", "first", "last" }` with its `failed` reason. `provenance.json` then has
`merge`, the step that brought the parts together, whose `request` lists `turns_read` and, when a part
could not be read, `turns_not_read` (`"1-24, 23-49"`, turns counted from 1); `pieces` counts the parts
and that step. A text read whole has no `merge`.

### A REFI-QDA project (`.qdpx`)

From the job page of an analysis that quotes its text, *Export as a REFI-QDA project…* writes
one file for qualitative analysis software, as the REFI-QDA standard defines it (project schema
1.0, `urn:QDA-XML:project:1.0`): a zip holding `project.qde` and `sources/<GUID>.txt`, each
document's text as the analysis read it, in UTF-8 with `\n` line breaks. A document with no answer,
or whose file has changed since or can no longer be read, is not in it: Kalamu names it. **Export
project (.qdpx)…**, in a project's **Themes**, adds what is said of the documents (`Variables`,
`Cases`), the memos (`Notes`) and the collections and tags (`Sets`); a document that no analysis
answered is there with its text alone.

- `Project`: `name` (the job's), `origin` (`Kalamu <version>`), `creationDateTime`.
- `CodeBook`: one code named `Kalamu: <prompt's name>`, holding a code per field that quotes
  (its label), holding a code per entry (its first field); a code's `Description` is its
  entry's other fields, `label: value` a line. An entry that is quotations alone is coded with
  its field.
- `Sources`: a `TextSource` per document with an answer (`name`, the source's title or its
  file's name without the extension; `plainTextPath="internal://<GUID>.txt"`; a `Description`
  naming the file, the model and the prompt, and whether the researcher checked it), holding a
  `PlainTextSelection` per quotation of the corrected answers: `startPosition` and
  `endPosition` in Unicode code points of that file from 0, the end not counted; `name`, the quotation's
  first sixty characters or so; a `Description`, *Proposed by <model> in Kalamu; checked by the
  researcher* (or *not checked*) or *Added by the researcher in Kalamu*; one `Coding` naming
  its code.
- GUIDs are made from what they name, so the same analysis gives the same file.

### Records

An analysis whose fields are one repeating group (*One row per entry*) is read page by page,
and its files hold one row per entry, from the corrected rows.

- **CSV**: `file`, `page`, (`page_label`, when a page has one), `position` (the entry's place on its page, from 1), then one column
  per column of the group, named as the researcher named it, with a `<column> (reason)` after
  each that asks for a reason, then `corrected` (the row's own: true when the researcher
  typed into the row or added it), `reviewed` (the row's page's) and `not_read`. A page that
  failed or was cut off is one row with no position and `[Not read: reason]` under `not_read`,
  so its entries are never taken for none. Cells that begin with `=`, `+`, `-` or `@` are
  written as in the other tables.
- **JSON**: the usual envelope, its parts without `fields`, and a top-level `rows` list: for
  each entry `file`, `page`, `page_label` (when the page has one), `position`, a `fields` object with each cell under its column's
  key (text, or an array for a list and several choices), `corrected`, `reviewed` (as in the
  CSV) and, where any column gave one, `reasons`. A page not read has no rows; its part says
  `failed`.
- **Which rows are corrected.** A corrected page's rows are lined up with the model's rows by
  their cells, in order (the longest run of rows the same in both); a row outside that run was
  typed into or added, and is `corrected`. Two rows are the same when every column holds the
  same value, a missing cell counting as empty and reasons not counting. So a row removed above
  marks none below it, a cell typed back as the model wrote it leaves its row the model's, and
  a removed row leaves no row to mark. The workbook has the same columns as the CSV.
- **Read with the page before** ([#54](https://github.com/fmadore/Kalamu/issues/54), the set-up's option `page_before`). The CSV and the
  workbook add, before `corrected`, one `<column> (inferred)` column for each text column (the
  value inferred beside the cell, which keeps what is written), `inferred_from` (for each value
  inferred, `<column>: page <page>, “<words>”`, separated by semicolons) and `continues` (on a
  page's first row, the page whose last entry it continues; empty otherwise). The JSON rows add
  `inferred` (by column key: `value`, `from` as `page_before` or `this_page`, `page` and
  `words`) and `continues` (the page), only where there are any. A stored page's group answer
  keeps `context` (`before`: `first`, `read`, `no_entries`, `not_in_job`, `not_read` or
  `cut_off`; `continues`; `left_out`, the values inferred whose words were found nowhere), and
  each cell its `inferred`. A set-up read without it is written as before.
- **Entries joined** (`<name>.analysis.joined.csv` and `.joined.xlsx`, beside the table of every
  register read with the page before). One row per entry, an entry that runs over a page on one:
  `file`, `pages` and `positions` (each part's, separated by semicolons), the columns, their
  `(inferred)` columns, `inferred_from`, `corrected`, `reviewed` and `not_read`. A text cell is its
  parts in the pages' order with a space between them, a value the pages repeat written once; a
  list is its items, each once; two different choices are both given. A word cut by the break
  stays in two. Entries continue only where `continues` says so. The JSON has the same entries
  under `joined` when any was.
- **Text formats** (`.txt`, `.md`, `.docx`) are not yet made for rows: each page shows only
  its rows' first column, joined with semicolons. Use the Excel workbook, CSV or JSON.

### References

The works a publication cites ([#664](https://github.com/fmadore/Kalamu/issues/664)) are records whose
columns each say which part of a reference they hold (`part`, among the prompt's fields: `printed`,
`kind`, `authors`, `editors`, `translators`, `title`, `container`, `series`, `date`, `volume`, `issue`,
`pages`, `edition`, `publisher`, `place`, `doi`, `isbn`, `issn`, `url`, `accessed`, `language`,
`doubt`). The formats go by those parts, whatever the researcher calls the columns. What is written is
the reference those rows come to: one a page break cut, or that the researcher joined, is one, and one
they split is two. Nothing is looked up: a file says what the publication prints and what the
researcher typed.

**Citation keys** (`diallo2019archives`: the first author's family name, the year, the first telling
word of the title, in small letters without accents) are the same in every file. A key comes from the
page as the model read it, so nothing corrected, left out, joined or read later changes it. Two alike
in a document are told apart by a letter, in the order their pages were read. In a job of several
documents each key ends with its document's number (`diallo2019archives.2`): the same work cited by two
has two keys.

**BibTeX** (`<name>.analysis.bib`), **RIS** (`<name>.analysis.ris`) and **CSL JSON**
(`<name>.analysis.csl.json`) hold every reference not left out, those still to check among them, in the
order printed, in UTF-8.

| Kind of work | BibTeX | RIS | CSL JSON |
| --- | --- | --- | --- |
| Journal article | `article` | `JOUR` | `article-journal` |
| Book | `book` | `BOOK` | `book` |
| Book chapter | `incollection` | `CHAP` | `chapter` |
| Thesis | `phdthesis` | `THES` | `thesis` |
| Report | `techreport` | `RPRT` | `report` |
| Conference paper | `inproceedings` | `CPAPER` | `paper-conference` |
| Newspaper article | `article` | `NEWS` | `article-newspaper` |
| Magazine article | `article` | `MGZN` | `article-magazine` |
| Web page | `misc` | `ELEC` | `webpage` |
| Manuscript or archive | `unpublished` | `MANSCPT` | `manuscript` |
| Other, or not known | `misc` | `GEN` | `document` |

- **Names** are divided at the comma (`Family, Given, Jr.`), and one with none is an organisation's, or
  whole: between braces in BibTeX, `literal` in CSL JSON. RIS has no way to say so, and a program may
  divide one that holds a comma. *Et al.* is `others`.
- **A dash for the authors of the reference before** is written as their names, and the reference is to
  check. When nothing says whose it is, the entry has no author.
- **Dates** are in figures when they are certain: a day, a month, a year, or two years. Any other
  (`n.d.`, `in press`, `[1806]`) is written as printed. BibTeX gives a date longer than a year twice,
  whole in `date` (BibLaTeX, Zotero, JabRef) and as `year` and `month`. The letter of `2019a` is no part of a
  date: CSL JSON keeps it (`year-suffix`), the two others do not.
- **A reference without a title** has its printed words in its note.
- **BibTeX** has the characters LaTeX gives a meaning escaped, and braces around the capitals a style
  would lower: a name in a title (`{Burkina} {Faso}`), letters inside a word (`{UNESCO}`).

What a format cannot hold is counted when a job's references are written together, and stays in the
table.

**The table** (`.csv`, `.xlsx`) has a row for each reference, those left out among them, and one for each
page that could not be read, so that what it cites is never taken for nothing:

| Column | Holds |
| --- | --- |
| `key` | The citation key |
| `file`, `file_key` | The publication, and the key of its own reference in the project ([Fill descriptions from Zotero](guide/describe-sources.md#fill-descriptions-from-zotero)), when one of the documents has one |
| `pages`, `page_labels`, `positions` | Where it is printed: each page (or passage, `§9`, of a text that marks no page), its label when it was given one, and its place among the references of that page |
| The prompt's columns | The reference as printed, then each part, as corrected. The dash stays a dash |
| `Authors (inferred)`, `Editors (inferred)`, `inferred_from` | The names a dash stands for, and the key of the reference they come from |
| `included` | `false` when the researcher left it out of the files |
| `to_check`, `reasons`, `checked` | Whether it still asks for a look, why, and whether the researcher marked it as checked |
| `corrected` | `true` when the researcher typed one of its values, or added it |
| `not_read` | On a page's row, `[Not read: reason]` |

**JSON** has the same under `references`, beside the pages' `rows`: `key`, `file`, `file_key`, `pages`,
`page_labels`, `positions`, `parts` (by the names above), `fields` (columns of the researcher's own),
`inferred` (`part`, `names`, `from`), `included`, `to_check`, `reasons` (each with its `kind`: `said`,
`missing`, `unclassified`, `repeated`, `unresolved`, `not_printed`, `malformed`, `in_two`, `several`,
`gap`, `start_missing`, `end_missing`), `checked` and `corrected`. **Text, Markdown and Word** have each
reference as printed, or as corrected, a paragraph each, without those left out.

**One file for a whole job** is written from the job's page, or by `kalamu-cli references <job> export`:
BibTeX, RIS or CSL JSON (then named `.json`, as Zotero looks for it) with the table of every document
beside it as `.xlsx` and `.csv`, or the table alone. The same references give the same files, with no
model asked.

## Tables of contents

Written as `<name>.contents.md` (and `.docx`, `.xlsx`, `.csv`, `.txt`, `.json`) beside the
source. Only the combined entries are written, with the researcher's corrections; what the first
step read on each page stays in the job, for the review.

- **Markdown and Word**: a heading per entry, then its pages and fields as a list
  (`- **Pages:** 1, 3-4`).
- **Text**: the entries numbered, each followed by its pages and fields, indented.
- **CSV**: one row per entry: `file`, `Title`, `Pages`, one column per field named as the
  preset names it, then `corrected` and `reviewed`.
- **JSON**: the part has an `entries` array, each entry an object of its fields' values by key.
- **`provenance.json`** describes the first step as for any job and the second under `merge`:
  its `provider`, `model`, `model_versions`, `request` and `prompt` (with its fields), and its
  share of the `usage` and `cost_usd` of both steps.

### Items

The items made from a table of contents ([#50](https://github.com/fmadore/Kalamu/issues/50)) are exported, when the researcher selects some
and chooses *Export*, into a folder they choose, never replacing a file already there (a new
one is numbered, `(2)`):

- **One PDF per item**: its pages cut from the source in the item's order, named after the
  source, the item's place and its title (`an-nasr-12 03 Fatwa.pdf`). A name too long for one of
  the systems is shortened, the source's part of it first.
- **`<source> units.csv`**: one row per item: `id`, `number`, `title`, `pages` (as typed,
  `1, 3-5, 8 (left)`), `file`, one column per entry field named as the preset names it, then
  `original` and `original_sha256`, the file the pages were cut from; and the same table as
  **`<source> units.xlsx`**.
- **`<source> units.json`**: `{"units": [...]}`, each with its `id` (stable across exports),
  `number`, `title`, `pages` (each `{"kind": "page", "number": 3}`, with `"half"` for half of a
  spread, numbered as the file's pages, not as printed), `pages_text`, `file`, `fields` by key,
  the `entry` it was made from (numbered from 1, or `null`), its `revision` and the `original`'s
  `file_name` and `sha256`.

A job that read an item's pages writes its results beside the source under the item's name,
and its `provenance.json` names the item under `source.derived_from.unit`.

## Corrected text

Written as `<name>.corrected.txt` (and `.md`, `.docx`, `.json`, `.xlsx`, `.csv`), so a text file is
never replaced by its correction. Pages keep their `--- Page N ---` markers; passages of a text
without pages carry none, as the cut means nothing to a reader, and are numbered `§1`, `§2` in
the CSV.

## Translated text

Written as `<name>.translated.<code>.txt` (and `.md`, `.docx`, `.json`, `.xlsx`, `.csv`),
`<code>` being the language translated into (`gallica.translated.en.txt`), so a text is never
replaced by its translation and translations into two languages do not replace each other.
Pages and passages are kept as for corrected text, and the CSV has the same columns.

A transcript translated with its times (frozen from a transcript whose every part had them) is
also written as `.srt` and `.vtt`, cut and timed exactly as a transcript's, each cue holding the
translation of the line it times, under that line's speaker. Each part of its JSON result has
`segments`: the transcript's lines with their times and speakers, the text translated. Its
`provenance.json` may carry `lines_changed`: the passages whose correction no longer has one
paragraph per line, whose times were therefore lost; no subtitles are written while it lists
any. A translation of any other text has no subtitles.

A corrected transcript's `segments`, cues and rows are the model's lines with the corrected words on
them. Its `lines_changed` lists the parts written anew, too few of whose words are the model's to tell
which line the others are in: they have their text and no times, and no subtitles are written either. For an
imported transcript, it lists the parts whose correction no longer has one paragraph per subtitle.

## Subtitles and spreadsheets

- **`.srt` / `.vtt`**: cues of at most 84 characters (42 of Chinese or Japanese, each as wide as
  two) and 6 seconds, from timed segments or from
  `[hh:mm:ss]` markers in the text. A long line is cut at word boundaries, or between characters
  in a script that writes no space, into cues of even
  length, its time shared out by length and its last cue ending with it; a line too short to
  show each of its cues for a second is cut into fewer, longer ones, so no cue is a word
  flashed on screen. The SRT file names the speaker at the start of each line (`Speaker 1: …`);
  WebVTT uses voice tags (`<v Speaker 1>`) on every cue. Both keep the name's room in the first
  cue, so they show the same cues at the same times.
- **`.srt` / `.vtt` of an imported transcript** ([#674](https://github.com/fmadore/Kalamu/issues/674)): its
  cues as the file it came from has them, none cut nor joined, with their times, line breaks, and numbers
  (SRT, where each was above the one before) or names (WebVTT). What its import left out is not written:
  [the decision](decisions/2026-12-29-subtitle-files-imported-as-transcripts.md) lists it.
- **`.csv`**: one row per page (`page, text, corrected, reviewed`, with `page_label` after
  `page` when a page of a document of images has a label) or per segment
  (`start, end, speaker, text`), UTF-8 with a byte-order mark so Excel reads accents correctly.
  A page's table is written in its cell as in `.txt`, with ` | ` for the tab, which a cell does not show.
- **`.xlsx`**: the same rows as the CSV, in an Excel workbook (see above).

## JSON (`kalamu-result`, version 1)

```json
{
  "schema": "kalamu-result",
  "schema_version": 1,
  "task": "text_extraction",
  "source": { "file_name": "lettre.pdf", "sha256": "…", "size_bytes": 1024 },
  "setup": { "label": "gemini-4-hydrogen", "provider": "gemini", "model": "gemini-4-hydrogen", "prompt": "Printed or typed document" },
  "parts": [
    {
      "piece": { "kind": "page", "number": 1 },
      "label": "1",
      "text": "Bamako, le 3 mai 1957 …",
      "segments": [],
      "corrected": false,
      "reviewed": true
    }
  ],
  "provenance": { "…": "as below" }
}
```

- `label` names the piece as a person reads it (`1`, `3 (left)`); a page of a document of
  images the researcher labelled adds `page_label` (`f. 12v`).
- `piece` is `{ "kind": "page", "number": n }`, with `"half": "left" | "right"` when a double
  page was split, or `{ "kind": "segment", "index": i, "start_ms": …, "end_ms": … }`; a long
  text's part not read is `{ "kind": "turns", "number": n, "first": f, "last": l }`.
- `segments` are `{ "start_ms", "end_ms", "speaker", "text" }`, timed from the start of the
  recording. A segment of an imported transcript adds `cue`: the subtitle's `number` in its file, counted
  from 1, and the `id` written there, if any.
- `setup`'s `provider`, `model` and `prompt` are `null` for an imported transcript or imported
  PAGE/ALTO XML extraction, which no model read.
- `text` is the corrected text when `corrected` is true; the model's own output stays in the
  job database.

## `provenance.json` (schema version 1)

Modelled on zmo-ai-pipelines' provenance record:

| Field | Meaning |
| --- | --- |
| `generator` | `{ "name": "Kalamu", "version": "…" }`, with `"interface": "command line"` when `kalamu-cli` wrote the file (absent when the app did) |
| `created_at` | Milliseconds since 1970, UTC |
| `task`, `engine` | `text_extraction`, `audio_transcription`, `analysis`, `contents`, `text_correction` or `translation`; `cloud`, `offline`, `own`, or `imported` for a transcript that came from a subtitle file or an extraction imported from PAGE or ALTO XML, which has no `provider`, `model` nor `prompt` |
| `imported` | For a transcript that came from a subtitle file, the `source` of this record. `captions`: its `format` (`srt` or `vtt`), when it was `imported_at`, its `cues`, the first's `start_ms` and the last's `end_ms`, the `language` it says it is in, the `names_read_as_speakers`, and `notes`, what was found odd or not kept, each with its `count`. `recording`: the `file_name`, `sha256` and `duration_ms` of the one the researcher paired with it. Absent otherwise |
| `imported_ocr` | For a placed extraction imported from PAGE or ALTO XML (#699): `format` (`page_xml` or `alto_xml`), `schema_version`, `imported_at`, `creator`, `created`, `pages`, `regions`, `lines`, `notes` (format-loss counts), and optional `scan` (`file_name`, `sha256`, `page_count`) when paired. Absent otherwise |
| `source` | File name, SHA-256 and size of the original; for a YouTube video, its title with the id (`<title> [<id>]`, or `youtube-<id>` when the title could not be read), the SHA-256 of its id, its `url`, `title` and `read_at`, when the provider first read it; for a volume fetched from a digital library (IIIF), its manifest address (`url`) and each page's canvas and image URL (`pages`); for text frozen from an earlier result (*Use this text in a new job*, or a workflow step reading an earlier one), the frozen text's name, SHA-256 and size, and `derived_from`: that result's `job_id`, `setup_id`, `source_id` and `task`, the `original_path`, when it was frozen (`frozen_at`), how many pieces it holds and how many were `reviewed` and `corrected`, and the pieces `missing` from it; for a document's pseudonymised copy, or a text read from one, `pseudonymised` (`true`) and no `original_path`, since the file then names the original nowhere; for an item's pages cut from a table of contents' source, the same with `task` `contents`, its pages as the pieces (`reviewed` counting those marked in the table of contents), and `unit`: the item's `id`, `title`, `revision` and `pages` as the original numbers them; for a document of images, the document's name, the SHA-256 of its pages' hashes in their order and their total size, and `pages`: each file in the order read, with `page` (the document's page it begins), its `id` (the same wherever the page is moved), `file_name`, `path`, `sha256`, `size_bytes`, `modified_ms`, `frames` (pages the file holds, more than one for a multi-page TIFF) and the researcher's `label`, if any, typed in New job; a page fetched from a library has its `origin` (the manifest, the canvas, its place, the image's address, when it was fetched and the library's own `label` for the page) |
| `documents` | The project documents the source is, in each project whose document it is: `project_id`, `project_name`, `document_id`, `title`, `kept_here` (timestamp when the project was locked to this computer, if set), and `description`, each part of the source's description as it stood when the file was written (`repository`, `fonds`, `series`, `file`, `shelfmark`, `creator`, `date`, `url`, `citation`, `rights`) as `{ "value", "from" }`, `from` being `document` or `project`; parts with no value are left out; and `citation_key`, the key of the reference kept from the researcher's library, when it has one. Supplied by the researcher, never by a model. For a pseudonymised copy, `project_id`, `document_id` and `kept_here` alone. Absent for a job tied to no project |
| `provider`, `model` | As requested |
| `server` | For a server of the researcher's own (`engine: "own"`), its name and address (also recorded on `merge`, `passages` and `region_readings` when they used one). Absent otherwise |
| `model_versions` | The versions the provider reported, when they differ from `model` (including a fallback model) |
| `read_on` | Where each piece was read and by what exact model, grouped by pieces read alike (`pieces`, `server` as it stood then, and `model`: Ollama's `digest`, `quantisation`, `parameter_size`, `server_version` and `temperature`, or an OpenAI-style list's `listed` fields). Absent for results without a recorded identity |
| `request` | What the requests carried besides the prompt, each as `{ "name", "value" }` named by its path in the request (`output_config.effort`, `generationConfig.maxOutputTokens`, `beam_size`): reasoning effort, output limit, media resolution; for a server of the researcher's own, `options.num_ctx`, `options.num_predict`, `think`, `image_max_side` (for images) and any sampling `temperature` or `seed`; for the speech engines on this computer, `vad` (whether silences were skipped with the voice-activity model, used when it is downloaded), `vad_model` and `vad_raises_quiet` (quiet passages were made louder for that model, which versions up to 2.3.0 did not do); for Gemini's speech-to-text models, `lines_by_word_times` (long speech was cut into lines by the times of its words, which versions up to 2.3.0 did not do); for Tesseract, `engine` (`Tesseract 5.5.2`), `language_data` (`tessdata_best@e12c65a`), `ocr_engine_mode` (`lstm`), `page_segmentation` (`auto`) and, for a PDF, `page_resolution` (`300 dpi`: what the page was drawn at). For pages read several at a time, `pages` names the pages that went in one call (`5-8`). Recorded with each piece's result when it was sent, so a later version of Kalamu never rewrites it; a name listed twice means pieces were read with different values. Absent for results stored by 0.4.0 and earlier |
| `timing` | Sum of per-answer durations reported by the provider (such as Ollama): `pieces` timed, `loaded` (how many loaded the model first), `total_ms`, `load_ms`, `reading_ms` and `writing_ms`. Absent when no piece carried timings |
| `prompt` | Preset id and name, the full instructions and per-page request sent, and their SHA-256 |
| `merge` | For a table of contents, the model and prompt that combined the pages: `provider`, `model`, `model_versions`, `request`, `prompt`, and that step's `usage` and `cost_usd`, its share of the totals below |
| `languages`, `detected_languages` | What the user chose, and what the model reported |
| `options` | Diarisation, timestamps, speaker count, `page_before` (for registers read with the page before), `glossary` (a translation's, whole; the terms sent with a page are under `request`), and the reasoning level chosen or suggested for the set-up (`reasoning`, absent for a model that does not reason) |
| `prepared` | Photographs prepared with *Turn or crop…* before reading, and pages of a TIFF turned upright because the file says that they lie on a side (`by_file`: `true`): each page's `page`, `file_name`, `sha256`, `frame` and `preparation` (turn, crop and spread split), from the page as the file stores it. Absent when no page was prepared or turned |
| `pieces`, `corrected`, `reviewed` | Number of pages or segments, and which were corrected or reviewed |
| `failed` | Pages or segments that could not be read after their retries, marked in the files. Absent when none was |
| `truncated` | Pages or segments whose answer stopped before its end, at the model's output limit or for another reason the provider gave, so their end may be missing; for a table of contents, the pages read and the combined entries alike. Absent when none was |
| `cut_by_filter` | Those of `truncated` that a provider's filter (safety, a blocked term) stopped, rather than the output limit. Absent when none was |
| `preprocessing` | Fixes applied to working copies (`split_spreads`, `even_out_volume`, `sample_first_3_pages`): only those made, so `split_spreads` only where a spread was found, and a sample only of a document longer than it. Where only some pages were read, those chosen, as the file counts them (`chosen_pages:24-31, 60`). For a text file not saved as UTF-8, how it was read (`read_as_windows_1252`, `read_as_utf_16`). For a Word file with notes, text boxes or anything else that jobs made before version 2.3 did not read, `word_in_full`; for a LibreOffice file, `open_document`. For a PDF whose own text the model was sent, `pdf_text_by_place`, absent from the results of older jobs, whose words may run together |
| `renamed_speakers` | The model's speaker labels the researcher gave names, which replace them in every file. The names are in the files, not here, so the record can be shared without them. Absent when none was |
| `usage`, `cost_usd` | Tokens, audio seconds or pages billed, the input read from or written to the provider's prompt cache (`cached_input_tokens`, `cache_write_tokens`, parts of `input_tokens`), whether the calls went through a batch service (`batch`), and the cost from catalogue prices with those discounts, for the results kept |
| `refused` | Answers the provider billed but nothing was kept from: analysis answers that broke the fields and were asked for again, or several pages read together whose page marks could not be used (each page then read again alone). `answers`, their `usage` and `cost_usd`, not included above. Absent when none was |
| `references` | For the works a publication cites, `counts` (`found`, `included`, `left_out`, `to_check`, `corrected`, `pages_without`, `pages_not_read`) and `read`: each reference's `key`, `pages` and `positions`, and whether it was `corrected`, `checked` or `left_out`. Absent for any other result |
| `workflow` | For a result read by a workflow step: the run (`run_id`), the workflow (`workflow_id`, `name`) and its `version` when the run started, this `step` of `steps` and its `step_name`, the step it `reads` (numbered from 1; absent when it read the files, and `source.derived_from` names the snapshot), and the researcher's `approval` of that step (`at`, and `partial` when they went on although some pieces were not read). Absent for a job run on its own |

Added on 18 November 2026 without a new version, both absent when empty: `listed_by_hand`,
the items of an analysis's list answers that the researcher wrote (added, or renamed from
the model's form) and the model's own answer did not hold, each with its `part`, `field` and
`items`; and `passages`, the passages a model corrected at the researcher's request from the
review and that they accepted, each with its piece, provider, model, prompt, request
settings, character counts, whether the proposal was edited, its cost and when it was asked
and accepted. Their cost is not in `usage` or `cost_usd`, which count the job's own pieces.

Added later the same day, also absent when empty: `regions`, the regions the researcher drew
over the scan or whose box they adjusted, each with its `id`, `page` (and `half` of a split
spread), its box in fractions of the page or half (`x`, `y`, `width`, `height`), its `origin`
(`manual`), what it `adjusts` (the stored result's cache key and the region's id there, such
as `r1_l2`), whether it `has_text` (the text itself is not recorded), and when it was created
and updated. A set-up's file lists those drawn on the source, those adjusting its own
readings and those adjusting a reading no set-up shows any more. ALTO, PAGE XML and the
searchable PDF write the same regions (above). A model's region is named there as PAGE XML
names it (`r1`, `r1_l2`, `r1_l2_w3`), except on a split spread, whose halves the review
numbers each on its own and PAGE XML across the whole page.

And `region_readings`, the regions a model read again at the researcher's request and whose
reading they used, each with its `page` (and `half`), the `region`'s id and box, the
provider, model, prompt and request settings, where it went (`went_to`: `region`, the text of
a region the researcher drew, or `text`, in place of the region's words in the page's text),
whether it was `edited` first, its cost and when it was asked and accepted; never the text.
A reading that went to a drawn region is listed in every set-up's file, one that went into
the text in that set-up's alone. Their cost is not in `usage` or `cost_usd`.

Added on 9 December 2026, absent when empty: `reference`, for a comparison made from finished
work, what its scores are measured against
([decision](decisions/2026-12-09-compare-from-finished-work.md)). One entry per snapshot of
the earlier job's pages frozen for this source: its `snapshot_id`, the `job_id`, `setup_id`
and `source_id` it was taken from (the job may have been deleted since), when it was frozen
(`frozen_at`), the `sha256` of its text, how many `pieces` it holds and how many of them were
`corrected` (the others were marked reviewed as they stood), and the pieces `missing` from it,
numbered from 1. The text itself is not recorded.

Added on 26 December 2026: `files`, the files written with this record, each with its
`file_name`, the `sha256` of what it holds and its `size_bytes`, as they were written. It is how
Kalamu tells its own file from one of the researcher's under the same name
([decision](decisions/2026-12-26-eight-faults-a-second-audit-found.md)). The record that a `.json`
result holds has none, being in one of those files.

## The search index (`search.sqlite`)

Not an output: a file in the app's data folder that project search reads, made only from the
job database ([decision](decisions/2026-11-03-project-search.md)). Each passage is one piece of
one result: the text as the review shows it, or an analysis's answers and reasons as separate
parts, kept as JSON beside the folded text in an FTS5 table (trigram tokenizer, contentless).
A stamp records what the passage was made from, and `PRAGMA user_version` the layout; a file of
another version, or one that cannot be read, is emptied and made again. Nothing outside Kalamu
should rely on its layout.

## The search by meaning's numbers (`vectors.sqlite`)

Not an output either: a file in the app's data folder, made only from the results
([decision](decisions/2026-11-18-search-by-meaning-map-passage-correction-added-items.md)).
One row for each stretch of text: the model (provider, id and length), the piece it is of,
its number in that piece, the piece's stamp and a hash of its text, where the stretch stands
in the text, and its numbers as little-endian 32-bit floats of length 1. Losing the file
loses only what preparing again costs. The job database keeps, for each project, the model
chosen and the consent given (`meaning_spaces`) and each preparation with its cost
(`meaning_runs`). Nothing outside Kalamu should rely on its layout.

## The review manifest (`kalamu-review-manifest`, version 1)

Written by **Export the list** in a project's *What to check*, where the researcher chooses:
a JSON file with an Excel workbook and a CSV beside it, every item of the list in the scope
shown (the project, a collection or a selection), whatever the filters show, the pages drawn at
random included. The workbook has the same columns as the CSV.

The JSON holds `format`, `version`, `project`, `project_name`, `scope` (`project`,
`collection:<id>` or `documents:<digest of the selection>`), `exported_at`, the scope's
`counts`, the `sample` (its seed, size, when it was drawn, how many pages it was drawn from,
how many were drawn and how many of them are reviewed; `null` without one), `set_aside` and
`items`. `set_aside` lists the results the researcher set aside from the list in that scope,
which the items and the sample leave out: each with its `job_id`, `job_name`, `task`,
`setup_id`, `setup_label`, `model` and `documents`; an empty list when there are none. It was
added on 18 November 2026 without a new version, a reader of version 1 ignoring it.

The CSV has one row per item, in these columns: `document_id`, `document`, `source_id`,
`job_id`, `job_name`, `task`, `setup_id`, `setup_label`, `model`, `preferred`, `piece`,
`place`, `position`, `revision`, `answered_at`, `reasons`, `reason_details`, `flagged`,
`processing`, `sample`, `sample_seed`, `reviewed`, `corrected`, `decided_at`, `open`,
`kept_aside`, `kept_note`, `kept_at`, `listed_for`. `piece` is the piece as Kalamu names it
(`result` for a whole result), `place` as exports label it, `position` counted from 1, and
`revision` the answer the row is about. `reasons` joins the kinds with `; ` and
`reason_details` what each found. Yes-or-no columns read `yes` or `no`, `kept_aside` also
`for an earlier answer`; `listed_for` reads `processing`, `flagged`, `not_reviewed` or
`sample`. Times are in UTC.

A page is drawn by ranking every page nothing flags by the SHA-256 of `<seed>:<identity>`, the
identity being `<document id>/<task>/<piece>`, and taking the lowest: the manifest's seed and
identities are enough to check a draw.

## The selection manifest (`kalamu-selection-manifest`, version 1)

Written by **Export…** beside a selection under a project's *What went on before*, and by `kalamu-cli
projects export selection`: a JSON file with an Excel workbook and a CSV beside it, the documents of a
project (or of a collection) as they stood when the ones kept were given to a saved pipeline
([decision](decisions/2026-12-28-a-pipeline-on-a-reviewed-selection.md)). It is for a colleague to set
beside the job: the job's files are named by the ids their `provenance.json` gives. No path of the
computer is in it.

The JSON holds `format`, `version`, `project_name`, `exported_at`, `counts` and `selection`, the record
as Kalamu keeps it: its `id`, `project_id`, `approved_at`, the job made of it (`job_id`, `job_name`), the
`collection` (`null` for the whole project), what was read of each document (`reads`: `texts` or
`files`), the `question` whose answers stood beside the decisions (its words, model, the job that asked it
and the fingerprint of what it asked, `version`), the thresholds applied (`sorts`, each with the memo that
records it), the `pipeline` (its models and prompts, whether each is off this computer, `leaves`, and
the fingerprint of all it asks, `version`), the selection before it of the same pipeline (`earlier`) and its
`documents`.

The CSV has one row per document, those that did not go on included, in these columns: `document_id`,
`document`, `file`, `file_sha256`, `outcome`, `why`, `decision`, `decided_by`, `decision_record`, `answer`,
`answer_probability`, `answered_by_job`, `changed_since_answer`, `read_from`, `reading_job_id`,
`reading_job_name`, `reading_task`, `reading_model`, `reading_setup_id`, `reading_source_id`,
`input_file`, `input_sha256`, `pages_missing`, `pages_prepared`, `job_id`, `source_id`,
`readings_to_choose_from`, `approved_at`.

- `outcome` reads `read_by_the_job`, `read_by_an_earlier_job` (an earlier selection gave it to the same
  pipeline, unchanged since), `no_reading_chosen` (`readings_to_choose_from` names them),
  `cannot_be_read` (`why` says it: `no_text`, `other_kind`, `file_missing`, `file_changed` or
  `too_long`), `set_aside` or `undecided`.
- `decision` is `keep`, `set_aside`, `both` (a document tagged twice, which goes nowhere) or empty;
  `decided_by` is `hand` or `thresholds`, `decision_record` then naming the memo of the sort. `answer`
  is what a model answered, never a decision.
- `read_from` is `reading` (the text of a result, the columns after it saying which) or `file`.
  `input_sha256` is the fingerprint of what was given: the text as corrected that day, or the file.
- `job_id` and `source_id` are the job and the file of that job the document became, or was before.

Yes-or-no columns read `yes` or `no`. Times are in UTC.

## The translation report (`kalamu-translation-report`, version 1)

Written by **Save the report…** on the page of a translation job, and by `kalamu-cli translation <job>
export`: a JSON file with an Excel workbook and a CSV beside it, where the job's translations are worth
reading against their originals
([decision](decisions/2026-12-29-a-translation-looked-at-beside-its-original.md)). It holds the passages
named, not the whole texts. A page without a line is not vouched for.

The JSON holds `format`, `version`, `app_version`, `checks` (raised when a later Kalamu may tell something
else of the same translations), `made_at`, `job_id`, `job`, `counts` and `pages`: every page or part
translated, those with nothing to read again included. Each has its `source_id`, `file`, `setup_id`,
`setup`, `model`, `index`, `piece`, whether it was `corrected`, `reviewed` and `compared` (not when its
original cannot be read any more, or has changed since), and its `doubts`. A doubt has its `about`
(`kind`: `paragraphs` with their `count`; `number`, as `written`, with the numbers the translation has
`instead`; `term`, as `written`, with the `translation` its glossary asks for; `length`, in `percent` of
the usual), its `key`, the `original` passage, the `translation` that stands for it (empty where none
does) and `found_right_at`, when the researcher found it right (`null` until then).

The CSV has one row per doubt and one per page that could not be compared, in these columns: `file`,
`page`, `set-up`, `model`, `to look at`, `in the original`, `in the translation`, `passage of the
original`, `passage of the translation`, `found right on`, `page corrected`, `page reviewed`, `key`,
`Kalamu` and `checks`. Yes-or-no columns read `yes` or nothing. Times are in UTC.

## The screening table

Written by **Export the whole table** in a project's table of documents, while the table is
filtered by an answer: an Excel workbook and a CSV beside it, with the same columns, one row per
document the analysis read, in title order, whatever the filter shows. A question asked again of
documents added since is written with every analysis that asked it alike, a document's newest
answer counting; one asked under a prompt edited since is a table of its own
([decision](decisions/2026-11-23-answers-grouped-by-frozen-prompt.md)).

The columns are `document` (its title) and `file`, then one column per field of the analysis
under the label it froze, a `<field> (reason)` column after each field that asks for a reason
(a field that quotes the text as its quotations, one per line, with where each stands), then:

- `job_id`: the analysis that gave the row's answer, as `provenance.json` names it;
- `prompt_fingerprint`: the first twelve characters of the SHA-256 of the prompt that analysis
  froze (its instructions, the request with the researcher's question, and its fields). The same
  on every row of one table; two tables with different values were read under different criteria;
- `tags`: the researcher's tags, joined with `; `.

Cells a model wrote that a spreadsheet would read as a formula start with an apostrophe in the
CSV.

## The comparison table

Written by **Export › Comparison table…** in a project's *Comparison table*, and by `kalamu-cli projects
export matrix`: an Excel workbook and a CSV beside it, with the same columns, one row per document shown and
one column per question shown, in the order of the screen
([decision](decisions/2026-12-28-a-literature-review-matrix.md)).

| Column | What it holds |
| --- | --- |
| `document_id` | The document's own identifier: always there, never shared. Join on it |
| `document`, `authors`, `year`, `citation_key` | Its title, and what its description gives |
| `state` | `read`, `to_choose` (read several times, no reading chosen), `waiting`, `failed` or `not_read`; with `read`, joined by `; `, what there is to know of it: `incomplete`, `changed`, `earlier_version` |
| one column per question | Under the question's label, as you corrected it; a `<question> (reason)` column after one that asks for a reason. For a question that quotes the text, its entries, one per line, with where their passages stand |
| `no_answer` | The questions that were asked and got no answer: never a finding by itself |
| `not_asked` | The questions this version of the prompt did not ask |
| `without_passage` | The questions with an answer that no passage of the text shows |
| `missing` | The pages the text read lacks, and the parts of it that were not read |
| `review_status` | `reviewed` or `not_reviewed`; empty for a document that was not read |
| `analysis`, `prompt_fingerprint`, `model`, `read_at`, `job_id` | Which reading it is: two fingerprints that differ are two versions of the prompt |
| `decision`, `tags`, `file` | `keep`, `set_aside`, `both` or empty; your tags, joined with `; `; the file's name |

With several analyses, each has its own set of the columns from `state` to `job_id`, headed by its name:
`Reading grid: state`. Only the last three, and those that name the document, are not repeated.

**Supporting passages**, written by **Export › Supporting passages…** and by `kalamu-cli projects export
evidence`, has one row per answer and passage of the questions that quote the text, for the same documents
and questions. Its columns are those of an analysis's [two tables of
quotations](#an-analysis-that-quotes-its-text), in one: a row with a `problem` stands for an answer that no
passage shows. `document_id` and `document` come first, and `analysis`, `prompt_fingerprint` and `job_id` say
which reading each row is of.

**With an export profile**, the documents shown are written in the profile's columns, as
[Export descriptions](guide/describe-sources.md#export-the-descriptions) writes them, their answers taken from
the readings the table shows: a JSON file, an Excel workbook and a CSV.

## Reused passages

Written by **Export the list…** and **Export the decisions…** in a project's *Reused passages*, and by
`kalamu-cli projects reuse … find --export` and `decisions --export`: an Excel workbook and a CSV beside it,
one row per pair of passages ([decision](decisions/2026-12-30-reprints-and-reused-passages.md)). The list has
the passages found, 500 at most; the decisions, every one of the project.

| Column | What it holds |
| --- | --- |
| `document`, `document_id`, `date`, `citation_key` | The document asked about: its title, its own identifier, its date as its description writes it, its key in your bibliography |
| `place` | The page or part the passage stands on, or the first and the last; in a recording, when it is said |
| `from_character`, `to_character` | Where it begins in the text of the first page and ends in that of the last, in Unicode code points from 0, the end not counted |
| `text` | Its words there, as the text read has them |
| `other_document` to `other_text` | The same for the other document |
| `words_shared`, `words_near` | Words the same in both, and those a letter or two apart |
| `percent_of_document`, `percent_of_other` | Of a hundred words of each document, how many this passage has that are the same in both; of the words asked about, when only some were. Empty in the decisions |
| `also_in` | How many other documents have most of these words too. Empty in the decisions |
| `decision`, `decided_on`, `note` | `likely reuse`, `boilerplate`, `unrelated` or `undecided`, the day it was made (UTC), and your note; empty while nothing was said |
| `text_changed_since` | `yes` when one of the two texts no longer reads as it did when the decision was made |

Which document comes first in a row says only which one was asked about, never which text came first.

## Spending ledger and pseudonym exports

- **Spending ledger** (**Settings › Spending › Export as spreadsheet…**): writes one Excel workbook
  (`.xlsx`) and a CSV (`.csv`) beside it for the displayed year, with one row per paid call (date,
  provider, model, job, project, tokens or minutes counted, and cost in USD; local and unpriced
  engines listed apart).
- **Pseudonymised copy** (**Export the pseudonymised copy…** on a document's page): writes a plain
  text file (`.txt`) with the chosen dictionary replacements applied and any per-place exceptions
  kept as written.
- **Replacement table** (**Save the replacement table…** in a project's dictionary): writes an
  Excel workbook (`.xlsx`) and a CSV (`.csv`) mapping each dictionary entry to its replacement
  label, only when asked.

## The project file (`.kalamu`)

Written by *Save to a file…* in a project, where the researcher chooses, and read by *Open a
project file…* on the list of projects
([decision](decisions/2026-11-20-project-file.md), [#213](https://github.com/fmadore/Kalamu/issues/213)).
One SQLite database, the same on Windows and macOS. It has the job database's own tables, at
the schema its `PRAGMA user_version` gives (the number of the store's migrations the saving
Kalamu had), holding one project's rows only, and three tables of its own.

**`kalamu_project_file`**, one row:

- `format`: `kalamu-project`.
- `version`: the version of these three tables, `1`. A file of a higher version, or of a
  schema higher than the opening Kalamu knows, is refused as made by a newer Kalamu; a lower
  schema is brought up to date on a copy, never in the file.
- `manifest`: JSON with `format`, `version`, `schema`, `app_version`, `saved_at` (milliseconds
  since 1970, UTC), `project_name`, `documents`, `jobs` (those that read its documents, as the
  project's card counts them: the dictionary's proposal jobs, carried too, are not counted) and
  `with_originals` (whether the original files were chosen; those that could not be carried are
  listed as not carried).

**`kalamu_files`**, one row for each file the project's documents and jobs name, each once:

- `id`: the file's number in this file.
- `role`: `snapshot` for a text Kalamu froze (from its data folder's `snapshots/`, named
  `<sha256>.txt` or `.pdf`), carried always; `original` for the researcher's own file, carried
  only when chosen.
- `path`: where it was on the saving computer, written as that system writes paths. Kalamu
  reads its name and folder by splitting at both `\` and `/`, never as this system's path. An
  original whose name is not of a kind Kalamu reads makes the whole file refused; a frozen text is
  written under its fingerprint, whatever its path says; any other path is settled on opening
  ([below](#what-opening-settles)).
- `file_name`: its name as the source records it.
- `sha256`: its fingerprint, lowercase hexadecimal; the bytes carried match it.
- `size`: its size in bytes when the source was read.
- `carried`: `1` when its bytes are in the file; `0` for an original not chosen, not found, or
  changed since it was read. A frozen text is always `1`: one missing or changed fails the
  save. A file saved by 1.10.0 may hold a frozen text at `0`; it opens, and the summary after
  opening names each such text and the jobs that read it
  ([decision](decisions/2026-11-23-frozen-texts-always-carried.md), [#239](https://github.com/fmadore/Kalamu/issues/239)).

**`kalamu_file_chunks`**: the bytes of each carried file, in chunks of at most 4 MiB:
`file_id` (its `kalamu_files.id`), `seq` (from 0) and `data`.

**The job database's tables** hold, for the project:

- `projects`, `collections`, `documents` and `collection_documents`: the project (including its
  `kept_here` lock when set), its collections, documents (title, file, tags, description) and
  memberships.
- `jobs`, `document_links` and `preferred_results`: the jobs that read its documents, each with
  only the sources tied to this project's documents (the dictionary's proposal jobs whole), the
  links to them and the results preferred. Each job is written with the status it reached; one
  caught running is written as interrupted. A file saved by 1.10.0-rc1 holds every job as
  waiting to start: on opening, a job so marked whose pieces were recorded is given back as
  finished when every piece was read or failed, as interrupted otherwise.
- `pieces`, `results`, `corrections`, `speaker_names` and `charges`: those sources' pieces (one
  held in a batch or running written as not yet read), the models' answers they name, as
  stored, the researcher's corrections and review marks, speakers' names and what each call
  cost.
- `units`, `snapshots`, `passages`, `drawn_regions` and `region_readings`: a table of contents'
  items, the frozen texts the jobs read, the passages and regions read again by a model, and
  the regions the researcher drew.
- `review_samples`, `review_kept` and `review_set_aside`: the samples drawn, the items kept
  aside with their notes, the results set aside.
- `handoffs`: the selections of its documents given to a saved pipeline, each with its job.
- `reuse_decisions`: what the researcher said of the passages its documents share, each with both
  wordings as they were then.
- `dictionary_entries`, `dictionary_apart`, `dictionary_requests` and `dictionary_dismissed`:
  the dictionary's entries, pairs kept apart, proposal requests and proposals turned down.
- `page_preparations`: how each page of the photographs its documents and jobs name was
  turned, cropped and split (#53), keyed by the photograph's `sha256` and the page's `frame`
  as in the job database. Opened, a page this computer already has a preparation for keeps its
  own (the file's row is ignored); the others are put in as they are. Carried since
  12 December 2026, at the same format version and schema: a file saved before holds none, and
  a Kalamu of the same schema without this change opens it and leaves them out
  ([decision](decisions/2026-12-12-project-file-preparations-and-originals-found.md)).

Every other table of the schema is there and empty: workflow runs, batches, the files marked
out of date, the search by meaning's model and costs, the record of spending, pseudonym
replacements, the folders looked in for what is new and the files met there. No key, setting, prompt library or derived index is
in the file. Opened, every identifier is given a new one and the project
comes in beside the others; the carried originals are written into the data folder's
`originals/<project id>/`, a folder for each folder they shared, each under its own name made
safe for this system (one an earlier file of its folder took, regardless of case, numbered:
`draft_ (2).pdf`), and the paths that named them pointed there; deleting the project removes
that folder, and a folder whose project no longer exists is removed at launch. A file saved by
an older Kalamu is brought up to date on a copy in the data folder's `project-file-scratch/`,
deleted when done and emptied at launch. Nothing outside Kalamu should rely on more than the manifest and the files'
tables.

### What opening settles

A project file is read as a file from someone else, whoever saved it. *Check a project file…*, *Open
a project file…* and the reading back that ends a save ask the same of it, before anything of it is
used ([decision](decisions/2026-12-24-faults-an-audit-found.md)):

- its database is whole (SQLite's `integrity_check`), and holds the tables and indexes the
  release that saved it makes and nothing else;
- every record in it is one Kalamu can read back, with identifiers and fingerprints that are
  some, and names no row of another project.

Then what its records name is settled for this computer:

- **An original not carried** keeps its path when the file there has the size recorded, or when
  this computer has no such folder (a drive not plugged in). Any other path, and any on another
  computer than the one the project file is opened from, becomes one in
  `originals/<project id>/elsewhere/`, where nothing is: the document shows as missing until the
  researcher finds its file. When the file was last changed is forgotten, so a job reads its
  fingerprint again before anything else.
- **A folder jobs write their results in** is kept when results of Kalamu's are there; otherwise
  the project's jobs write in `originals/<project id>/results/`.
- **A video** is opened at the address made of its identifier.
- **A job's files** take names no other job writes and no file of the researcher's has, as a new
  job's do.
- **A model's answer** is kept for the project's own jobs, under the key it has in the file followed
  by `~` and the project's new identifier without its dashes. Those jobs resume and export from it, and
  so do the ones made from them (the rest of a sample, a comparison). Any other job asks its own
  model, as nothing in a file shows that a model gave what it holds
  ([decision](decisions/2026-12-27-four-faults-a-third-audit-found.md)). One that no record of the
  file names is left out.
