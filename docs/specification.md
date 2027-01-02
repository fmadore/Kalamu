# Specification

What Kalamu must do, and why. The [README](../README.md) is the short introduction; the
[roadmap](roadmap.md) says what is built. Keep this file in step with decisions as they are made
([decisions](decisions/)).

## Why

More and more colleagues ask how to use AI to transcribe their recordings and documents. The
existing tools work, but they assume some technical comfort:

- [zmo-ai-pipelines](https://github.com/fmadore/zmo-ai-pipelines) runs in Google Colab: no
  installation, but files must be uploaded to Colab and the steps followed in order.
- [iwac-ai-pipelines](https://github.com/fmadore/iwac-ai-pipelines) offers many more tasks and
  providers, but needs Python, a terminal and an `.env` file.

Kalamu packages the same workflows as an ordinary desktop app for Windows and macOS, and Linux (x86-64) beside them, built with
Rust and Tauri.
Install it, paste an API key, pick a file or a folder, press **Start**. Its users are
researchers, historians first, who are not technical: every screen must stay plain and
friendly, with the advanced choices folded away.

## Starting point: existing code

Kalamu does not start from scratch. Three existing projects are reviewed for each part
and their tested pieces carried over:

- **[iwac-ai-pipelines](https://github.com/fmadore/iwac-ai-pipelines)** (Python), the main
  reference for the AI side: prompts for each task, provider clients and their quirks, model
  choices, chunking of long audio and PDFs, retry handling, entity extraction and sentiment
  scales, output formats and the `provenance.json` format. These are ported to Rust, not
  rewritten from memory.
- **[zmo-ai-pipelines](https://github.com/fmadore/zmo-ai-pipelines)** (Colab notebooks), for the
  simplified workflows and default settings that already suit non-technical colleagues.
- **[Live Translation](https://github.com/fmadore/Live-translation)** (Rust, Tauri 2), for the
  app's plumbing: Tauri setup, API keys in Windows Credential Manager, whisper.cpp with model
  download and verification, x64 and ARM64 builds, and MSIX packaging. Kalamu shares code
  with it, not its look or identity. None of the three runs on macOS: Kalamu's port follows
  Tauri's own conventions there ([decision](decisions/2026-11-02-macos.md)).

Where Kalamu departs from these projects, the reason is written down in
[decisions](decisions/).

## Tasks

| Task | Input | Output |
| --- | --- | --- |
| **Extract text** (printed and handwritten) | PDF, JPEG, PNG, TIFF, or several images read as the pages of one document | Text per page, its lines kept as on the page or joined into running text |
| **Transcribe audio** | `.mp3`, `.wav`, `.m4a`, `.mp4`…, or a public YouTube link | Transcript with optional speakers and timestamps; speakers can be given names |
| **Analyse texts** | Text, Word, LibreOffice, RTF, EPUB, saved web pages, PDF, photographed pages, photographs and other images, a public YouTube video, and the results of earlier jobs | The researcher's own fields for each document: a summary, the people and places it names, its tone, what an image shows… |
| **Detailed table of contents** | A long PDF, a multi-page image or several images read as one document: a newspaper or magazine issue, an archival file scanned in one piece, a book or report | One entry per article or item, with its title, its pages and the researcher's fields |
| **Extract bibliographic references** | The bibliography of an article, a book or a thesis: the pages of a PDF or of a scan, a text, Word, LibreOffice, RTF, EPUB or HTML file, the text of an earlier result | One reference for each work cited, checked beside its page, then one BibTeX, RIS or CSL JSON file for them all |
| **Correct existing text** | A PDF's text layer, or a text, Word, LibreOffice, RTF, EPUB or HTML file from a digital library | The text corrected page by page or passage by passage, its spelling of the time kept |
| **Translate a text** | A PDF's text layer, a text, Word, LibreOffice, RTF, EPUB or HTML file, or the text of an earlier result | The text in the language chosen, page by page or passage by passage, nothing summarised or left out |
| **Quick decision** | Pictures, PDFs, text files, recordings, video files and YouTube links, by the thousand | For each file, the answer to each of the researcher's closed questions (yes or no, one choice among several, a level on a scale) with its probability; no text |

**OCR and HTR are one task.** Current vision models read print and handwriting with the same
call, so the app has a single **Extract text** task and the difference lies in the prompt:
users pick a preset, *printed or typed document*, *newspaper or magazine* or *handwritten
document or manuscript*, or write their own. There is one preset per kind of material, never
one per language or script: each reads any language, left to right or right to left (Arabic
and Ajami included), while the language and the lines are chosen in New job
([decision](decisions/2026-11-02-fewer-default-prompts.md)). Mixed material, such as a typed
report with handwritten notes, needs no separate pass.

**YouTube videos are read from their link, sound and picture.** New job offers *Read a YouTube
video* beside *Transcribe audio*: paste one or more watch, `youtu.be`, Shorts or live links, then
choose under *What to ask of the video*: *Transcript*, *Transcript with visual notes*, *Visual
description*, *Summary* or *Closed questions*. The first two are transcripts, reviewed against the
video and exported in the same formats as a recording's; the next two are analyses, fields
reviewed and exported as any analysis is; the last is a quick decision, asked with a question set.
The other choices start from a ready-made prompt the researcher can change (*Transcript with
visual notes*, *Visual description, scene by scene*, *Video summary, with its main parts*). A
visual note is a timed line of its own, `[hh:mm:ss] [Visual: …]`, kept in the
English mark in every language: subtitles (SRT, VTT) leave notes out, and every other format
keeps them. Whatever is asked, Gemini fetches the video itself, sound and picture, in one call, so
it is never downloaded or stored, which also keeps within YouTube's terms; New job says so, and
that a summary made from a transcript in a workflow of two steps costs less but sees only the
words. Only models whose catalogue entry reads YouTube links for the task are offered (Gemini
today), and a video is never sent to a batch service. Only public videos can be read. A video
is identified by its id, so the same video under another form of link comes from the cache, and
`provenance.json` records its address, title and when it was read. Each video is named after its
title, which the app asks of YouTube when the link is added, and a private or removed video is
refused then. Results go to a chosen folder, since a video has no folder of its own; the folder
last chosen is offered. In the review the video sits on the dark stage like a scan, behind a
poster: YouTube's privacy-enhanced player loads only when the researcher plays, the line being
spoken is highlighted and kept in view, and clicking a line plays the video from there. Videos
whose owner forbids embedding, or an offline PC, get a card that opens the video on YouTube
([decision](decisions/2026-12-15-youtube-read-the-picture.md)).

**A transcript made elsewhere is imported, not made again.** *Import a transcript…*, in New job and in a
project, reads subtitle files (SRT, WebVTT) from Live Translation, an archive or a colleague into a finished
job: no model is asked and nothing is sent. Before importing, the researcher sees of each file its first and
last subtitles, how many it has and when they begin and end, who speaks, and what is odd in it or will not be
kept. A subtitle that cannot be read keeps its file out, named with its line. Each subtitle keeps its times, its
number or name, its line breaks and its speaker, where the file marks one; a name written among the words is a
speaker's if the researcher says so. The recording it was made of can be paired then or later: it is played in
the review, stays where it is and is never sent, and one whose length does not fit is doubted. Without one, the
review opens without a player. From there it is corrected, translated, analysed, quoted, exported and kept in a
project as any transcript is, except for what only a model's reading has: no retry, no comparison, no error rate.
A correction keeps the times while it has one paragraph for each subtitle
([decision](decisions/2026-12-29-subtitle-files-imported-as-transcripts.md),
[#674](https://github.com/fmadore/Kalamu/issues/674)).

**A volume a library serves through IIIF is read from its manifest's address.** New job (for a
task that reads documents of pages) and a project offer **Add from a digital library (IIIF)**: the
researcher pastes a IIIF manifest's address (Presentation 2 or 3), and Kalamu lists the
volume's pages with their labels and thumbnails, or a collection's volumes to choose one. The
rights the manifest states are shown before anything is fetched, with a sentence saying the
researcher remains responsible for their use. All the pages or a range are fetched, a few at a
time, each at about 3,000 pixels on its long side within what the library's image service
allows, waiting when the server asks and saying plainly when it refuses; more than 300 pages
are fetched only once confirmed. The images are kept in the data folder (`libraries/`), each
with its fingerprint, so a fetch stopped or cut by a restart goes on with the pages missing. One
fetched is never replaced, since jobs rest on it: when the library changes the volume, a page it
moved keeps its file and a new one takes a name of its own. The images make one document of
pages in the manifest's order, each page's label as the library gives it kept with where it came
from and offered in New job, the page named by it once the researcher takes it (a library often labels many pages alike, `NP`), read, cached and resumed
as photographs are. Its results go to a chosen folder.
`provenance.json` records the manifest's address and, for each page, its canvas and the image
address fetched. In a project, the manifest's description (repository, shelfmark, creator,
date, rights, its address) is offered for the document's, each value saying where in the
manifest it came from, and fills only the parts the researcher left empty. Kalamu asks only
`https` addresses on the internet, never this computer or the local network, whatever the
manifest names, and sends the image it fetched to the model, never the address
([decision](decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md),
[#286](https://github.com/fmadore/Kalamu/issues/286)).

**Line breaks are a choice of the job**, offered in plain words for every text extraction:

- *As on the page*: one line per line in the source, end-of-line hyphens kept. Easiest to check
  against the scan, and the review's line numbers then match it; a word split across two lines
  is harder to find by search.
- *Running text*: lines joined into paragraphs and split words rejoined. Best for reading and
  searching.

The choice is added to whichever prompt is used, so it works with every preset, the user's own
included. Models that take no prompt (Mistral OCR) keep their own layout, which New job says.

**An analysis is a set of fields** the researcher defines, filled in for each document. Each
field has a name, a kind of answer and, in the researcher's words, what belongs in it:

- *Text*: a summary, the main subject, a date.
- *List of names or terms*: people, places, organisations, keywords, spelled as in the document,
  with an optional maximum.
- *One choice* from a fixed list: a tone (positive, neutral, negative), a relevance.
- *Several choices* from a fixed list: themes from the researcher's own vocabulary.

Any field can ask for a one-sentence reason. Ready-made analyses cover the common needs (a
summary with keywords, its first sentence short enough for a catalogue, a social-science publication's
question, argument, theory, methods, data, case and findings for a literature review, people,
places and organisations, the tone of a document, and an image's description, kind, keywords,
written text and the names that text gives), and common fields are one click away when building
one. The image description says only what can be seen: people by number, activity and dress,
never an identity guessed from a face, and no date, place or name the image does not itself
state ([#168](https://github.com/fmadore/Kalamu/issues/168)). When every source is an image,
New job chooses it for the researcher, unless they chose a prompt themselves. When the sources
include images, New job offers only models that read images, and for an analysis of a PDF only
models that read PDFs; a job that asks a model for what it cannot read (a saved pipeline or
workflow, an older window) is refused before anything is sent, for the reason each page would
have failed with ([decision](decisions/2026-11-11-translation-followups.md)). The app turns
the fields into each provider's structured output, so the answer always has exactly these
fields, and checks it again before storing it: an answer that breaks the fields is asked for
again, never stored empty. An answer that leaves every field empty for a text of more than 500
words is refused the same way, and asked again with more thinking where the model has it (the
next level up, to *High* at most), the answer kept recording the level it was sent at
([decision](decisions/2026-11-22-empty-answer-more-thinking.md)). Named entity recognition and sentiment analysis are analyses, not
separate tasks.

**A detailed table of contents is read in two steps**, as iwac-ai-pipelines indexes magazine
issues. A model that reads page images lists the articles or items on each page (title, a note
such as "continued on page 5", the researcher's fields for that part); then a model that reads
text combines the pages into one entry per article or item, with every page it is on. Reading
the pages is the hard part and combining them the easy one, so the second step can run on a
smaller, cheaper model, from any provider: Gemini Pro may read and Mistral combine. New job
offers the reading provider's cheapest model by default, so one key is enough; offline or on a
server of the researcher's own, the model that reads the pages, when it can. For an archival
file this does not hold: its documents have no headlines, a new one is marked by a letterhead, a
date line or a salutation and a continuation by their absence, and a combining model that groups
the pages misses boundaries (three in ten on one measured folder). The proposal there is that
the reading model answers fixed questions about each page's edges, with their evidence, and
rules place the boundaries
([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)). Presets cover a
newspaper or magazine issue, an archival file item by item (kind of document, date, sender,
addressee, summary, names: an archivist's inventory) and a book, report or thesis; the entry's
fields are edited in Prompts as an analysis's are, title and pages always included
([decision](decisions/2026-10-29-contents-and-correction.md)).

**A table of contents' entries become items read on their own** ([#50](https://github.com/fmadore/Kalamu/issues/50)).
Once the entries are checked, *Items* in the review makes one item per entry: its title, its
pages in reading order and its fields, kept apart from the table of contents, which never
changes. Items are then the researcher's: renamed, given other pages (`1, 3-5, 8 (left)`, as
the file numbers its pages), joined to the next (an article and its continuation), split in
two, added and removed; entries whose pages the document does not have are reported. An item
is made of whole pages, so two items on one page each take all of it, and the list says so.
Selected items go to a new job, *Extract the text* or *Analyse*, each as a PDF of its own pages
cut from the source and frozen like corrected text: the job's results are written beside the
source under the item's name, `provenance.json` names the item, and an item given other pages
afterwards marks the job out of date without changing what it read. *Export* writes each
item's pages as a PDF with a list of the items as an Excel workbook, CSV and JSON
([decision](decisions/2026-11-02-document-units.md)). Only a PDF's items can be cut out so far.

**A result's text can go into a new round.** *Use this text in a new job* on an extraction, a
transcription, a correction or a translation, on the job's page or among a project document's
results, freezes the text as the researcher left it, corrections and speaker names included
(from a document, only that document's), and opens an analysis, a correction or a translation
of it, the extraction of its bibliographic references (except from a transcription), or
Workflows to run a saved workflow or an example on it: nothing is read again or exported and
imported. Workflows that start by reading scans or recordings are shown but cannot be chosen
for text. The frozen copy never changes, so a correction made afterwards does not alter what
the analysis read; the analysis is marked out of date, with a way to analyse the
corrected text, whose answers are new ones beside the old
([decision](decisions/2026-10-31-reviewed-text-snapshots.md),
[#47](https://github.com/fmadore/Kalamu/issues/47)). Pages that could not be read are left
out and named in `provenance.json`, with how much of the text had been reviewed.

**An interview analysed from its transcript.** On a transcription, the same menu offers
*Analyse this interview*: one question, *What is your research about?*, answered in a sentence
or two or left empty, and one button; another model and the language of the answer are under
*More choices*. The answer has a short summary, the interview's themes, keywords and passages
worth quoting. A theme or a passage is an **entry that quotes the text**, a kind of field any
analysis prompt may use beside its others: each entry has its own small fields and one or more
quotations. The transcript is sent with its turns numbered; the model names the turn and gives
the words; Kalamu looks for those words in that turn, then in the nearest, over up to four turns in
a row, and keeps a quotation only when it finds it word for word, forgiving nothing but spacing, the
kind of apostrophe or quotation mark, how an accented letter is written, an ellipsis, a note's call
(`[^1]`) and what a model wraps a quotation in. What is kept
is the transcript's own text with its place in it; the speaker and the time are the turn's,
copied by Kalamu and never taken from the model. A quotation found nowhere is left out and
counted, an entry left with none is set apart with what the model gave for it, and the result
says how many; an answer none of whose quotations can be found is refused, paid for and asked
again once, and a second one like it is kept, every entry of it set apart. A scan, a PDF or a
recording cannot be analysed this way before it is read: New job says to read it into text
first, and the engine refuses such a job when it is created. In the
review each entry is a card; a quotation opens the text at its turn, the scan at its page, and
plays the recording there. The researcher edits an entry's fields and removes an entry or a
quotation, as a layer over the model's answer; a quotation's words cannot be changed. **A long
interview is read in parts.** Each analysis model's catalogue entry gives the most it reads at
once; a transcript whose characters over four exceed it is cut at whole turns into parts as even
as it allows, each well under that limit (seven tenths of it, room left for the instructions
and the answer) and repeating the last two turns of the one before. Each part is sent with its
turns numbered as in the whole transcript, and its quotations are found in the whole transcript
like any. One more request then brings the parts together: it is sent what each part found,
every quotation by a number (`Q12`), the same quotation found by two parts that overlap numbered
once, and answers each entry with the numbers of its quotations, never words; Kalamu puts each
quotation back from its number as the part kept it, so this step can group, order and leave out
quotations but neither change nor add one, and a number it does not know is left out and
counted. The dialog says so beside the cost, *This interview is long: it will be read in 3
parts, then brought together*, the cost counting every part and the step after them; the review
says *it was read in 3 parts* in one line above the answers. A part that could not be read
leaves the others brought together and is named by its minutes, *The part from 01:02:10 to
01:20:00 could not be read: the answers leave it out*, with *Read it again*, which
sends that part alone and brings the parts together again; the files name it where it stands
and `provenance.json` lists the turns read and not read. Each part and the step after them are
pieces, cached and resumed as any: stopping part-way sends no part already read again. A
transcript that fits is read whole in one request, exactly as before. **Only a transcript the
model cannot read even in parts is refused before Start**: one turn of it alone too long (a
lenient measure, so only what surely cannot fit is refused), named in place of the cost, *This
transcript is too long for Gemma 4 E4B: about 12,000 words, where it reads about 11,000 at
once*, with Start disabled until another model is chosen under *More choices*; the engine
refuses such a job when it is created, before anything is sent, and New job names the text
above Start, which stays off. Any other analysis sends each text whole, so a text longer than
the model reads at once is refused and named the same way (*long-text.txt is too long for
Gemma 4 E2B: about 48,000 words, where it reads about 11,000 at once*). A model the catalogue gives no limit is left to its provider's own refusal
([decision](decisions/2026-11-20-interview-windows-guide-themes.md)). **The researcher's own themes or interview
guide.** Under *More choices*, never on the default path, a box takes the researcher's own
themes or interview guide, one per line. They are sent with the question (and so enter the
cache key, another guide being another analysis), and kept with a description kept for the
next interviews. Each theme of the answer says where it comes from, *The researcher's guide*
or *The interview*, shown on its card in the interface language and written in every file;
a theme of the guide the interview does not take up is listed apart, under *Guide themes not
found*, rather than backed with weak quotations. The guide is recorded with the set-up's
options in `provenance.json`. **A quotation added by the
researcher.** A passage selected in the transcript beside the answers has, from its menu (a
right click, the menu key or Shift+F10), one action, *Add as a quotation*, listing the entries
it can go to, then *New entry with this passage…*; Kalamu finds the passage in the text,
over up to six turns in a row, its speaker and time its turns', and keeps it in the
researcher's corrections, the model's answer unchanged. It is marked as theirs, in their
blue rule and *Added by you*, removed as any quotation and taken back from its toast, and
written in every file as added by the researcher. A correction holding one is kept only
while the text holds it there, exactly. **A research description is kept with a
prompt.** Under the box, *Keep this for my next interviews* saves what was typed, under a
name, as a prompt of the researcher's own: the interview prompt with the description. Once
one is kept, the dialog lists them above the box, the last one used chosen, beside *A new
description*; someone who has kept none sees the one box as before. In Prompts, an analysis
prompt whose entries quote the text has the same box, *What is your research about?*, so a
copy of the interview prompt written there is offered by the dialog too. The description is
sent as one typed would be, so the same words cost nothing twice whichever way they came,
and one typed for a job replaces the prompt's
([decision](decisions/2026-11-19-interview-analysis-design.md),
[#38](https://github.com/fmadore/Kalamu/issues/38)).

**For qualitative analysis software.** The job page of an analysis that quotes the text offers
*Export as a REFI-QDA project…*, under *For NVivo, MAXQDA or ATLAS.ti*: a `.qdpx` file, the
open exchange those programs import, with each document's text as the analysis read it and
each quotation of the corrected answers as a passage coded under one code named for the
analysis, then the field, then the entry. Positions are the anchors', in code points, moved
with the line breaks where the file writes them otherwise, and a quotation is written only where
the text holds its words. Each passage says whether the model proposed it and the researcher
checked it, or the researcher added it; each document's description names the model and the
prompt. Made from what is stored; nothing is sent
([decision](decisions/2026-12-01-refi-qda-export.md),
[#285](https://github.com/fmadore/Kalamu/issues/285)). Across an entire project, **Themes** builds
a reconciled Case × Theme matrix using dictionary labels (keeping absent guide themes apart),
exposes whole-project REFI-QDA export (every document, one that no analysis read with its text
alone; `Variables`, `Cases`, `Notes` from analytic memos, and collection/tag `Sets`). Either
export names the documents it leaves out, and why: no answer from the analysis, nothing read into
text yet, read more than once with no reading preferred, or a file changed since or that can no
longer be read ([decision](decisions/2026-12-26-eight-faults-a-second-audit-found.md)).
Interviews also have five specialist presets alongside optional counter-reading
passes, speaker roles, quotations over several turns, entries the researcher adds
(`CitedEdit::AddEntry`), fieldwork metadata, pseudonymised copy analysis/indirect-identifier checks
(respecting *Keep on this computer*), and verified cross-interview syntheses and next-interview
briefs through `Engine` ([decision](decisions/2026-12-13-anthropological-interview-analysis.md)).

**Documents read against a research question.** A researcher with 400 scanned pages or 150
articles already read into text asks which of them speak of their question, why, and where.
In a project, the documents chosen offer *Which of these speak of my question?*: one box, *Your
research question*, and one button; how many documents will be read and which are left out
(nothing read into text yet; read more than once with no reading preferred, never chosen for
the researcher) are said under it, with the model and the estimated cost, another model and the
language of the answer under *More choices*. Each document is read in its corrected text,
frozen as *Use this text* freezes it: the preferred, or the only, correction, extraction or
transcription, else a text file's own words; a translation is not, its passages not being the
document's words. The default prompt *Does it speak of my question?* answers, for each
document, its relevance (*Relevant*, *Partly relevant*, *Not relevant* or *Unsure*, which the
prompt tells the model is an honest answer), a reason in a sentence or two, and up to three
passages, entries that quote the text as an interview's do: a page's paragraphs are its
numbered passages, each passage kept only when found word for word, with its page; a document
that does not speak of the question has none, and none is invented to fill the list. It is an
analysis job like any other, resumable, cached for the same question, costed; its prompt is
also offered in New job. **A long document is read in parts**, as a long interview is: its
numbered passages cut at whole passages, each part told it holds passages (a document is never
described to the model as words said), the parts brought together by the same step, which is
sent each quotation with its page; the screening prompt tells that step that the whole
document is *Relevant* if any part read is, *Partly relevant* if any part is, *Unsure* if any
part is, and *Not relevant* only if every part read is. Its passages keep their pages, the cost
before Start counts every part, and a part not read is named by its pages, *Pages 4 to 7 could
not be read*. Only a document one passage of which the model cannot read even alone is left out,
named in the dialog with the others left out, *Left out, too long for Gemma 4 E4B even read in
parts*, and the job reads the rest; the cost said is theirs. **The question is kept with the
project**: analyses that asked the same question with the same prompt and model are one, a
document's newest answer counting, the same prompt being the prompt as each run froze it (a
question asked under a preset edited since is a group of its own, followed in the filter by
*first asked* and the date it was first asked, and the dialog asking it again says the prompt
has changed); once documents have been added since, one line under the
table's filters says *3 documents have not been read against “…” yet* with *Read the new
documents against this question*; a document whose answer was read in a text read again since
(another reading preferred, or a text file corrected by a model, not a correction by hand) is
said on the same line, *its answer is for the earlier text*, and the button then reads *Read
them against this question*. It opens the same dialog over those documents alone with the
question, the model and the languages it was asked with, so only they are paid for, and their
answers join the others in the filter, the rows and the table exported
([decision](decisions/2026-11-20-research-question-screening.md),
[decision](decisions/2026-11-20-screening-long-documents-rows-question.md),
[decision](decisions/2026-11-23-answers-grouped-by-frozen-prompt.md),
[#51](https://github.com/fmadore/Kalamu/issues/51)).

**Answers with the passages that show them.** A question of the researcher's own can ask for the
words its answer rests on: *Answer with supporting passages*, a kind of answer in the field editor,
for one answer (the central argument) or several, at most so many (the sources used). It is the
same entry that quotes the text, its answer first and its passages under it. **A match verifies
wording only**: Kalamu says that the words are in the text and where, never that they support the
answer.
- **In the review**, the researcher reads the passages, corrects an answer that says more than they
  do, and presses *Confirm*, which a later change of either takes back. An answer none of whose
  passages is in the text is listed after the others with the words the model gave, and *Put back*
  keeps it, for a passage to be added. A passage whose words stand in several places, the model not
  having said which, and one whose text was corrected since the analysis, say so. *To check* gathers
  such answers across a project as *Passages to check*.
- **The ready-made *Evidence for a literature review*** asks a publication's central argument, the
  sources it used or only discusses, its findings and whether they are its own or reported, and its
  limitations: an article that debates surveys and rests on interviews, or a review crediting its
  author with another's finding, shows the mistake beside the passage.
- **In the files**, the table of quotations has one row for each answer and passage, with
  identifiers that stay the same, the citation key, the page or time, whose answer it is and what
  was reviewed; a second table lists the answers no passage shows and the parts not read
  ([formats](formats.md#an-analysis-that-quotes-its-text)).
- ([decision](decisions/2026-12-28-answers-with-their-passages.md),
  [#670](https://github.com/fmadore/Kalamu/issues/670)).

**The works a publication cites.** *Extract bibliographic references* reads the bibliography of an article, a book
or a thesis into one reference for each work, which the researcher checks beside its page and takes into Zotero,
EndNote or LaTeX. It is a set of [records](#prompts-and-analyses) whose columns say which part of a reference they
hold; the review, the files and *To check* go by those parts, so a prompt of the researcher's own with such columns
is read the same way.
- **Only the pages chosen are read.** *Read only the bibliographies* looks for them in the text each file has: a
  heading, in the languages Kalamu knows one in, then the pages after it that are dense in years. No model is asked.
  What it finds is a proposal, shown beside each file and changed with *Choose pages…* (`24-31, 60`), which every
  task that reads a file page by page offers. A file with no text says so, and every page is read unless some are
  chosen. The estimate counts the pages chosen.
- **A reference cut by a page break is one.** Each page is sent with the last reference of the page before, so the
  pages of a file are read in order. A text, Word, LibreOffice, RTF or HTML file, which marks no pages, is read in
  passages the same way, and a reference then names its passage; an EPUB is read chapter by chapter, and a reference
  names its chapter.
- **Only what is printed.** Nothing is looked up or completed. A dash for a repeated author stays a dash, with the
  names it stands for beside it, marked as inferred.
- **What is worth a look is said, with why**: a part missing that such a work has, a part whose words are not
  printed, a DOI or an ISBN that is not one, two references that may have been read as one, a number of the list
  skipped, a page before or after that was not read, the model's own doubt. A reason goes when what it is about is
  corrected. F and Shift+F go from one such reference to the next, over the whole document.
- **In the review**, a part is corrected where it stands; a reference is marked as checked, left out of the files,
  joined to the one before, split in two, added or removed. Each change is a layer over the model's rows. A page
  without a reference says so, and one that could not be read is never taken for it.
- **In the files**: BibTeX, RIS and CSL JSON hold the references as corrected, without those left out. A table
  beside them has every one, with the publication that cites it, its page, the words printed and the reasons. A
  citation key joins the two, and stays the same whatever is corrected. *References*, on the job's page, writes one
  file for the whole job and says how many it holds, how many are still to check and what the format had no place
  for ([formats](formats.md#references)).
- A project's *To check* lists such pages as *References to check*.
- Works cited in notes alone, the same work met in two publications and a look-up in a library's catalogue are not
  part of this version
  ([decision](decisions/2026-12-28-the-works-a-publication-cites.md),
  [#664](https://github.com/fmadore/Kalamu/issues/664)).

**Existing text is corrected, not read again.** Many researchers already have machine-read
text, often noisy: the text layer of a PDF from a digital library, a text file downloaded
beside it, or a frozen extraction from an earlier job. *Correct existing text* sends that text,
page by page (or in passages of a few pages for a text file without page markers), with a prompt
that fixes reading errors only and keeps the document's spelling, wording and style; its preset
keeps iwac-ai-pipelines' OCR-correction rules, those for newspapers included. A PDF's own text is
read from where its letters stand on the page, so its words are apart and its Arabic in the order it
is read, whatever the file does
([decision](decisions/2026-12-28-the-text-a-pdf-carries.md)). For a placed
extraction (Tesseract, LightOnOCR-3, Soma-1X Lite or Mistral OCR), frozen snapshots keep each page's boxes so
the correction can still export ALTO XML, PAGE XML and a searchable PDF ([#262](https://github.com/fmadore/Kalamu/issues/262),
[decision](decisions/2026-11-24-correction-keeps-alto.md)): the **OCR correction keeping the
layout** preset sends numbered lines and keeps every line in its place, and ticking **Send each
page’s image alongside its text** (`with_page`) attaches each page's image so a vision model can
check misread words against the scan. The review highlights every change against the original. A
scan with no text layer needs *Extract text* instead. A page with a text that comes back with
nothing, corrected or translated, fails and is not asked again at once; a translation that gives its
text back word for word is kept and pointed out, as the page may be in that language already
([decision](decisions/2026-12-26-a-translation-that-comes-back-empty.md)).

**A text is translated as a task of its own** ([#167](https://github.com/fmadore/Kalamu/issues/167),
[decision](decisions/2026-11-11-translation.md)). *Translate a text* reads what a correction reads
(a PDF's text layer, a text, Word, LibreOffice, RTF, EPUB or HTML file) and, above all, a result's text frozen through *Use
this text in a new job*: an extraction, a transcription or a correction as the researcher left
it. It sends that text page by page, or in passages, and the answer comes back as the one field
of a correction's, so every model that answers in fields and reads text can translate, cloud,
offline or on a server of the researcher's own, with nothing new asked of providers. The job's language is the language translated
into, one only and always chosen: New job and a workflow's step ask for it, a workflow with a
translation step and no language is not saved, and a job without one is refused before
anything is sent. Its preset, *Translation for research*, translates
everything in order, summarising and leaving out nothing; keeps names of people, places and
organisations as written; gives the original beside a culturally specific term; marks an
unsure reading `[word?]`; keeps paragraphs, headings and a transcript's speaker labels and
times exactly; adds no notes of its own; and, since the source may be machine-read, translates
what is meant where a misreading is obvious and never invents. The translation follows the
layout of the text it reads, so it offers no choice of lines. It is a result of its own, never
replacing the source, written as `<name>.translated.<code>` in the formats of a correction but
those that place text on a page, and as SRT and WebVTT when it is of a transcript with times; the
review shows each page of the source beside its translation (for a PDF, its page or, at a click,
the text the model read), which is corrected as any text is,
with no differences view between two languages. Its text yields a text: it can be analysed, or
read by a later workflow step.

A translation can be given a glossary, one term a line with its spellings and the translation
to use, typed in New job or filled from the project's dictionary, whose entries carry a
translation per language. Each page is sent only the terms its text holds, found as pseudonyms
are (whole words; capitals, accents, line breaks, a hyphen at a line's end and a note's number set
aside), and its cache key and its record carry those alone: a term changed has only the pages that
hold it translated again, and a page that holds none is sent, keyed and recorded as if there were
no glossary. One glossary serves every set-up compared in New job. The estimate does not count the
few words it adds to a page
([decision](decisions/2026-12-23-finishing-shipped-features.md)).

A translation is looked at beside its original, on the computer
([#679](https://github.com/fmadore/Kalamu/issues/679),
[decision](decisions/2026-12-29-a-translation-looked-at-beside-its-original.md)). Each page or part, as
the researcher left it, is compared with the text it was made from, and four things are worth reading
again: paragraphs that nothing seems to translate; a number the translating passage does not hold, with
those it has instead; a term of the glossary sent with the page whose translation is nowhere on it, however
inflected; a page much shorter or longer than is usual between the two texts. Numbers are compared
whatever script, separators or order of a date they are written in, and those below 13, often written in
words, are left alone; where a translation writes many of the others in words too, as into Yoruba or Dyula,
only one that another number stands for is told. No model is asked, nothing is sent and the translation is never changed. The words
are always that a passage is *to read again*, never that it is wrong; what is not listed is said not to be
vouched for. The researcher finds a passage right, or corrects it: either way it leaves the list, and comes
back once the passage or its translation changes. A page whose original cannot be read any more, or has
changed since, is said not to be compared. Translations made before are looked at too.

A transcript translated in Kalamu keeps its times. When a transcript whose every part has its
times is sent on with *Use this text in a new job*, its timed lines are kept with the frozen
text. The translation sends them as numbered lines, never their times or speakers, only a blank
line where another person speaks, or where the speaker pauses in a transcript without full stops.
It takes an answer only when every line comes back once; an answer that does not is asked for
again, and the passage fails with the reason if it never does. Each translated line takes the time
and speaker of the line it translates, and the translation is written as SRT and WebVTT in the
language translated into. A correction keeps the times while it keeps one paragraph per line;
one that joins or splits lines loses them, and subtitles are then refused with the reason
rather than written with shifted times. A translation of any other text, or one made before
lines were kept, has no times and is offered no subtitles. Economy mode sends these passages at
once, not in a batch, since a batch's answers are not checked line by line.

**A quick decision sorts files before anyone reads them**
([#494](https://github.com/fmadore/Kalamu/issues/494),
[types](decisions/2026-12-16-quick-decision-types.md),
[Gemini](decisions/2026-12-17-quick-decision-gemini.md)). A researcher with a box of several
thousand scans asks each one the same few closed questions (*Is this page handwritten?*, *What
kind of document is it?*, *How legible is it?*) and a decision model answers with probabilities
rather than text, for a small fraction of what reading the pages costs. The questions are a
**question set**, made and saved under **Prompts › Question sets** or with `kalamu-cli
questions`: a yes or no (with what each means, where the question does not say), one choice
among 2 to 255 named options, or a scale of 2 to 10 described levels, ten being the most every
decision model takes. Each question has a name for exports, given from its text and kept when
the text is reworded, which the model never sees. New job's *Quick decision* asks for the files,
a saved set and, among its further options, a level of detail (low, medium, high: the tokens a
page costs double at each step; a video costs the same at low and medium, about three times as
much at high); the command line's `run` takes the same, from a saved set or a
file. The first model is Google's Gemini Decision 2, through its Decisions API: one request per
picture, per PDF page (its picture alone, not its text layer, which Google would otherwise read
and bill too) or per text, never in a batch, billed for what it reads and nothing for its
answer. What is stored is the probabilities alone; the answer shown and how sure it is are
worked out by Kalamu the same way for every model, since providers' own confidence figures do
not mean the same thing. A file of several pages is combined when read: for a yes or no, the
page most likely to say yes, named beside the answer and never presented as a probability for
the whole file; for a choice or a scale, the mean of its pages. The results are a table, one row
per file, sorted by any answer or probability, each row opening the file's pages; they export
as CSV, an Excel workbook and JSON with every probability. Adding or removing a question
shifts the other answers slightly, so a threshold belongs to a set as it stood and to the
model's version. There is no text to correct, so the review's corrections do not apply; the
cache, resuming, the spending ceiling, the consent before sending and the refusal for a project
kept on this computer are those of every job.

**Its answers sort the files** ([decision](decisions/2026-12-17-quick-decision-sort.md)). Beside
the table, *Sort and decide* lays a job's files out as thumbnails ordered by one question's
answer: a yes or no by its probability of yes (for a file of several pages, the page most likely
to say yes) or, when what is wanted is the no, of no, a choice by the probability of one
option the researcher picks, a scale by its mean level. Two thresholds put each file in
one of three groups: kept at or above the upper one, set aside below the lower one, and
between them to check by hand, with the count of each group following the thresholds as
they move. Several questions sort the files together, each with its own thresholds and
its own counts ([decision](decisions/2026-12-30-screening-from-a-script.md)):
a file is kept when every question keeps it and set aside as soon as one does, or, as the
researcher chooses, kept as soon as one keeps it and set aside when every one does; the rest is
to check. A file with no answer is always to check, and so is one with pages not yet read unless
what was read already settles it (for a yes or no, a page that says yes). The researcher
can decide any file themself, then **Apply**: after a confirmation that gives the
counts, the kept and set-aside files that are documents of a project receive the *Kept*
and *Set aside* tags a screening uses, so *Filtered by an answer*, the exports and a
follow-up job on the kept files work as after a screening. A decision given by
hand is not overwritten by a later application unless asked. Each application writes a memo on
the job: each question, its option and its thresholds, how they go together, the counts, the
date, the model and the documents decided, for a methods section. A threshold
belongs to the question set and the model as they stood; answers from more than one exact model in a
job are said so before applying. Applying sends nothing, so a project kept on this computer can be
sorted. A job whose files are in no project shows the groups and their counts and says to add
the job to a project first. The rule is written once, in `core` and `projects`, and
`kalamu-cli decide` applies it with the same thresholds, `--dry-run` for the counts alone and
`--list` for one group's files, written with `--out` for another command to read.

The thresholds are checked on a sample the researcher decides
([23 December](decisions/2026-12-23-finishing-shipped-features.md),
[2 January](decisions/2027-01-02-quick-decision-calibration.md)): fifty files, or as many as they choose, taken at even steps along
the files' order by value, shown without the model's answer, and kept or set aside by hand as any
file is. Kalamu then says how many each threshold gets right, how high the share of wrong ones may
be among all the files (the upper end of Wilson's 95 % interval, never the plain share of a small
sample), and which thresholds leave the fewest files to check within the share of wrong ones
accepted — one pair for a single question, or one pair per criterion when several questions sort
together. The sample is the same each time, so nothing more is stored than the decisions; a memo
written on applying records what it showed. Sorted by several questions, each file is decided for
what they look for together, as a document carries one decision, and the sample stays the same at
any thresholds. Two people can decide the same sample blindly by exporting a blank CSV (carrying no
probabilities) or their hand decisions and comparing against a colleague's CSV or TSV file: Kalamu
computes exact agreement, Cohen's kappa (through `core`'s shared formula), the 2×2 counts and
every disagreement, and records inter-rater agreement in the memo on applying. `kalamu-cli
calibrate` and `decide --sample --compare-with` do the same.

**On a server of the researcher's own**
([decision](decisions/2026-12-17-quick-decision-own-server.md)). A quick decision also runs on
a decision model of a server the researcher added, through `POST /v1/systemone`: llama.cpp's
server from 1.2.0 and Ollama from 0.35.0, which speak one schema and differ only in how a
picture is given (a data URL for llama.cpp, bare base64 for Ollama). The model earns the task
in a trial, as every task of such a server is earned: when the server's listing marks a model
as a decision model, Kalamu asks it about a short invented letter (is it a letter, what kind)
and, if it reads pictures, about a bundled picture of a number, and offers it for quick
decisions on texts, or on texts, pictures and pages, only for what it answered correctly. The
listing chooses which models are tried and grants nothing. A server saved before this is
offered nothing until its model is tried again (*Try again*, `kalamu-cli servers try`). Texts,
pictures and PDF pages are read; a PDF page is drawn as a picture at the model's *Largest side
of a picture*, never sent as a PDF nor with its text layer; recordings and videos are refused
before anything is sent. A request takes up to 64 questions (Ollama's limit, which Kalamu also
keeps for llama.cpp, whose server states none); a longer set is refused when the job is made.
There are no levels of detail and no price unless the researcher gave the server one. The
answers are read as probabilities alone, by the reader Gemini's answers go through; a server's
own chosen label, score and confidence are never kept, since the two servers do not measure
confidence the same way. The engine runs it through the `Provider` trait like any other, with
its retries, pace, cache, resume and the exact model where the server gives a digest. A project
kept on this computer may use a server on this computer and is refused one on the network or
behind *This address leads to another computer*. Both shells offer it by the same code: New job
lists the server's decision models beside Gemini Decision 2, and `kalamu-cli run` takes them by
the same flags.

**Offline** ([decision](decisions/2026-12-17-quick-decision-offline.md)). A quick decision also
runs on this computer with Liquid AI's d1-2B (texts, pictures and PDF pages; about 2.05 GB) and
d1-Omni-2B (adding audio recordings in pieces of up to 4 minutes; about 2.17 GB), which the
researcher downloads in Settings › Offline models or with `kalamu-cli offline download d1-2b` /
`d1-omni-2b` (two files each from Liquid AI's repositories on Hugging Face, pinned by revision
and SHA-256). Kalamu runs them through llama.cpp's server, shipped beside the app's other
llama.cpp programs: started for a job on `127.0.0.1` alone, on a port the system chooses, with a
key passed via `LLAMA_API_KEY`, `--offline`, and no chat page; asked at `POST /v1/systemone`;
kept loaded while the job's pieces need it and ended after three minutes without a request, when
the job is stopped, or when Kalamu ends, however it ends. A text of more than about 4,000 words is
refused when the job is made, since a request must fit the server's batch (8,192 tokens); a
request takes up to 64 questions. d1-Omni-2B is strong on sound events and spoken-language
identification but loses much of its accuracy on long spoken passages (especially outside
Latin-script languages), so d1-2B stays the default for texts and pictures, and Gemini Decision 2
is recommended for spoken content, video files (sent whole, up to 50 MB) and YouTube links. The
answers are probabilities alone, read by the rule every decision model's answers go through
(`core::decision::system_one`); each result records the model file's SHA-256 as the exact model.
Both cost nothing and a project kept on this computer may use them. Both are offered as preview
until their answers have been checked on real material.

**d1-2B is the first model Kalamu offers that is not under a free licence.** Liquid AI
publishes it under the LFM Open License v1.0: use is free for research, teaching and other
non-commercial work; commercial use is licensed only to people and organisations whose annual
revenue, affiliates included, is under 10 million US dollars; a qualified non-profit's
non-commercial or research use has no such limit. Two rules follow. Kalamu never distributes
the weights: no installer, package or release carries them, and they are downloaded by the
researcher from Liquid AI's repository. And the download window and `kalamu-cli offline` name
the licence, link to it, and say its limit in plain words before the download, for each
researcher to judge their own case, whatever Kalamu's own standing. The licence rules of this
specification otherwise stand: everything Kalamu ships is under a free licence.

**Recordings, video files and YouTube links** (#494 step 6). Google's Gemini Decision 2 also
reads audio recordings (split at pauses into pieces of up to 20 minutes), video files (sent
whole inline, up to 50 MB, since Kalamu's bundled FFmpeg is audio-only), and public YouTube links
(from *Read a YouTube video* › *Closed questions* or `kalamu-cli run --task quick_decision`).
Offline, `d1-Omni-2B` handles audio recordings in pieces of up to 4 minutes.

**NVIDIA Nemotron 3.5 Decision 8B** ([#549](https://github.com/fmadore/Kalamu/issues/549),
[decision](decisions/2026-12-21-nemotron-3-5-decision-8b.md)). Beside Liquid AI's 2B models, Kalamu
offers `nemotron-3.5-decision-8b` (`ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF`, `Q4_K_M`,
5.8 GB single-file GGUF, pinned by commit and SHA-256, upstream permissive OpenMDW-1.1 licence) for
text-only offline quick decisions on 16 GB+ computers (~7.5 GB working memory, up to ~4,000 words /
6,000 input tokens per document, up to 64 questions), running natively inside the bundled
`llama-server` (`ggml-org/llama.cpp#33620`) without `--mmproj`. Because OpenMDW-1.1 is
permissive, the non-free `LFM Open License v1.0` download notice applies only to `d1-2b` and
`d1-omni-2b`.

## Choosing and starting a job

- **One file or a whole folder.** Choose files from the PC or drop a folder; the app reads a
  few of them at a time, shows progress, and picks up where it stopped after an interruption. Files
  the task chosen does not read, and folders holding none it reads, are named rather than
  dropped unseen, with the task that reads them offered instead. The file picker offers
  the current task's formats and *All supported files*. Files and the drop hint precede
  the task catalogue. Choosing a suggested task is explicit and never starts a job.
- **Several images, one document** ([#52](https://github.com/fmadore/Kalamu/issues/52),
  [decision](decisions/2026-11-11-ordered-image-documents.md)). With two images or more, an
  extraction, a table of contents or an analysis with one row per entry asks whether
  they are separate documents (as before) or the pages of one: the photographs of a
  letter, a register, an archival file. As one, the document is named (the folder's name
  unless changed; the name of its result files, kept to what Windows and macOS both
  accept) and its pages are put in the natural order of their names: numbers read
  as numbers (page 2 before page 10, `p001` with `p9`), capitals ignored, spaces, `_`, `-` and
  `.` taken alike, digits of other scripts compared as letters. Numbers that skip or repeat in
  the names are pointed out beside their page, never fixed. Pages move with buttons, which the
  keyboard reaches, or by dragging. Each page keeps its identity, its file's path and content,
  apart from its place: it is read under its own file's fingerprint, so a page moved, or read
  alone in another job, is never read again, while a table of contents combines its pages again
  in their new order. The order and the files are kept with the job, after a restart too; the
  images are never copied, moved or changed, and a page whose file was moved, deleted or
  replaced since fails alone, named, the others read. The document is read page by page as a
  PDF is, with the same sample of pages; its pages go one per call. Any other analysis reads each
  image as a document of its own. Each page can be given a label of its own beside its
  file (`f. 12v`, `p. iii`, `plate 4`), and the pages after one numbered from its label
  (folios recto then verso, numbers, Roman figures), with Undo; the labels are kept with the
  job, read nothing again, name the pages in the review (*Page 3 · f. 12v*) and in the markers
  of the text, Markdown and Word files, and go beside the page's number where a program reads
  it (a `page_label` column and field, ALTO's `PRINTED_IMG_NR`, a PAGE XML `MetadataItem`), never
  in an id or a file name ([formats](formats.md)). Reordering a job already made and pairing
  existing transcriptions with the scans come later.
- **Choice of provider.** Google Gemini, OpenAI, Anthropic Claude, Mistral, offline
  speech models (Whisper, Cohere Transcribe 2, GigaAM, Omnilingual ASR), Tesseract, OCR
  models and language models, and any server of the researcher's own the researcher
  adds: Ollama, or a server that speaks like OpenAI's, OpenRouter's open-weights
  models included (see [A server of the researcher's own](#a-server-of-the-researchers-own)).
  The app shows only the providers and models that can handle the chosen task: Claude, for
  instance, reads documents but does not accept audio.
- **Language choice with auto-detect.** Extraction and transcription list only the languages
  the chosen model supports, with *Detect automatically* as the default; several can be chosen for
  material that mixes languages (French and Mooré, say). Tesseract cannot detect one: its
  languages are chosen, and their data downloaded once in Settings › Offline models. Where a
  provider publishes no list that Kalamu could check (GPT Transcribe, Voxtral), every language is
  offered and the model's description says what is known. New job says when a model's API takes
  fewer than were chosen: Whisper, Cohere Transcribe 2, GigaAM, Voxtral and OpenAI's diarizing
  model take one, so with several they detect the language (Voxtral takes it with
  speakers and times too, and is asked to say the language it detected when none is given);
  OpenAI's speech-to-text takes only two-letter codes and the few longer ones OpenAI documents
  (`yue`, `zh-tw`), Voxtral only two-letter codes, so Mooré is not passed on
  ([decision](decisions/2026-12-02-mistral-after-the-audit.md)), and Gemini Transcribe 1 receives
  every regional BCP-47 variant Google documents for each chosen language (for example `fr-FR` and
  `fr-CA` for French, or `en-US`, `en-AU`, `en-GB` and `en-IN` for English). The catalogue records this per
  model (`language_hints`, `two_letter_codes`, `language_codes`). Analyses and tables of contents have
  an answer language instead, by default the document's own and then said outright so that a
  model reading English instructions does not drift into English; names and titles stay as the
  document spells them, and a table of contents' entries are combined in one language. A
  translation's language is the one it translates into, and has no default: it is chosen.
- **Pages per call.** A text extraction sends a PDF one page at a time, or several pages, or
  as many as the model can write in one answer, so it sees an article that runs over the next
  page. Each page is still reviewed, corrected and exported on its own: the model marks where
  each page begins, and a page it leaves out or cuts short is read again alone
  ([decision](decisions/2026-11-01-pages-per-call.md)). A prompt marked *Pages full of text*
  (the newspaper default, and any the researcher marks) sends fewer pages together.
- **How much the model thinks.** For a model that reasons, *Thinking* offers the levels its
  provider documents, set to a suggestion: the lowest for reading pages and recordings, `low`
  for analyses. More thinking can help a hard hand or an analysis, and costs more. Every answer
  may use the whole output the model is documented to give
  ([decision](decisions/2026-11-01-output-limits-and-reasoning.md)).
- **Current models.** The latest models for each task, updated as better ones appear (see
  [Keeping models current](#keeping-models-current)). Very expensive models carry a note that
  they are most likely more than the task needs.
- **Estimated cost before starting**, from file length (for a word processor's file, that of its text) and the
  provider's published prices; a
  server of the researcher's own has a price only where the researcher gave its model one;
  otherwise its jobs read as nothing to pay when it is on this computer, as Kalamu's own
  engines do, and as not priced when it is on the network, which may charge.
- **A ceiling, and a stop past the estimate.** *Stop at (USD)*, under the estimate at Start,
  filled with the default from Settings › Spending, empty for none; a job started any other way
  (a workflow's steps, the rest of a sample) takes the default. Once the job's cost over all its
  runs reaches it, nothing more is sent nor opened: the job pauses as a pause does, the calls
  already sent stored and paid, a batch already sent paid when it comes back. Short of it, a
  call waits while it and the calls in flight are estimated to pass it together, so a job passes
  its ceiling by one call sent alone at most, and by what calls cost past their estimates; the
  margin past the estimate and the month's ceiling are counted the same way. In economy mode a
  batch is paid only when it comes back, so the pieces it holds are counted as in flight until
  then: a batch holds only what the ceilings leave room for, and the rest goes once it is back
  and its real cost known. Until the ceiling
  is reached, the job's page shows it under what it has spent; once it is reached, the page says why
  and resumes it with a higher ceiling or none. A job whose cost passes its estimate by half as
  much again, and at least ten cents more, pauses too, and Resume lets it go on without pausing
  for it again (on by default, in Settings › Spending). The ceiling, the estimate and why the job
  waits are kept in the job database, so a job resumed after a restart never runs past either
  ([decision](decisions/2026-11-28-spending.md)). *Stop all work in a month at (USD)*, in
  Settings › Spending, empty for none, is a ceiling for the calendar month in the computer's
  time zone: once the ledger's priced lines of the month (every job's, the search by meaning's,
  the review's, an answer from passages'), with what other jobs' batches still out are estimated
  to cost, reach it, every job pauses before its next paid call,
  its page saying what the month cost and resuming it with a higher monthly ceiling or none,
  which changes the setting; a job whose models all cost nothing goes on. A preparation for the search by meaning stops between two batches,
  keeping what it embedded, and an answer from passages, a question of the search by meaning and
  the review's requests (a passage, a region) are refused before they are sent, unless their
  model costs nothing.
- **What was spent, month by month.** Every paid call or batch answer is a line of a ledger in
  the job database: its date, provider, model, job and project, tokens and the price applied,
  kept after the job or project is deleted and never following a later price list. Settings ›
  Spending shows it by month, provider and project for a year or every year, what had no price
  counted apart: on this computer (an engine inside Kalamu, a server of the researcher's own
  there given none), with nothing to pay, and not priced (a server of the researcher's own on
  the network given none), never added in as nothing; and exports the year's lines as an Excel
  workbook with a CSV file beside it. What was spent before
  the ledger was counted at the update from the jobs and projects still held. An answer from the
  cache costs nothing and is not a line. Prices, stored records and spreadsheet exports stay in US
  dollars, as the providers set them. In Settings › Spending, *Display currency* lets the
  researcher show estimates, spending and ceiling inputs in another currency (`USD`, `EUR`, `GBP`,
  `CAD`, `CHF`, `AUD`) using approximate exchange rates carried in the model catalogue
  (`exchange_rates`, ignored by older builds; no extra network request;
  [decision](decisions/2026-12-21-display-currency.md)).
- **Faster or cheaper.** A job runs at once, page by page, or, for large collections, through
  the provider's batch service at about half the price, with answers within a day. Both costs
  are shown before starting; offline models and those without a batch service run at once
  either way, as do an analysis that cites the text and a transcript translated line by line,
  whose answers are checked as they arrive. One rule decides what goes in a batch, for the run
  and for the estimate, which prices each source by it and says before starting which models
  get no discount, and why
  ([decision](decisions/2026-11-23-economy-estimate-matches-run.md)); Voxtral's recordings go
  in Mistral's batches at the usual price, Mistral stating no discount for audio, and New job
  says so ([decision](decisions/2026-12-02-mistral-after-the-audit.md)). Where providers cache a repeated prompt, the cached part is billed at its lower
  price and the cost shown is the cost charged
  ([decision](decisions/2026-10-27-economy-mode-and-prompt-caching.md)).
- **Pipelines.** A job's settings (task, models, prompts or analysis, languages, line breaks,
  formats, destination) can be saved under a name and are listed at the top of New job; one
  click fills the form for the next batch of files. A pipeline can be exported to cite or share:
  a JSON file another Kalamu imports, prompts included, and the same as Markdown for a
  methods section, with each model, the settings its provider sends (reasoning effort, output
  limit, media resolution), the full text of every prompt with the hash its results' provenance
  carries, and the fields of an analysis. The output folder is left out.
- **Workflows.** Pipelines run one after another on the same files
  ([decision](decisions/2026-11-01-workflow-runs.md), [#49](https://github.com/fmadore/Kalamu/issues/49)).
  Each step is a saved pipeline, or a prompt (one Kalamu ships or the researcher's own) on the
  model New job would offer for it; a step of one set-up can take another prompt of its task,
  and keeps its name unless it was still named after the old prompt. Each reads either the
  files or the text of an earlier extraction, transcription, correction or translation step, frozen as the researcher corrected it when the
  step starts; a step that reads one after it, or a table of contents or analysis's answers, is
  refused. A step can stop for a review: the steps that read it wait until the researcher says
  to continue. They also wait when some of its pages could not be read, until those are retried
  or the researcher continues with what was read; nothing else counts as going on. Before starting, Workflows shows what each step sends and to which provider, and
  what the steps that read the files will cost; a step that reads text costs what that text
  holds, known once it is read, and a step that runs on this PC followed by one that sends its
  text to the cloud is pointed out. Each step is an ordinary job, with its progress, files,
  review and provenance (which names the run, the workflow's version and the go-ahead given).
  Starting freezes the steps and their prompts, so saving the workflow again (a new version)
  or editing a prompt never changes a run already started; running again pays only for steps
  whose model, prompt or text changed. Corrections belong to the job they were made in, so a
  new run starts from the models' text: a step that read corrected text reads it uncorrected,
  and is paid for again (*Use this text in a new job* goes on from the corrected text). A
  step that could not start, for want of any text read, starts once its input is. A workflow is exported and imported like a pipeline,
  and a run can start from a project's selection, its jobs tied to the documents.
- **The simplest workflow needs no building.** The last section of New job, *Then*, offers to
  analyse the text once it is read (an extraction, a transcription, a correction or a translation), by default
  after the researcher has checked it; nothing is sent for the analysis before they continue.
  Ready-made examples (letters, interviews, a digital library's text, documents in another
  language read, translated and summarised) open in Workflows on the models the researcher has
  keys for, the translating one asking for the language to translate into before it is saved, and an animated drawing of the steps, the researcher's
  check among them, shows how each workflow runs.
- **Continuing happens where the researcher already is.** A job that is a workflow's step says
  so on its page and in its review, with what comes next and, when the next step waits for
  them, a *Continue* button; such jobs are listed first in the sidebar, under *For you to
  check*, and the notification says the text is ready to check rather than done.
  A finished job can also carry a separate *For you to check* label, the same words wherever
  a text waits for the researcher. Workflows lists
  active and waiting runs above the examples. A shared example explains prompts,
  pipelines and workflows. A model replacement notice lists all affected steps,
  with each change still chosen on its own step.
- **Works without an API key.** An offline mode keeps the app useful without an account, a key
  or an internet connection, and keeps sensitive material on the PC; so does a server of the
  researcher's own at an address of this computer.
- **Interface in English and French**, with German to follow. All interface text lives in
  translation files (`src/lib/i18n/`), so adding a language needs no code changes. The
  language is chosen in Settings › General; by default it is the first of the system's languages that
  Kalamu has, else English. Prompts, the models' answers and the files Kalamu writes keep their
  own language, and the default prompts stay in English, which the models follow best; their
  names and descriptions are translated, and so are the labels, help and choices of their
  fields wherever the interface shows them (the reviews, New job, the agreement table, a
  project's dictionary and search, the list of what to check). This is for the screen only:
  field keys, the choice values the model answers with and Kalamu stores, results, cache keys
  and provenance stay in English, so switching the language changes nothing stored, and a
  choice corrected in French stores its English value. A text is shown translated only where it
  is, word for word, the default's shipped English, so whatever the researcher wrote in a prompt
  stays as written; Prompts shows the fields as stored, since what is edited there is sent to
  the model. Exports keep the stored English labels, so a table sent to a colleague or read by
  a script does not change language with the interface
  ([decision](decisions/2026-11-20-default-fields-interface-language.md)). The default
  prompts' text itself is translated for reading only: Prompts shows an unmodified default's
  instructions, request and instructions for combining pages in the interface language, read
  only and marked as a translation, the English one click away and the only text edited, saved
  and sent; the marks and choice values the model must write stay in English in it. *Duplicate
  in French* (in the interface's language) makes the researcher's own copy with that text and
  the fields' translated labels and help, sent as written from then on. The text sent, cache
  keys and provenance never depend on the interface language
  ([decision](decisions/2026-12-12-default-prompts-read-in-interface-language.md)). Why a page or part
  failed is stored as its English sentence and, where the failure has one, the id the
  translation files word it from: the job's page, the reviews and the list of what to check say
  it in the interface language, and the files written, `provenance.json` and the log keep the
  English sentence, which a page that failed before ids were kept also shows
  ([decision](decisions/2026-12-12-failed-piece-reason-in-interface-language.md)).

## Interruptions and resuming

A folder of interviews or a 400-page scan can take hours. Closing the app, a crash, a lost
connection, a sleeping laptop or a provider's rate limit must never mean starting again, or
paying twice.

- **Work is saved in small pieces.** Long recordings are split into chunks and PDFs into pages.
  Each finished piece is stored at once in a local job database (SQLite, in the app's data
  folder), so an interruption loses at most the piece in progress.
- **Jobs survive closing the app.** On the next launch, the app lists unfinished jobs and offers
  to resume them. Closing the window during a job asks first, and can keep the job running in
  the background from the notification area (the menu bar on a Mac, where closing the window
  never quits and ⌘Q asks first too). Changes not saved (a correction, a prompt, a workflow)
  are asked about first, as leaving their screen asks, whenever closing the window, quitting or
  restarting would lose them (not when the red button only hides the window on a Mac). Quitting
  pauses the jobs and waits for the pieces already sent, which are paid for, to come back and be
  stored, saying how many; "Quit now" stops waiting. An answer asked for outside a job (a passage
  corrected, a region read again, an answer from the passages found, a synthesis, a brief) is asked
  about and waited for in the same way, whether or not its panel still waits for it. A pause or
  cancel also ends a wait between retries, so no further attempt is sent.
- **Pause finishes the pieces in flight.** Pause starts nothing new (no piece sent or started,
  no retry, no source opened) and lets every piece already being worked on finish and be stored:
  an offline model's page, an answer from a server of the researcher's own and a cloud call
  alike, so no work is thrown away. Meanwhile the job says it is pausing ("Pausing: the pages in
  progress finish first, and are kept…") and Pause becomes *Stop now*, which stops at once the
  work on this computer or on a server of the researcher's own; that piece goes back to pending
  and is done again from its start on resuming. A cloud call already sent always finishes and
  is kept, being paid for. Cancel and quitting stop at once the same way, and a pause Kalamu
  makes itself (a ceiling, a lost connection) is a pause like the researcher's
  ([decision](decisions/2026-12-12-pause-finishes-the-piece-in-flight.md)).
- **Nothing is processed twice.** Results are cached by a fingerprint of the source file plus
  the model, prompt, analysis fields and settings. Re-running a folder skips what was already
  done with the same settings; changing the prompt or model reprocesses only what it affects.
  A file changed on disk since it was added to a job is refused rather than read under its
  old fingerprint, and the first answer stored for a fingerprint is kept, never replaced. A page
  of a document of images has the fingerprint of its own file, wherever it stands. What a model
  reads at most and its longest answer are not in the fingerprint: a text too long is refused,
  never cut, and a model list that raises a limit must not send paid pages again. Only an
  answer cut off at its length limit is read again, by any provider, when the longest answer
  the model would be asked for now is larger than the one it stopped at; the new answer is kept
  beside the first, which earlier jobs keep. Where a provider says what exact model it serves
  under a name (a server of the researcher's own: Ollama's digest), an answer another model
  gave under that name is not served: the piece is read again and kept beside the first, each
  model then served its own answers. An answer that names no model (read before this was kept,
  or by a provider that cannot tell) is still served. An answer that came in a project file serves
  the jobs that came with it and those made from them, never another ([Projects](#projects)). An answer that lost the page's tables, as
  Mistral OCR's did up to 2.2.0, is not served either: the page is read again, once, and kept beside it.
- **Batches outlive the app.** In the cheaper mode, a batch is recorded before it is sent;
  the app can be closed while the provider works, and collects the answers when it opens
  again, without sending anything twice, nor anything new: the rest of the job waits for the
  researcher to resume it. Once a batch's answers are stored, or it is given up on, the
  files it left in the account's storage at the provider (OpenAI's and Mistral's requests,
  answers and errors, and the recordings uploaded for a Mistral transcription batch, named
  from its requests' file) are deleted, by the ids the batch itself names and never from a listing
  of that storage; a Claude batch leaves no file, and is itself deleted at Anthropic once it
  has ended, the same way ([decision](decisions/2026-11-17-page-xml-review-sample-claude-batches.md));
  a Gemini batch above the 20 MB Google takes in one request is uploaded first as a JSON
  Lines file, recorded before the batch is made from it, and that file and the one Google
  writes its answers to are deleted the same way, the upload alone when the batch was never
  made ([decision](decisions/2026-11-18-gemini-file-batches-set-aside-far-apart-names-resume.md)),
  and then the Gemini batch itself, inline or not, which holds an inline batch's answers
  ([decision](decisions/2026-12-02-gemini-after-the-audit.md)); the ids are recorded first, so a crash in between, or a job deleted
  meanwhile, is finished at the next launch. A deleting that fails never touches the job: it
  is tried again at later launches, five times, then left and recorded as left
  ([decision](decisions/2026-11-15-records-regions-batch-files.md)).
- **A provider's limits hold for all its calls.** Everything sent to one provider (every
  job's pieces, a passage asked about or a region read again from the review, the search by
  meaning's calls) goes at one pace. A wait the provider states holds all of them, not only
  the call refused; a refusal for the rate or an overload widens the spacing between calls,
  and each call that passes narrows it again. A refusal for the rate is waited out without
  counting as an attempt, for up to a quarter of an hour per piece. A limit of requests a
  minute can be set for each cloud provider in Settings › API keys › *More choices*, for an
  account whose tier allows few. A server of the researcher's own is one provider per server.
  Batches are not paced: their limits are the batch service's own
  ([decision](decisions/2026-11-28-a-providers-limits-and-a-lost-connection.md)).
- **A lost connection pauses the job.** A call that could not connect never reached the
  provider and was not billed: it is tried again without counting as an attempt. Three in a
  row to one provider pause the job, its pieces in flight back to pending, and the job says
  why ("Paused by Kalamu"). It resumes on its own once a request to the provider passes again
  (another call's, or a request for the list of models, asked after 15 seconds, then less
  often, at most every two minutes), or when the researcher resumes it; pausing it keeps it
  paused. A job waiting for a batch is not paused: a poll that cannot connect is asked again
  and never counts towards giving the batch up. A connection gone silent mid-call is found by
  TCP keep-alive within about a minute, while a slow model may think for minutes. While a job
  runs at once, the app and `kalamu-cli` keep the computer from sleeping (a power request on
  Windows, an assertion on a Mac, a systemd inhibitor on Linux); a job waiting for a batch keeps
  nothing awake.
- **A model not downloaded holds the job, and Start before it.** New job and the other forms
  start an offline engine on a model that is downloaded, say "not downloaded" after the name of
  one that is not, keep Start off with a way to Settings › Offline models while one is chosen,
  and come back to the offline model (and Tesseract's languages) last started for the task. A
  job started without its model is paused before anything is read, saying which model it waits
  for ("Paused by Kalamu"), as is any stopped job whose model is missing; Start goes on once it
  is downloaded (#379).
- **A proxy's answer is the proxy's.** A refusal from a proxy or a firewall in the provider's
  place (a 407, headers that name a proxy, or a 401 or 403 written as a web page for a
  provider that answers in JSON, or a proxy's tunnel that would not open) is said to be the
  proxy's and names the provider not reached; it stops the job as a refused key does, but is
  not called one. The system's proxy is followed; no proxy is set in Kalamu yet.
- **A full disk pauses the job.** Before a job starts, the disk of the data folder must keep
  1 GB free and each disk the job writes its files to 256 MB; short of that, the job is paused
  before anything is sent, saying how much is free. A write that fails for want of space while
  it runs (the job database, a result file, a frozen text) is told by the error's kind, never
  its words, and pauses the job the same way, with the calls in flight finished and kept first;
  Start goes on once space is freed. Wherever else a full disk is met (an export, a project
  file, the search's index), it gets the same one plain message
  ([decision](decisions/2026-11-28-storage.md)).
- **Failures are retried, then reported.** Network errors and answers that break an
  analysis's fields are retried with increasing delays; an answer refused for breaking its
  fields was billed all the same, so it counts in the job's cost and `provenance.json` lists
  it apart. A piece that still fails is marked
  as failed with a readable reason, the rest of the queue continues, and failed pieces can be
  retried later on their own; each failed piece is written to the log with that reason. An
  offline engine that ran short of memory, or of graphics memory (Metal's
  `kIOGPUCommandBufferCallbackErrorOutOfMemory`, Vulkan's `ErrorOutOfDeviceMemory`), is sent
  again once; a second time, the piece fails saying to close other apps, then click *Retry
  failed pages*, and the engine's own line goes to the log. An answer that stops before its end is kept but
  marked as cut off, with why: at the model's length limit, by a filter of the provider's, or
  for another reason it gave. The job's page counts such pieces, the review warns on each in
  the words of its reason, and `provenance.json` lists them, those a filter stopped apart. A piece that still fails does not keep its document from disk:
  the files are written with `[Not read: reason]` in its place, `provenance.json` lists it, and
  retrying it writes them again, whole (a table of contents, which has nothing to write without
  its combined entries, waits for all its pages). A retry or a resume leaves the job's other
  documents alone: one with nothing left to read is not opened, so its original may have been
  moved since, and its files stay as they are, with what the researcher changed in them, unless
  one is missing, could not be written, or is older than what is stored.
- **Exports come from the cache.** Choosing another output format later regenerates the file
  from stored results, without calling the provider again.
- **A job's files stay at hand.** Its page lists the files it wrote that are still on disk,
  after a restart too. Each opens in the app the system has for it (JSON in Notepad on Windows,
  TextEdit on a Mac, which every computer has) or in its folder; only the job's own files can be opened this way. A job can be renamed at any
  time: its name is only a label, as the files it writes are named after their sources.

## Tips and checks for better results

Many disappointing results come from the input, not the model. The app teaches good practice
with short tips where they are relevant, and checks each file before a job starts:

| Problem | Why it matters | Suggested fix |
| --- | --- | --- |
| **Two pages on one PDF page or image** (a spread) | Models read straight across both pages, and page numbers no longer match | Split each spread into two pages |
| **Low resolution** (below about 200 dpi) | Small letters, diacritics and handwriting become guesswork | Rescan; or continue anyway |
| **A page lying on its side** | Models misread it in words that look right (*windshield* for *windscreen*) | Named page by page, a PDF's too; *Turn or crop…* turns an image, and the others on their side with it; a PDF's pages are turned in a PDF editor |
| **Skewed pages, and what lies around them** | Lines are read in the wrong order or skipped | *Turn or crop…* on the image's row: quarter turns, the edges cut, the place where two pages meet moved, kept for the photograph ([decision](decisions/2026-12-02-image-preparation-kept.md)); for a whole folder from a terminal, `run --turn`; straightening is still to come |
| **Blurry, dark or low-contrast photos** | Characters are misread | Retake the photo |
| **The same page photographed twice** (a retake in a reading room) | The page is paid for and reviewed twice, and the blurred take may be the one read | Keep the sharper one, or keep both |
| **A blurred photograph**, beside the others of the batch or on its own | Characters are misread | Leave it out and retake it, or keep it |
| **PDF that already contains text** | Extraction may not be needed | Use the existing text, or extract anyway |
| **Very long or very quiet recordings, long silences** | Transcription drifts or skips quiet speech | Even out the volume; recordings are split at pauses |
| ***Detect automatically* on short or mixed recordings** | Detection is unreliable on little speech | Choose the language(s) explicitly |
| **Several documents in one file, or one document over several files** (analyses) | An analysis reads each file whole, however many pages, and gives it one set of answers, so keywords and names mix or split | One file per document; a tip says so, as it cannot be checked. A file that holds many documents (an issue, an archival file) suits a detailed table of contents |
| **A scan without a text layer** (correction, translation) | There is no text to correct or translate | Extract text instead; the page is reported with that advice |
| **A text file not saved as UTF-8** | Older Windows programs save Western European text as Windows-1252, whose accents are not UTF-8: read as UTF-8, every one of them was lost | Read as Windows-1252, its accents kept, and its row says so, since another language needs the file saved again as UTF-8; UTF-16 is told by its mark. A bibliography file is read the same way. The job keeps how each text was read, which enters its cache keys and `provenance.json`; a job made before that goes on reading its files as it did, since its quotations are places in that text |
| **A text layer that cannot be read** (correction, translation) | Wrong font encoding, words run together, garbled earlier OCR, or letters drawn as vector shapes would be paid for and turned into fluent nonsense | Checked locally per page (replacement or private-use characters, unusual symbols, non-word token share, letters or vowel signs where no word has them, words run together, or dense vector paths without text, by the same rules in every script, with its own marks and signs); names the pages and offers **Extract text** instead |

Checks never block a job: a warning stays on its file's row, and *Start* works all the same (one on
photographs goes once the researcher has said which to keep). Fixes are applied to working copies,
never to the originals, and recorded in `provenance.json`. A photograph turned or cropped with
*Turn or crop…* is checked as it will be read, from its size and its preparation without
decoding it: a spread split at its fold, or kept whole on purpose, is no longer a spread; a page
turned or cropped into a wide one is, and its fix is the dialog's *Two pages side by side*, not
*Split double pages*; a crop that keeps too few pixels is warned about as the low resolution it
leaves, its fix to crop less. The checks are made again whenever a preparation is kept or put
back.

**Photographs checked against each other** (#216). Once photographs are added to New job,
`media` compares them in the order they will be read (the files', or the pages' of the
document they make), on the computer and off the interface's thread; nothing is sent. Each is
decoded once, reduced, and let go. Two neighbours that show the same page (the second laid
over the first, turned, nearer or shifted a little, in other light) are flagged together, and
two pages of one register or printed form, alike in ruling and layout but not in what is
written, are not; a photograph is called blurred against the batch's own sharpness as well as
against a floor, and a blank page never is. Under the later photograph of a pair, the file list
says "IMG_0142 and IMG_0143 look like the same page", shows both side by side, whole and close
up, names the sharper one, and offers *Keep the sharper one* and *Keep both*; a blurred
photograph alone is offered *Keep it* and *Leave it out*. Leaving a photograph out takes it from
this job's list only (and from the order of the pages), never from the disk, with Undo; nothing
is left out without the researcher. Adding photographs checks the batch again; removing one
does not. Leaving New job stops a check still running. PDFs and batches with nothing to say
show nothing new. Method, thresholds and what they were measured on:
[decision](decisions/2026-11-20-duplicate-and-blurred-photographs.md).

**Pages lying on their side** (#607). Once files are added, `media` looks at which way each page's lines
run: photographs as they are checked against each other, then the PDFs' pages and those of images of
several pages, drawn small. The row names the pages and says what turns them, unless they are written from
top to bottom, which Kalamu cannot tell apart; it names nothing it is unsure of, and turns nothing by
itself. Of more than 600 pages, a share spread through each file is looked at, and the row says so. Method,
threshold and what it was measured on: [decision](decisions/2026-12-28-a-page-on-its-side.md).

Under the tasks, a short diagram shows how the chosen task splits the work and puts it back
together, so that a researcher knows what is sent and what comes back:

- **Extract text**: a PDF or images split one piece per page (double pages in two first), each
  page read by the model, joined into one text per file with its page numbers. When a chosen
  model reports where text sits on the page (Tesseract, Mistral OCR, LightOnOCR-3, Soma-1X Lite), its pages are drawn with their
  blocks boxed and a second result follows, joined by a plus rather than an arrow: ALTO XML and
  PAGE XML with each word in its place, and the original PDF with an invisible text layer, for
  PDF files only. With models that return text only (the language models), a note under the
  reading says so, and that they give no searchable PDF, ALTO or PAGE XML. The
  diagram follows the same capability in the catalogue as the formats offered, never the
  provider's name.
- **Analyse texts**: each document read whole, as one piece; the model fills in the prompt's
  fields; one row of answers per document, as in the CSV export.
- **Transcribe audio**: a recording cut at pauses into pieces of 20 minutes at most, the
  last up to a quarter longer rather than leave a scrap (four fifths of a model's limit
  when it is shorter), each transcribed, joined with timestamps; speaker labels may
  differ between pieces. A model may be sent longer pieces when no speakers are
  asked (`max_audio_minutes_without_speakers`) and the pieces are written in Opus; none is today,
  since Gemini Transcribe 1 leaves minutes out of a long one and is sent 12 minutes either way
  ([decision](decisions/2026-12-29-minutes-a-model-leaves-out.md),
  [#687](https://github.com/fmadore/Kalamu/issues/687)). A piece over 15 minutes (or 15 MB) goes to it
  through Google's Files API and is deleted immediately after the answer returns. What one voice says
  on end is cut into lines of 30 seconds at most by the times of its words, where the model gives them.
  Cloud and own-server transcriptions run output
  quality checks without altering the model's text: answers stuck in a repetition loop fail as
  retryable rather than being stored, malformed Mistral answers missing text fail as retryable,
  and missing speaker labels when speakers were requested, empty transcripts or out-of-range
  timestamps attach quality warnings shown in the review view and by `kalamu-cli`. A transcript with
  no words for a minute or more, whatever the model, says from when to when in the review, in *To check*
  and in `kalamu-cli`: the recording is silent there, or the model left out what is said, which only
  listening tells.
  New job's diagram and its note on a recording of more than two hours count the pieces at the
  length the set-ups chosen will be cut at, which the estimate gives (`recording_pieces`).
- **Read a YouTube video**: only the link leaves the PC; Gemini watches the whole video, sound
  and picture, at once; the last stage is a transcript, fields for a description or a summary, or
  a table of probabilities for closed questions.
- **Detailed table of contents**: each page read for its articles or items, their titles marked
  and an article continued overleaf followed; the pages combined by the second model, named;
  a table of entries with their pages and the prompt's fields.
- **Correct existing text**: the text there is, its misreadings marked; one piece per page or
  passage; the model corrects them; every change shown against the original.
- **Translate a text**: the text there is; one piece per page or passage; the model translates
  each, leaving nothing out; each page of the text beside its translation.

Once files are added, it uses them: the first file's name, pages or length, its pieces (counted
by the engine, as for the long-recording check), the chosen model and the prompt's fields. It
plays once (about 2.5 s) when a task is chosen and again on request, never loops, and shows its
last frame at rest and under reduced motion. Its steps are a list of plain sentences, so a
screen reader reads them in order.

## Review view

Checking AI output against the source is what makes results trustworthy, so the review is the
heart of the app (see [DESIGN.md](../DESIGN.md)).

- **Source and result side by side**: the page image on a dark lightbox on the left, the text on
  the right with line numbers in the margin, page navigation, zoom (Ctrl and the wheel or a
  pinch, about the point under the pointer; a double click on a place) with the page moved by
  dragging it, and a strip of pages,
  thumbnails for scans and images, showing which are reviewed. A page of a document of images
  opens its original file from the masthead. The boundary between them can be
  dragged, and the job list folded away (Ctrl B), for more room. On smaller laptops review
  folds the list temporarily. A narrow review opens on the result, with controls to show the
  source, the result, a comparison when open, or all panes together. Switching keeps the same
  page, player, zoom and correction draft. In a short window numbers and review marks take
  the place of thumbnails and zoom controls sit below the scan. A waiting workflow shows the
  step and what follows, with details on request. Approving it remains a separate action from
  marking one page reviewed. Warnings about missing pages stay visible.
- **Markdown read as the formatting it is.** The OCR engines that answer in Markdown (Mistral
  OCR, LightOnOCR-3, GLM-OCR; LightOnOCR-3 takes no instruction to write plain text) keep their
  answer as written, marks and all, in the stored text, the files and the correction editor.
  The review sets a line written as a heading in bold without its `#`, and words between
  emphasis marks (`*` or `_` once, twice for bold) in italics or bold without their marks;
  only marks in pairs that wrap whole words count, so a footnote's asterisk, an underscore
  inside a word or an asterisk beside a space stays as written
  ([decision](decisions/2026-12-12-markdown-emphasis-in-the-review.md)). The Word and TEI
  files set the same words in italics or bold by the same rule, the marks left out; every other
  file keeps them as stored ([decision](decisions/2026-12-13-word-sets-emphasis.md)).
- **A table is a table.** Mistral OCR, LightOnOCR-3 and Soma-1X Lite write a page's tables in HTML. The
  stored text, the correction editor, Markdown and JSON keep it; the review, Word and TEI set a table;
  the text file parts its cells with tabs. A comparison, the error rates and the search read its words
  and never its tags. What is not surely a table stays as written
  ([decision](decisions/2026-12-25-tables-a-model-writes-in-html.md)).
- **An accent joined to its letter.** A model may write `ó` as one character, or as an `o` and a
  mark put over it, both on one page. Its answers, texts and analyses alike, are stored with the
  one character wherever Unicode has it. A letter that takes none of its marks is left as written,
  a choice is the researcher's own words and a quotation the document's. A comparison, the error
  rates, *To check* and the check of a quotation take the two ways as one
  ([decision](decisions/2026-12-24-faults-an-audit-found.md)).
- **Letters from another alphabet named.** A model may write a Cyrillic `а` in a Yoruba word, the Romanian
  `ș` for its `ṣ`, or a lone Arabic digit. For a text read, a transcript or a correction, the page names
  the words that hold letters of an alphabet that none of the job's languages uses, until they are
  corrected or the page is reviewed; `kalamu-cli` names them when a job ends. With the language detected,
  only words that mix alphabets that look alike are named. A quotation, a word list in two languages and
  the signs of a transliteration are not
  ([decision](decisions/2026-12-25-letters-from-another-alphabet.md)).
- **Text regions over the scan** ([#84](https://github.com/fmadore/Kalamu/issues/84), first
  step). For a text extraction, *Show text regions* draws where the engine placed the text:
  blocks, then lines from 175% and words from 350%. Tesseract's are its own; within a block
  Mistral OCR, LightOnOCR-3 or Soma-1X Lite placed whole, lines and words are estimated as ALTO
  estimates them and drawn dashed. The regions are one tab stop, walked in reading order with the
  arrows, each named by its text. A region chosen shows its own text and marks its place in
  the page's text only where that place is certain: by position when the text is the regions'
  words in order, otherwise only where its words stand exactly once in the model's text and
  once in the text shown. A repeated phrase, or words a correction changed, are not marked,
  and the review says why; a click in the text chooses a region only where one was placed. A
  page whose model placed nothing says so and is checked against the whole page. Nothing is
  sent: the regions are read from the stored result. A region's box is given in fractions (0
  to 1) of the width and height of the piece as the review shows it, from its top-left
  corner: the piece as the engines read it, so a PDF page with its own rotation applied, one
  half of a split spread as that half alone, an image turned upright by its EXIF orientation or a
  TIFF's mark of how its page lies, or turned, cropped and split as *Turn or crop…* says.
  The fractions do not depend on the resolution a PDF page was drawn at, which only ALTO's
  pixels need, nor on the zoom; the reader's quarter turns are laid over them. Exports put a
  spread's halves back on the whole page
  ([decision](decisions/2026-11-15-records-regions-batch-files.md)).
- **The researcher's own regions, and a region read again**
  ([#84](https://github.com/fmadore/Kalamu/issues/84), second step). Nothing of this shows
  until the regions are shown: a reader who never asks for them sees the review as it was.
  Once they are, *Draw a region* sits beside the switch: the next drag on the page draws a
  box, kept at once; pressed again, a box is placed in the middle of the view and moved with
  the arrow keys. A box drawn by a slip is simply not kept. The chosen region's card offers
  *Move or resize* (grab points at least 24 pixels wide; the arrows move, Shift and the arrows
  resize, Enter keeps, Escape puts back), *Remove* with Undo, and for a region the researcher
  drew a field, *What is written here*. A model's region can be moved or resized too: the
  model's own box is kept, and *Put back the model's box* returns to it. The researcher's
  regions are drawn in the hand's blue with a heavier line and named as theirs. They are
  offered on every scan page: in the text review whatever the task, and in the analysis,
  table-of-contents and records reviews, whose switch reads *Show regions* since no model
  placed text there. A page whose model placed nothing invites drawing.
  Each region has an identity that does not change: a model's block, line or word is `r3`,
  `r3_l2`, `r3_l2_w5` within the stored result it comes from, as PAGE XML numbers them (a
  split spread's halves are numbered each on its own in the review, across the page in PAGE
  XML); the researcher's has an id of its own. Each says its granularity and its origin: the
  model's, estimated by Kalamu within a block placed whole, or the researcher's. The
  researcher's regions are kept apart from the stored result, by page and half, with the
  fingerprint of the source file; a box given to a model's region belongs to that reading of
  the page, and when the page is read again it is shown as one the researcher drew, so
  nothing is lost. Drawing, moving and removing send nothing.
  *Read this region again…*, on the card, asks a model to read just that part: it is cut from
  the original at full resolution (a PDF page drawn at 300 dpi, an image at its own pixels)
  and sent alone as a text extraction, through the engine, recorded before and after, its
  answer kept so the same request costs nothing twice. The dialog shows the part that will be
  read, the model (the job's own when it reads pictures, else the last used, else the usual
  one; one run on this computer is free), what is sent and what it costs, estimated as one
  page of a text extraction, which errs high for a small region. The answer is a proposal:
  used as the region's text for one the researcher drew; put in place of the region's words
  in the page's text, as a correction, for a model's region whose place in the text is
  certain, the change shown first; only copied where that place is not certain. It can be
  edited first, and undone. The page's own reading never changes. A reading's cost counts in
  the job's ([decision](decisions/2026-11-18-drawn-regions-region-read-again.md)).
  ALTO, PAGE XML and the searchable PDF write this corrected view: the researcher's boxes in
  place of the model's, a block or line widened rather than its words moved, the regions the
  researcher drew after the model's, and each format saying whose a position is in its own
  way ([formats](formats.md),
  [decision](decisions/2026-11-18-checkpoint-requests-exports.md)).
- **Differences in the text.** Where another model, or the model under a correction, reads
  differently, the words are highlighted. Pointing at them shows the readings over the text,
  each named by its set-up; clicking them, or stepping through them with F or the arrows above
  the text, keeps them open, and the readings can be dragged aside to show the sentence they
  cover.
  The researcher chooses the correct reading, or types one, and it is taken into the text as a
  correction.
- **Compare**: another set-up's whole text in a third pane beside the text, its differences
  highlighted the same way; pointing at one marks it in both texts, and choosing one in either
  brings it level in the other.
- **Audio too**: a player next to the transcript, which is shown once, as the text read and
  corrected; under the player its turns (time, speaker, opening words) say where to listen
  from, and clicking one plays from it. The passage being heard is marked in the text and kept
  in view while it plays. A piece plays at once, from the recording itself, in
  every format each system's own player reads (on Windows MP3, M4A, AAC, WAV, Ogg, Opus, FLAC, WebM
  and MP4; a Mac does without Ogg, Opus and WebM, Linux without M4A, AAC, WebM and MP4); the others
  are converted once and the copy kept. When a model labelled speakers, the researcher can give each
  label a name ("Speaker 2" → "Imam Ouédraogo"); names replace the labels in the review and in
  every file, and the model's own output keeps its labels.
- **A corrected transcript keeps its times.** Where a model gives its lines apart from its text, the
  researcher's words are laid back on them, so every file, the translation, an interview's turns and the
  search have the times and speakers of the lines under the words as corrected. A sentence added between
  two lines has the silence there, and a paragraph begun inside a line its share of the line's time. Times
  the researcher writes in the text are the ones kept. A part written anew, fewer than a quarter of its
  words being the model's, loses its times: the review says so and offers *Undo*, and its subtitles are
  refused with the reason ([decision](decisions/2026-12-29-a-corrected-transcript-keeps-its-times.md)).
- **Tables of contents**: the scan beside the entries, with the strip of pages below;
  clicking an entry shows its first page, turning the page brings its entries into view,
  marked, and what the first step read on that page is shown below. Entries can be corrected,
  added and removed. *Items* shows the items made from them instead, marked when on the page
  shown, each opening its first page.
- **Corrections of existing text**: the original text is a witness of its own, so every change
  the model made is highlighted and the original reading can be taken back in one click.
- **Translations**: the text translated stands in the source pane beside the translation, page
  by page, as a text file's text does; a PDF keeps its page there, and *Show the text read*
  puts the text the model was given in its place, for a translation or a correction (*Show the
  page* brings the page back); it is not a witness,
  since two languages have no differences to mark. The translation is corrected as any text is,
  and in a comparison two models' translations are compared as any two readings are. The passages to read
  again stand in a band over both texts, each with its reason and *It is right*; choosing one marks it in
  the two, a missing paragraph by a line where it would stand. The band stays while the texts scroll and
  while the translation is corrected, and leads to the document's next page that has some. The job's page
  counts them, opens the first and saves the report
  ([format](formats.md#the-translation-report-kalamu-translation-report-version-1)).
- **Analyses**: the document beside its answers, field by field. In a comparison every value
  carries the sigla of the set-ups that gave it, so agreement reads at a glance; reasons are
  shown below; pointing at a name finds it in the document, and a text file moves to its first
  place when none shows. A right click on a name in a list renames or removes it at once, in
  the corrected answers of every set-up that gave it, each left reviewed or not as it was.
- **Agreement over a whole job**: for an analysis run by two or more set-ups, the job's page
  shows how far they agree, one row per field (and per pair of set-ups, named by their sigla,
  when there are more than two). For a choice from a list: the share of documents given the
  same value, and Cohen's kappa, which sets aside the agreement expected by chance; when both
  gave every document one and the same value, kappa is said to be impossible to compute. For a
  list of names or themes, or several choices: the items both gave over those either gave
  (capitals, accents and punctuation set aside, two empty lists agreeing), averaged over
  documents. Free-text fields and repeating groups are not compared. The counts read the
  models' own answers, before the researcher's corrections, and only the documents both
  set-ups answered. The Glossary explains the measures.
- **Correct in place.** Corrections are kept apart from the AI output, which is never
  overwritten. Exports use the corrected text or answers, and `provenance.json` records which
  pieces were reviewed or corrected. A correction or speakers' names mark the source's files
  out of date in the job database as they are saved; the files are written a few seconds after
  the last save, before the job's files are listed, opened or exported, when the app quits and
  at the next launch, so a crash or a folder out of reach never leaves them old for good.
- **Search** (Ctrl F) through the whole document as the review shows it, corrections included,
  ignoring capitals, accents, Arabic vowel marks and the way a letter is drawn
  ([below](#project-search)): every page of a scan or every piece of a recording, the matches
  counted and listed by page or by the time of their line, Enter going from one to the next,
  each shown with its words marked (and a recording playing from its line). In a table of
  contents, the search keeps the entries that hold the words; in an analysis, the fields whose
  answers or reasons hold them, marked where they stand, and in a text document the words are
  marked and counted in the document too. Nothing is sent: the search runs on what the app
  already keeps.
- **Copy text**, beside the search in the text review's header (extracted pages, transcripts,
  corrections, translations): the piece shown, as plain text, under the set-up being read; and,
  from the small menu beside it, the whole document. Both are exactly what the `.txt` export
  writes (corrections and speakers' names applied, times and page lines as the job's options
  set them), read from the store by Rust, so there is one plain text and not two. Not offered
  in the analysis, table-of-contents and records reviews, which have no page text. Nothing is
  sent: the text goes to the clipboard only
  ([decision](decisions/2026-12-09-copy-text-is-the-text-file.md)).
- **Report a problem**: a flag in every review's header, and a button in Settings › About,
  open GitHub's choice of issue forms in the browser: a bug or feedback first, and output that
  is offensive or harmful, which Microsoft Store policy 11.16 asks apps to let users flag. A
  misreading is corrected in the review, not reported. The app sends nothing itself, and the
  forms warn not to paste confidential material. Beside the button, **Save a diagnostics
  file…** writes one zip where the researcher chooses, to attach to a report: the last seven
  daily logs, `panic.log`, the versions (app, system, webview, FFmpeg, llama.cpp, Tesseract),
  where the copy came from, the offline models installed, the graphics processors found and the one chosen, and
  the settings without the folders chosen, and for each server of the researcher's own that
  answers, Ollama's version and the models it holds in memory (sizes, the part in the graphics
  memory, context), matched to the servers by their place in the list. Every line is cut down first (paths to their last two
  parts with the user's folder named `(user)`, keys, quoted passages and text fields, local and
  own servers' addresses, the user name), and the dialog lists what the file holds before it is
  saved ([decision](decisions/2026-11-28-diagnostics-file.md)). The bug form asks for the
  system (Windows x64, Windows ARM64, macOS, Linux), where the copy came from, and the file.
- **Mark as reviewed** (Ctrl Enter), so long jobs can be checked in several sittings and
  progress shows what has been verified, not only what has been processed.
- **Error rates after review.** Every page or part the researcher corrected, or marked as
  reviewed without changing it, is a reference: extracted text, transcriptions and corrections
  are scored against it in character and word error rates, summed over every character and
  word rather than averaged by page, runs of white space counted as one space, and a curly
  quote or apostrophe the same as a straight one, as an accent written apart from its letter is
  the same as one joined to it (neither an error nor a highlighted difference). The job's
  page gives them for the job and for each document, the review's foot for the document open,
  in plain words ("1.4% of characters and 5.2% of words wrong (about 1 character in 71), on 12
  reviewed pages"). They are said to count only the errors the researcher caught: the
  reference is a correction of the model's own text. A transcript is scored on the words said, the
  times and the speakers' labels that open its turns taken out of both texts first.

- **Correct a passage with a model.** Text selected in a text review (a right click, the menu
  key or Shift+F10, or the button that appears with a selection) can be sent to a model with
  a correction prompt. The request carries the passage and up to 300 characters before and
  after it from the same page or part, marked as context not to change. A passage needs at
  least 3 letters or figures and at most 4,000 characters; longer text is corrected by a
  job. The dialog says who receives it and what it should cost, or that it is read on this
  computer. The answer is a proposal shown against the selection, never applied by itself:
  accepted, as it is or edited first, it becomes the researcher's correction of that piece
  exactly as if typed, and can be undone; discarded, nothing changes; and it is not applied
  if the text changed meanwhile. An answer that gives back the context, adds a comment or is
  far longer or shorter than the passage is cleaned or refused. The request goes through the
  engine with no job of its own: recorded before and after, cached so that asking again
  costs nothing, its cost counted with the job's, and named in `provenance.json` once
  accepted ([decision](decisions/2026-11-18-search-by-meaning-map-passage-correction-added-items.md)).
- **Add to a list answer.** In an analysis's review each list answer (names, keywords, or
  choices from the researcher's list) has **Add**: one item or several, separated by
  semicolons or lines, go into the corrected answers of every set-up that read the document,
  all or none. An item already listed is not added twice; a field of choices offers only the
  choices left. A name no model listed, added or renamed, is underlined in the researcher's
  blue and read out as their correction; it can be removed again and undone. It reaches
  exports, the dictionary and the search, and `provenance.json` lists it. Agreement between
  models still compares the models' own answers.

The review opens while a job is still running, so the first pages can be checked before the
rest of the folder is processed.

**Text size and contrast themes.** Hours of proofreading are what the review is for, so the size
of what is read is the researcher's. Ctrl (⌘ on a Mac) with + and − sizes the whole interface
from 80% to 150%, and 0 brings back 100%, from any screen and in a dialog; in the review of a
scan the scan's zoom keeps these keys. The size is the webview's own zoom, so the layouts step
through the widths they were drawn for, and they hold from a 640-pixel window at 150%. The text
being read (the review's text, the correction editor, the passage and region dialogs) has a size
of its own on top, from 85% to 175%. Both are set in **Settings › General › Appearance and
language**, said in a message when changed by a key, and remembered on this computer. Until a size
is chosen, the interface follows the system's text size where the webview reports it
(`env(preferred-text-scale)`, which Chromium offers), to the nearest size offered. In Windows'
contrast themes (forced colours) every mark that a colour carried keeps an edge, the theme's
highlight or the word beside it: the differences, the legend, chips and their dots, progress bars,
the speakers' tags, the tier marks, and what is current or pressed. Every screen is checked by axe
in both themes and in forced colours, and at the largest size from the smallest window
([decision](decisions/2026-11-28-text-size.md)).

## New job: the model, then the prompt

New job asks for the model and the prompt in two steps, the model first, since some models take
no prompt (an OCR engine, a transcription model): the prompt's step then says so in one
sentence. The model's step holds the provider, the model, the level of thinking and the
comparison. The prompt's step, titled in the task's own words, shows the task's prompts as
choices, each with its name and what it does, as a list with the chosen one's description once
there are more than ten; under it, a link opens Prompts on the chosen prompt, and Prompts
offers *Back to New job*, which returns to the form as it was left, files included, after
asking about an unsaved edit. In a comparison the models share one choice, or each has its own
when the researcher asks; prompts that already differ open apart. A form left at its defaults
starts the same job as before
([decision](decisions/2026-12-02-new-job-prompt-as-its-own-step.md)).

## Comparison mode

Which model reads a given archive best is an empirical question. Comparison mode runs the same
documents through several set-ups, each a provider, model and prompt or analysis, and shows the
results together.

- **Try a sample first.** Comparison can run on a few pages before committing a whole folder,
  and the cost estimate shows each set-up separately. A text extraction of a document of more
  than 15 pages (a PDF, or images read as one document) gets one plain suggestion under its
  files in New job: *Try on 3 pages*, or *Try on 3 pages with two models*, the second model
  chosen as *Compare with another model* chooses one. Its pages are spread through each
  document, the first page (often a cover or a title) left out: the middle page of each equal
  stretch of the rest, so pages 8, 21 and 34 of 40, the same each time. *Read every page* takes
  it back. Nothing changes for a short document or a researcher who passes it by, and the
  results step's *Try a sample first*, ticked by hand, still takes the first pages, which other
  tasks keep ([decision](decisions/2026-11-20-sample-first.md),
  [#215](https://github.com/fmadore/Kalamu/issues/215)).
- **Then the rest, never paying twice.** Once a sample has read pages, its page offers *Run the
  rest with [model]* for each of its set-ups, priced with the pages already read at no cost
  (*37 pages left, about $0.04. The 3 pages already read cost nothing.*), and *Compare with
  another model* on the same pages. Both are jobs the engine makes from the sample, its set-ups
  copied as they ran, so the pages it read come from the cache whatever was edited since; the
  rest reads every page of the same documents, the comparison is a job of several set-ups like
  any other, and each joins the projects the sample is in.
- **Scores when a reference exists.** A page corrected or reviewed in any set-up is the
  reference for all of them, a correction before a text reviewed as it stands: each set-up's
  error rates are given side by side; without one, the highlighted differences show where
  they disagree. Two models may cut one recording at different times: only the same minutes are
  ever compared. A set-up that cut it otherwise is scored over the whole recording when what was
  reviewed covers all of it, and not scored there otherwise; the review turns through the parts of
  the text shown, and opens the other's by itself.
- **Which model reads a project best** ([#588](https://github.com/fmadore/Kalamu/issues/588)). *Models*, in a
  project once a model has read text from one of its documents, gathers the error rates of all its jobs: a
  table for text extracted, transcribed and corrected, and in it a row for each model, prompt, wording of
  that prompt and set of options that shapes the answer. A page checked in one job serves every model that
  read it and counts once for each row. A row gives how many pages were checked, its rates over them, what
  a page (or an hour of a recording) was billed and the last job. Two models are told apart only on the
  pages both read: a sentence says which made fewer errors there, a column sets the others beside the model
  chosen, and *Ahead* marks one that none did better than on ten shared pages or more. Under ten pages a
  row says so. A collection or a tag narrows it, and it is exported as a workbook with a CSV. Translations
  are left out. Nothing is sent or stored
  ([decision](decisions/2026-12-29-which-model-reads-a-project-best.md)).
- **Compare a finished job with another model.** A finished job's page and its menu in the job
  lists offer *Compare with another model*, as a sample's page and a project's selection do,
  one dialog for all of them, on every document or only some: by default, those with pages the
  researcher corrected or marked reviewed. It opens on a model the job has not used, one that can
  run now if there is one. The prompt and the reasoning level are behind *Other settings*, so the same model
  asked otherwise can be compared. The new set-up is another model, or the same model with another prompt or
  another reasoning level; one that would ask exactly what an earlier set-up asked is refused.
  The earlier set-ups are copied as they ran and come from the cache, a model its provider no
  longer serves included (a page of it the cache no longer holds is marked as not read, saying
  why, never sent), so the estimate is the new set-up's alone. An earlier page the cache no
  longer holds, or that lacks what an earlier version of Kalamu lost of it, is read again at the price of its
  model, when that is still served; the dialog says how many before *Start*, beside the new model's price and
  that the earlier results cost nothing. One that only lacks something is taken as it is when its model may not
  be asked: no key, no consent, or a project kept on this computer since. The earlier job's
  corrections and reviewed pages on those documents are frozen as the comparison's reference
  when it is made (#47's snapshots), so it is scored at once, and a later correction or a page
  marked reviewed in the comparison never replaces it; the comparison's own corrections serve
  only pages the reference lacks. The scores say what they are measured against: the earlier
  job, when its corrections were frozen, how many pages of how many documents, and what could not
  be scored. A comparison made from a comparison may take its reference from several jobs: each is
  named, with its own date and pages. The reference stays when
  the earlier job is deleted, travels in a project file, and `provenance.json` names it
  ([decision](decisions/2026-12-09-compare-from-finished-work.md),
  [#361](https://github.com/fmadore/Kalamu/issues/361)).
- **Every version is kept**, with the set-up in the file name. So is a later job of one
  set-up whose plain names are taken for one of its sources, by another job still kept or by a
  file of the researcher's (one no job's record lists, or changed since it was written): its files
  take its set-up's label, as a comparison's do, while the first job, or the researcher's file,
  keeps its name. This is settled once, when the job is
  recorded or the project file that brings it is opened, and kept with it
  (`OutputSettings::labelled`), so a resume or a new export never renames. When the labelled
  names are taken too (a comparison of the same models as an earlier one, or a third job of one
  model), the job takes the first number that frees them, after the label
  (`issue.gemini-helium (2).txt`), settled and kept the same way (`OutputSettings::numbered`); a
  job's page lists only the files under its own names.
- **Built on the cache.** Adding a third model to an existing comparison only runs the new one.

## Progress

The user always sees what the app is doing, how far it is, and what it costs (the job's own
calls over all its runs, not only the current one, answers billed but refused included): a list of jobs
with their status, a bar per file and set-up, a live preview of the text as pieces arrive
(read as the researcher left it: once corrected in the review, it shows the correction),
pause and cancel that keep everything finished, progress on the taskbar or Dock icon, and a
notification when a job finishes or needs attention. A job waiting for a batch says how many
pieces the provider holds and when they are due.

- **The sidebar's list of jobs** is grouped by what each needs from the researcher: *For you to
  check* (workflow steps waiting for them), *Running*, *Unfinished* (interrupted, paused or not
  yet started) and *Finished*. A row visible under *To resume* is omitted from these
  groups until it leaves that section or is folded away. *Finished* lists the
  8 most recent, and the job open in the main area when it is older, so the one being read or
  reviewed is never hidden. Its heading counts them all. Each has its task's icon and name; one
  that reads YouTube videos is listed as *Read a YouTube video*, with a camera, whatever it was
  asked, here as in All jobs and a project's activity. *All jobs (243)* stays above
  the scrolling list and opens the Jobs page. Folded to a rail, the sidebar keeps that page as an
  icon. A right click on a job opens its menu, headed by the job's name. The menu acts on
  that job alone, even when other rows are checked. The menu, the selection toolbar and drag
  and drop offer the same unarchived projects. Deleting a single job from its menu or page
  asks for confirmation by name. Escape from a menu opened on a plain table cell returns
  focus to that row's actions. Enter and Escape after a keyboard rename return
  focus to the same job’s menu button, or to the search field if the job leaves
  the results. After filing selected jobs, focus in the disappearing toolbar
  returns to the first selected visible checkbox. Moving away takes precedence.
- **The sidebar's foot, *To resume***: a job that is paused, or was cut short by a quit or a
  crash, is named there from any screen, with how far it got and **Resume**; with several,
  the one stopped last is shown and the others are a click away. Its name opens the
  job and its menu offers the same actions as in the list. Once it runs, the row goes
  and the focus moves to the next job to resume or to the job in the list; a failure is said
  under the row and read out. A workflow step waiting for a check is not offered there.
- **The Jobs page** lists every job in a table: name (with how many files and the workflow it
  is a step of), task, status, pieces, cost and date, fewer columns as the window narrows. A
  search finds a job by its name, its workflow or the name of a file it read (a YouTube
  video's title too), capitals and accents ignored; filters narrow it to a task or a status
  (*For you to check* among them), and it sorts newest or oldest first or by name. Clicking a
  row opens the job; each row's menu is the sidebar's, and rows chosen together are added to a
  project or deleted at once (a running job cannot be deleted until it is paused or
  cancelled).

## Projects

A researcher's material outlives any one job: the same letter is extracted, corrected,
analysed, compared. A **project** keeps it together
([decision](decisions/2026-10-31-project-workspaces.md), [#57](https://github.com/fmadore/Kalamu/issues/57)).

- **Documents, not files.** A document is a research item: its original, referenced where it
  lies on the PC (never moved or changed, and copied only when a project file that holds it is
  opened), its title, and every result read from it. It is called after its file until it is
  named; a file name made of a web page's address (small letters joined by hyphens, four words or
  more) is given as those words. The same file at the same place is added once,
  and a folder's files all together or not at all; two files with the same content are pointed
  out but stay two documents until the researcher merges them, since a copy and a second item
  can share their bytes; merged, the one kept takes the other's results, collections, tags and
  memos, and its description for the parts it leaves empty. Two files one set-up read in one job
  keep a result each there, named by its file on the document's page, in the searches and on the
  command line, and opening it. Images read as the pages of one document are one document, missing
  when any of its files is.
- **Document actions.** The menu beside a document's title acts on that document alone.
  A right click on the row, the menu key or Shift+F10 opens the same menu. Its heading
  identifies the document even when other rows are checked. Removing the document asks
  for confirmation by name and keeps the original files, jobs and results. The remaining
  checked documents stay checked. The toolbar acts on checked rows matching the filters.
  Clearing the filters brings the other checked rows back into scope.
- **In the sidebar**, the projects are listed under *Projects*. A finished job dragged onto one
  is added to it, as its menu's *Add to a project* does.
- **Collections** group documents as the researcher likes (correspondence, a newspaper's
  issues, the interviews of one village); a document can be in several, held once. Leaving a
  collection, or deleting it, keeps the document in the project.
- **Tags** are the researcher's own labels, further filters beside the collections: a
  selection or a document is tagged and untagged, the table narrowed by a tag, and the search
  finds tags too. A tag differing only in capitals from one the project uses takes its
  spelling, so one label is never split in two; merging two documents keeps the tags of both.
  A tag is renamed across the project from the table's tag filter; renamed onto one in use, the
  two become one.
- **Filtered by an answer.** Once an analysis of the project's documents has answered a choice
  (whether a document speaks of the researcher's question, its tone), the table can be
  narrowed by that answer, the researcher's correction counting over the model's; each choice
  is named by the question it was asked with, or by its field and job, and its answers are
  shown in the interface language. While the table is filtered, **each row shows the answer**
  under its cells, across the row's width from under the document's title (a line of reading
  length, not the Document column alone): the answer in the interface language, its reason,
  and the passages quoted, each with its page, readable without opening the job (a document
  read in parts shows what brought its parts together). The table looks as before until a
  filter is chosen. Each row then has *Keep* and *Set aside*, buttons the keyboard reaches in
  the row's order, the one given pressed and taken off when pressed again; the documents chosen
  can also be **kept or set aside** in one click from the selection bar: the researcher's
  decision is one of two tags, *Kept* or *Set aside* in the interface's language, the other
  taken off, so the model's answer is never changed. The tags are read in every language the
  interface ships, so a decision holds when the language changes or a project file passes
  between colleagues; a decision given takes off every other decision tag in any language, and
  a document carrying both is shown as a conflict that Keep or Set aside settles
  ([decision](decisions/2026-11-23-screening-decision-any-language.md)). *Export the whole table* writes that analysis as one table, an Excel workbook and CSV:
  one row per document it read, its title and file, each field under the label the job froze
  (passages with where each stands), the job that gave the row's answer and the fingerprint of
  the prompt it froze (`job_id`, `prompt_fingerprint`), then the document's tags
  ([decision](decisions/2026-11-20-research-question-screening.md),
  [decision](decisions/2026-11-20-screening-long-documents-rows-question.md)).
- **A source's description** is the researcher's, as an archive or library gives it: the
  repository, the fonds or collection, the series, the box or folder, the shelfmark, the
  creator, the date as written, a web address, how to cite it and its rights; and, for an
  interview, who speaks and in what role, the place and the setting, the languages, the
  interpreter, the consent given and the interview's number. The project holds
  the parts its documents share (the repository, the fonds) and each document its own, a part
  it leaves empty taking the project's; the document's page shows which is which. Written by
  the researcher only: no model reads or writes it and no result changes it. *Export
  descriptions* writes the documents shown (the project's or a collection's) as JSON, an Excel
  workbook and CSV,
  each value beside where it came from (`document` or `project`), with the documents' ids,
  titles, files, collections and tags
  ([decision](decisions/2026-11-03-source-descriptions.md), [#55](https://github.com/fmadore/Kalamu/issues/55)).
  *Fill descriptions from Zotero* reads a BibTeX, RIS or CSL JSON file exported from Zotero
  (RIS also as EndNote and library catalogues write it), on this computer, matches each
  reference to a document by its attachment's file name (BibTeX; RIS when it names one) or by
  title, on equal names only, and shows each match with what it fills before anything
  is written: creator, date, web address, citation, an archival item's repository and
  shelfmark, and the title of a document still named after its file. A part the researcher
  wrote is kept; the ticked matches are filled, and *Undo* takes back what is still as written
  while the dialog is open. An entry that cannot be read costs that entry, not the file.
  Each document filled also keeps its reference whole, in CSL JSON with its citation key and
  without the file's paths, until the researcher forgets it: the key goes into the project's
  tables of answers and descriptions, an export profile's *Citation key* and `provenance.json`,
  so an analysis joins back to the library it came from
  ([decision](decisions/2026-12-23-finishing-shipped-features.md)).
  Nothing is sent, no account is asked for, and the file's paths are not kept
  ([decision](decisions/2026-12-02-references-from-a-bibliography-file.md),
  [RIS](decisions/2026-12-12-references-in-ris.md), [#217](https://github.com/fmadore/Kalamu/issues/217)).
  Each result's `provenance.json`, and the `.json` export that holds it, names the project
  documents its source is, with their titles and descriptions as they stand. When a title, a
  description, the project's defaults or name, or a tie between a job and a document changes,
  those two files are written again for the results already written, without reading anything
  again; the text, Word, subtitle and CSV files are left as they are
  ([decision](decisions/2026-11-03-descriptions-in-provenance.md)).
- **Export profiles** write the same descriptions in the researcher's own columns, for a
  spreadsheet or another tool's import: each column a heading and where its value comes from
  (the document's id, title, file, project, collections or tags, a part of the description,
  where that part came from, or a fixed text), in the researcher's order, with how lists are
  joined, what an empty cell holds and whether line breaks become spaces. A profile is checked
  as it is edited (no heading twice, whatever its capitals; each on one line), saved for every
  project, duplicated, shared as a template without its fixed texts unless asked, and imported.
  Starting points: every column, or Dublin Core terms. CSV and the workbook follow the
  profile; JSON keeps lists as arrays and empty values as `null`. Exporting again never calls a model
  ([decision](decisions/2026-11-03-export-profiles.md)). A column can also read the document's
  result for a task: how far it was reviewed (`reviewed`, `partly_reviewed`, `not_reviewed`),
  the model that read it, its text as corrected (for a task that writes one), or an analysis's
  answer to a field, named by its key (the project's fields offered), a list staying a list,
  either as the model gave it or under the project dictionary's labels: each form an entry
  holds written under its label, in that field's entries only, a form no entry holds as
  written, a label reached twice written once; the answer itself is not changed
  ([decision](decisions/2026-11-03-profile-dictionary-labels.md)). The result read is the one
  the researcher preferred for the task or, where none is preferred, the only one; with several
  and none preferred the cell is left empty, never chosen for the researcher
  ([decision](decisions/2026-11-03-profile-result-columns.md)).
- **Every result of a document together**, whatever job made it: each set-up of each job that
  read it, with its progress, how much was reviewed and corrected, what it cost, opening its
  review. The researcher can mark one per task as **preferred**: never chosen by the app, and
  a newer run does not take its place. The document heading offers preferred readings first,
  then readings with reviewed pages, then the remaining readings if none qualify. It names
  the task and model and offers a choice among ties. Opening a result leads with that set-up
  and leaves every preference unchanged.
- **Adding work.** Files and folders are added before anything is read. A selection opens New
  job, and the job is tied to those documents when it starts. A job run before is added after
  its files are matched to documents, shown for the researcher to confirm: the same file is
  proposed, the same content elsewhere only offered. Its results come as they are; nothing is
  sent again.
- **What is new in its folders** ([decision](decisions/2026-12-28-what-is-new-in-a-projects-folders.md),
  [#589](https://github.com/fmadore/Kalamu/issues/589)). As a project opens, Kalamu looks in the folders its
  documents came from, in the background, and a line above the documents says how many new files came into
  each. *Add what is new…*, beside it and in the *Add* menu, lists them folder by folder, all ticked: those
  left ticked join the project and the collection shown, those unticked are left out, not said to be new
  again and listed only on asking. The files added can open New job on the project's last job on such files,
  its task and its set-up, for the researcher to start. A file the project holds is known by its content,
  renamed or moved; the results Kalamu wrote are never listed, nor what a folder already held when the
  project took other files from it. A folder added is looked through with its sub-folders; one known only
  from files added one by one is looked in for its own files, once it gave two or more and the project holds
  most of them. The researcher stops the look in a folder, asks for it again, or chooses another. A folder
  too large to be looked through whole says so, and one that is away says so and can be shown again. No
  folder is watched, and nothing is added or read by itself.
- **Activity**: the jobs that read the project's documents, with their controls as in Jobs,
  narrowed by task, state, model, workflow and date started; the jobs shown are costed
  together, and those without a price yet are counted apart.
- **Workflows on a selection**: a selection can run a workflow; every step's job is tied to
  the documents it read, and the run keeps the files it started with.
- **A selection compared with another model**: when the text each chosen document is read in
  (its preferred result, or its only one) comes from one job, the selection offers *Compare
  with another model* for that job, on those documents alone, as the job's page does
  ([#361](https://github.com/fmadore/Kalamu/issues/361)). Otherwise the action stays, unavailable,
  and says why: read by several jobs, read more than once with none preferred, or not read into
  text yet. The project decides this (`selection_comparison`); it never chooses a reading for
  the researcher.
- **A saved pipeline on the reviewed selection**
  ([decision](decisions/2026-12-28-a-pipeline-on-a-reviewed-selection.md),
  [#671](https://github.com/fmadore/Kalamu/issues/671)). *Reviewed selection*, in a project once a document is
  kept or set aside, gives the documents kept, of the project or of a collection, to a saved pipeline. Every
  document is in one list, and the lists add up: to be read; kept but read several times with none preferred;
  kept but not readable, with the reason; kept and already read by the same pipeline, unchanged; undecided;
  set aside. A decision by hand is told from one a quick decision's thresholds gave, and both from the model's
  answer, which sends nothing on. A document whose text or file changed since that answer is marked. What is
  read of each document is named first: the corrected text of its preferred or only reading, or its own file.
  The cost, the providers and how many documents leave the computer for the first time come before the start.
  The selection is worked out again when the researcher goes on: if a decision, a reading, a correction, a file
  or the pipeline differs from what was shown, nothing is made and it is shown again. Documents kept that
  cannot go hold it back until they are settled or left behind on purpose. The project keeps a record of what
  went on: each document with its decision and whose it was, the model's answer, the input with its
  fingerprint, the versions of the question and the pipeline, the job made, and those that did not go on.
  Nothing done later changes that record, and it outlives the job. The next selection for the same pipeline
  says what was added, changed or no longer goes on. *Export…* writes the record for a colleague
  ([format](formats.md#the-selection-manifest-kalamu-selection-manifest-version-1)). No tag ever starts a job.
- **A literature review matrix** ([decision](decisions/2026-12-28-a-literature-review-matrix.md),
  [#675](https://github.com/fmadore/Kalamu/issues/675)). *Comparison table*, in a project once an analysis has
  read one of its documents, sets the documents side by side with what its analyses answered, one row each:
  those kept, or others by collection, tag or decision. One analysis is shown, or several; jobs that asked the
  same questions are one analysis, whatever their models and the versions of the prompt. Each document stands
  in its preferred or only reading; read several times with none preferred, it waits for the researcher to
  choose one, or takes the model or the prompt chosen for the whole table. What became of each document is
  said and counted: read, a reading to choose, waiting, failed, not read; and of a reading, that its text was
  incomplete, has changed since, or was read under an earlier prompt, and whether it is reviewed. An answer
  the model did not give is told from a question it was not asked, and neither is taken for a finding.
  Documents are found by words, by these states and by their answers; answers asked of one column must stand
  in one and the same entry. An answer opens under its row with the passages it rests on, each a step from its
  place in the review, where it is corrected; one that quotes nothing says so. Memos on a document are written
  from its row and stay apart from the answers. The documents left to read, changed, or read under an earlier
  prompt go to the reviewed selection, with the saved pipeline that asks the same questions: nothing is sent
  before its preview. *Export* writes the documents and columns shown, the passages behind them, or the
  documents in the columns of an export profile, joined by the document's own identifier
  ([format](formats.md#the-comparison-table)). Opening the table calls no model and stores nothing.
- **What to check**: one list, for the project, a collection or a selection, of the pages and
  answers that need the researcher, each with its reason
  ([decision](decisions/2026-11-03-what-to-check.md), [#85](https://github.com/fmadore/Kalamu/issues/85)).
  Pieces that failed or are not read yet come first, apart from the answers; an answer is
  listed when it was cut off at the model's limit, when a transcript has no words for a minute or
  more, when it cites its text and left answers no
  passage shows, or passages that stand in several places, which the researcher has not put back
  or confirmed, when it holds references to check, when a translation has passages to read against
  its original, when another set-up of its job read it
  differently (words in a text; names, choices or entries in an analysis or a table of
  contents, never prose), when it read a text corrected since (or an item of a table of contents since given other
  pages), and while it is not reviewed.
  Where the researcher preferred a result, only it is read; elsewhere every result is, listed
  so that some can be set aside, and a document read by several models is still one document.
  What is set aside is kept with the project for each scope, so it is still set aside after a
  restart, can be brought back, and goes with its job or project; a preferred result is never
  set aside.
  Each item names its document, page, set-up and stored answer, and opens the review at its
  page, from which the previous and next items are a click away. The list is read from what
  is stored, so it calls no model. Only the researcher's review resolves an item, which then
  stays listed as reviewed; agreement between models is never taken for one, and an answer
  read from a changed text stays open. Counts of documents, pages read, failed, reviewed and
  flagged are given over everything in scope, whatever the filters show.
  What is flagged was chosen for what is wrong with it, and says nothing of the rest: so the
  researcher can **draw a sample at random** from the pages nothing flags (1 to 1,000), each
  scope keeping its own. The draw is decided by a seed, shown and kept with the project, so the
  same pages come back after a restart and the sample can be cited; a page read by several
  set-ups or jobs is drawn once, a page flagged since leaves the sample and the next in the
  draw takes its place, and drawing again is the researcher's act; a seed can also be typed, six digits at most, to
  draw the pages a colleague drew. The sample is drawn without the results set aside. Pages drawn are listed
  apart, as drawn at random and never as a problem, with how many of them are reviewed; the
  counts over the scope do not change. An item can be **kept aside with a note**, for the
  answer it then holds: keeping aside resolves nothing, and when the answer changes the item
  is listed again, marked as kept aside with an earlier answer. **Export the list** writes a
  review manifest (JSON, with an Excel workbook and a CSV beside it): every item in scope
  whatever the filters show, with its document, job, set-up, page and answer, why it is
  listed, whether it was drawn and with which seed, and what the researcher decided ([format](formats.md#the-review-manifest-kalamu-review-manifest-version-1),
  [decision](decisions/2026-11-17-page-xml-review-sample-claude-batches.md)).
- **Organising never changes work.** Collections, titles, links and preferences call no model.
  A job keeps the files it was started with, so a later change to a collection does not rewrite
  a past run or start new work. Deleting a project, a collection or a document removes only how
  it was organised, but for the originals Kalamu copied into its data folder when a project was
  opened from a file: deleting that project removes them, as its confirmation says, unless a
  document of another project names one ([#274](https://github.com/fmadore/Kalamu/issues/274));
  deleting a job unties it from its documents, which stay. A file moved since
  it was added is marked missing, its results kept. A project can be archived and restored.
- **Kept on this computer**
  ([decision](decisions/2026-11-28-a-project-kept-on-this-computer.md), [#282](https://github.com/fmadore/Kalamu/issues/282)),
  for material promised confidentiality. *Keep on this computer* in a project's header takes
  effect at once; a notice under its title says since when and what it means, and its card in
  the list of projects reads *On this computer only*. From then on its documents are read only
  by engines on this computer: Tesseract, the speech, vision and language models Kalamu
  downloads, and a server of the researcher's own at an address on this computer, unless
  the researcher said that it leads to another. A company's service and a server
  elsewhere on the network, a university's included, are refused. New job opened from
  the project, the screening dialog, the dictionary's proposals, the search by
  meaning, a passage or region asked from the review and a sample's next steps offer nothing
  else (saying so, and saying when no engine on this computer can do the work), and a saved
  workflow started from the project whose steps leave the computer cannot be started there;
  whatever is offered, the engine and the shell refuse, in a
  sentence naming the project and the provider, every job created, started, resumed or retried,
  every workflow run started or step approved, every dictionary proposal, passage or region
  asked, every preparation or question of the search by meaning, and every sample's next step
  that would send a kept project's document elsewhere. A document is told by its link to the
  project, by its bytes (the same file wherever it lies, however the job was made, and each
  picture of a document made of several), by the recording paired with an imported transcript, and
  through every text frozen from its results; a job
  of a kept and an open project's documents is refused. So is what an open project sends outside
  a job (a synthesis, a brief, an answer from the passages found, its search by meaning
  prepared) or sums up in one (its dictionary's proposals) when some of it was read from a
  document the kept project has too, in a sentence naming that document: what was read from its
  other documents goes on. A job linked to a kept project after it
  was made can no longer send; what was read before the lock stays. A job sending a project's
  documents when it is kept pauses, the calls in flight kept, and a preparation for the search by
  meaning stops after the batch in flight.
  *Lift the lock* asks first and says what it means. The lock is
  recorded in each document's `provenance.json` (`kept_here`, since when) and in a saved
  project file, which opens kept. A YouTube link in a kept project cannot be read, since only
  Gemini reads one; the model list's refresh sends nothing of a project and is unchanged.
- **Saved as one file, opened on another computer**
  ([decision](decisions/2026-11-20-project-file.md), [#213](https://github.com/fmadore/Kalamu/issues/213)),
  for a new computer, a colleague who shares the review, or a copy kept safe. *Save to a
  file…* in a project's header writes one `.kalamu` file: the project (collections, documents,
  tags, descriptions, preferred results), the jobs that read its documents, each kept to those
  documents, with the models' answers, the researcher's corrections and review marks, speakers'
  names, items, regions, what each call cost and the texts they froze, the review's decisions,
  what was said of reused passages, the dictionary, and the preparations of the photographs its documents and jobs name (#53),
  put back on opening where that computer has none for the same page, its own kept otherwise
  ([decision](decisions/2026-12-12-project-file-preparations-and-originals-found.md)). Never in it: API keys, settings, anything of another project, and the
  indexes, which are made again. The original files go in only when *Include the original files
  (scans, recordings)* is ticked; the dialog says what the file will weigh either way, how many
  originals cannot be found, shows the progress, and says where the file is once written, with
  a button to show it in File Explorer, the Finder or the file manager. *Open a project file…* on the
  list of projects brings it in as a new project beside the others, every identifier new, never merged
  and never written over; a name already used takes the date the file was saved. Its jobs
  resume and its results export without a call to a provider. A new job on its documents asks
  its own model, and is paid for: nothing in a file shows that a model gave the answers it holds
  ([decision](decisions/2026-12-27-four-faults-a-third-audit-found.md)). Opened without its
  originals, the documents show as missing, the text, review and exports work, and the sentence after
  opening says how the pages come back. *Find the files…*, on the project's page whenever a
  document's file is missing (opened without its originals, or moved), looks through a folder
  the researcher chooses and its sub-folders (bounded, and stoppable) for files of the same
  fingerprint, never by name alone; it shows what it found, the files of a missing file's name
  but other content (never used) and what is still missing, and only on confirmation points the
  documents, and the rows of the jobs that read them, at the files found, so the review shows
  their pages and a retry or a new job reads them. No file is moved or changed. A file that is not a project file, a damaged one,
  one saved by a newer Kalamu, or one that carries a file of a kind Kalamu does not read is
  refused in a sentence; an open that fails leaves nothing behind. A path on a network share is
  kept only when the project file was opened from the same server: any other document shows as
  missing until its file is found again. *Check a project file…* beside it reads a file without opening it, writing nothing
  and calling no provider ([#246](https://github.com/fmadore/Kalamu/issues/246)): a verdict
  first (whole, opens with texts missing, or damaged), then each frozen text and original
  checked against its fingerprint, the documents whose originals are not in it, and the
  originals this system would rename. Every save checks its file the same way before the file
  takes its name, and keeps only one that checks. Merging a colleague's corrections into one's
  own project comes later.
- **Search through every document's text**: see [Project search](#project-search).

### Project dictionary

The names and terms a project's analyses listed, gathered for the researcher to reconcile
([#48](https://github.com/fmadore/Kalamu/issues/48)).

- **Read from the results, never written into them.** The dictionary is gathered from the list
  fields (people, places, keywords) of every analysis tied to the project's documents, but those
  kept out of it, and from the themes and local terms of its interviews, through
  the researcher's corrected answers where there are some. It maps the forms the models wrote,
  kept as written, to entries; the answers themselves are never changed.
- **One field, one namespace.** People are never mixed with places, even when spelled alike;
  fields of the same key in different analyses share one namespace.
- **Entries are the researcher's.** An entry gathers forms under a preferred label of the
  researcher's choosing, with a stable id. Forms are merged, taken out again, relabelled,
  marked reviewed and **kept apart**; each decision is kept, survives a restart and is undone
  by its opposite. A form no entry holds is its own, not yet reviewed.
- **Look-alikes are pointed out, never merged.** Forms that read the same once capitals,
  accents, punctuation and word order are set aside are shown as possibly the same, as
  iwac-ai-pipelines folds names before matching them; so are names of two words or more that
  sound alike in another transliteration (`Aboubacar Cissé` and `Aboubakar Cissé`), by the keys
  of the whole name described below, their numbers compared as written
  ([decision](decisions/2026-12-30-names-that-sound-alike.md)). The same spelling is not taken as
  evidence that two mentions are one person, and pairs kept apart are not offered again.
- **Documents, not mentions.** A list answer says that a document names someone, not where, so
  the dictionary counts documents, and how many of the results that read them listed the form:
  two models listing a name is agreement, not a second mention.
- **Coverage and stale evidence.** The view says from how many of the documents in scope it was
  gathered, and marks an entry none of whose forms is listed any longer. It covers the whole
  project or one collection, and each row opens the results that listed it.
- **Export** of the entries as JSON (ids, labels, forms as written, review status, pairs kept
  apart) and of every form found as an Excel workbook and CSV, beside the entry and label it
  maps to.
- **Merges proposed by a model.** For one field, the researcher chooses a provider and a model
  and sees the estimate; the rows go as an analysis job of its own, through the engine, so it
  is cached, resumed, costed and recorded in provenance as any job, in economy mode where the
  model has one. Each row goes as a reference (`R1`) with its label, its other spellings, the
  titles of up to three documents naming it, and the pairs kept apart. The whole field goes in
  one request up to about 100,000 tokens of input (two to three thousand rows), or what the model
  chosen reads when that is less; one that reads 33,000 tokens or fewer, as those on this computer
  do, is asked about a few dozen rows at a time, as it finds next to nothing in a longer list. A
  larger field is cut into requests of that size in alphabetical order (accents and capitals set
  aside), each sharing a tenth of its rows with the next. The alphabet then sets apart rows that may be one name (`Ouédraogo, Moussa` and
  `Moussa Ouédraogo`, a name and its initials, two transliterations), so those are sent again
  together, in groups of their own: rows that share the whole name in any order, a name
  written as one word or several, a word with the initials of the others, or one word, each
  compared by a sound key tolerant of transliteration (ou, u and w; sh, ch and sch; dj and j;
  kh and h; th and s inside a word; doubled letters), particles and titles left out. The whole
  name and a word with initials are also compared with one vowel of each word of three
  consonants or more left open (`Muhammad Bello` and `Mohamed Bello`, `Bakary Coulibaly` and
  `Boukary Kouloubali`), never a shorter word's (`Koné` and `Kane`, `Sow` and `Sy`); a forename
  shortened with a full stop (`Moh. Traoré`) counts as its initial, and an initial meets a
  forename whose first letter transliterations exchange (`O.` and `Umaru`). A key more than
  ten rows hold is no reason to look and makes no group; rows kept apart are never sent together; and the
  extra rows never outnumber the field's own, so the request costs at most twice the
  alphabetical groups. A key is only a reason to look: nothing is merged by it. The interface
  says how the rows are sent before sending ([decision](decisions/2026-11-18-gemini-file-batches-set-aside-far-apart-names-resume.md)). The prompt asks for groups with a preferred label, a reason and a certainty in
  words (certain, likely, possible), which is not a probability. It is listed in Prompts under
  Dictionary, linked from the request, and can be edited and reset like any default; its
  answer's fields are fixed, since the dictionary reads them, and New job never offers it.
  The job writes no export, since the dictionary reads its answers from the store, and keeps
  its `provenance.json` in the app's data folder.
- **Answers checked, nothing applied.** References to no row sent are counted and left out; a
  group of one row, or of rows already one entry, is no proposal; rows the researcher kept
  apart are never offered together, even if the model groups them. Each row is kept by its
  forms, so a proposal still finds its rows after other merges. The researcher accepts a
  proposal through the ordinary merge, with some of its rows left out or its label changed,
  keeps two apart, or turns it down; a proposal turned down stays listed as such, survives a
  restart and can be taken back. The same proposal from two requests is offered once; the same
  names proposed in two fields are two proposals.
- **Translations.** An entry can carry the translation wanted for it in each language, which
  make a translation's glossary (*Translate a text*). They are in the dictionary's JSON export
  and in a project file.
- **Later**: import; an accepted dictionary as a fingerprinted input to later analyses;
  a final vowel added (`Ibrahim` and `Ibrahima`, `Ahmad` and `Ahmadou`), the vowels of short
  words (`Ahmed` and `Ahmad`), and scripts other than Latin, which the extra groups bring
  together only by a word alone or not at all; and telling apart
  two people who share a spelling, which needs mentions anchored in the text (#47).

**Pseudonyms.** *Pseudonyms*, in a project's dictionary, is off until asked for and shows, when
on, a *Replace with* column and a replacement per entry, typed or suggested by rule (the kind
of name and the next free number, *Person 3*), never by a model. A document's page then offers
a *Pseudonymised copy*: the text the project reads the document in, corrected, with every
spelling an entry holds replaced, whole words only (in a script written without spaces, such as
Chinese, Japanese or Thai, wherever the name stands), capitals, accents and apostrophes set
aside, and what a page does to a name with them: a hyphen that cuts it at a line's end, a note's
number that touches it, characters nobody sees. The words of a replaced name that still stand in
the copy on their own (a surname, a first name, a name joined to another word) are never replaced
by rule, since they may be someone else's: they are listed, with how often each appears, and marked,
and one click makes one a spelling of the entry, replaced too in every document. The copy is made
each time it is shown and never stored; every replacement is listed
and marked, and each can be left as written, a choice kept in the job database with the text it
was made on (the place in that text, the entry and the spelling) and applied only while the text and all
three are unchanged, so it is shown again when the copy is reopened and never lands on other words;
it is exported as plain text alone, with no `provenance.json`, which would name the original.
The export is the copy shown: it names the text by its fingerprint and the replacements and
names left as written that made the copy by theirs, and is refused, in the command, when either
changed since, the copy then shown again to be read
([decision](decisions/2026-12-12-pseudonymised-copy-safeguards.md)). The original and the corrections never
change. The screens say what replacement cannot promise (a name spelt another way, one the
dictionary does not hold, details that point to someone, a voice in a recording) and never call
the copy anonymous. The replacements and the names left as written are kept in the job
database only: never in a project file, the dictionary's export or `provenance.json`, deleted
with their project (and the names left as written with their document); the replacements are
saved on their own on request. The copy can be analysed as an interview, or checked for indirect
identifiers: it is frozen as a text of its own, sent alone and under the document's title with its
names replaced; its results are the document's, written beside the original under that name, with a
`provenance.json` that says it is a pseudonymised copy and names neither the original, its title
nor its project; and so is any text read from it later. A project kept on this computer stays kept,
pseudonymised or not ([decision](decisions/2026-12-02-assisted-pseudonymisation.md)).

### Project search

The word search keeps the query and collection visible beside the choice of search method.
Optional filters can be folded away. Their values remain visible, and clearing them keeps the
query and collection. Opening a match leads with its reading. Back restores the match.

Every passage of a project's documents that holds some words, found without opening each
document and opened where it stands
([decision](decisions/2026-11-03-project-search.md), [second delivery](decisions/2026-11-03-search-words-and-preparation.md),
[#86](https://github.com/fmadore/Kalamu/issues/86)).

- **The text as the researcher corrected it.** Each piece is searched as the review shows it:
  a correction in place of the model's text, speakers under the names given them. Matching is
  the review's (capitals, accents and Arabic vowel marks set aside, line breaks as spaces),
  found anywhere in the text, inside words too. The way a letter is drawn is set aside as well:
  Arabic in the shapes a PDF may store or stretched to fill its line, letters joined (`ﬁ`),
  raised (`XIXᵉ`) or long (`ſ`).
- **Three ways to read the words.** The exact phrase (the default);
  all the words anywhere in the same page, part or answer, each word's places listed; or the
  words with at most a chosen number of words between the first and the last (10 unless
  changed), each such stretch one match with only the words looked for marked. In the last
  two, words between quotes (straight, curly or « ») are one term, and words too short to
  look for are left out and named.
- **How short a word may be.** Three letters or more are found anywhere, inside words too. A
  word of two letters (Ba, Sy, في) is found standing on its own, never inside a longer word,
  where it would be listed on nearly every page; the review's own search finds it so too. One
  letter, and two characters of scripts written without spaces (Chinese, Japanese, Thai), are
  too short and named.
- **One or another.** OR, or OU, written in capitals between two words or phrases finds
  either, whatever the interface's language. In the exact phrase each run of words between
  them is one phrase; among several words they join the words on either side into one group,
  beside the words every match must hold (`imam OR marabout Koupéla`). Quoted phrases can be
  alternatives; OR between quotes, and *or* and *ou* in small letters, are ordinary words.
  Each match is marked and opened on the alternative found.
- **Read text apart from written text.** Extractions, transcriptions, corrections and translations
  are searched; analyses' answers and reasons and tables of contents' entries, which models wrote
  about the documents, only on request, each match naming its field.
- **Which readings.** By default the preferred result of each task where the researcher chose
  one, and every result where none is preferred, which the view counts; or every reading. Two
  readings of a document stay two results of one document.
- **Filters**: a collection, a tag, a task, pieces reviewed or not yet reviewed.
- **Each match** shows its document, its page, passage or the time of its line, the words
  around it, the result it is in (task, model, job), and whether it was corrected, reviewed,
  preferred, or is an analysis out of date. Clicking it opens the review on that place with its
  words in the review's search (for several words, the word found, or the first of those near
  each other), a recording playing from its line, another reading in the compare pane, an
  analysis at its field, a table of contents at its entry and that entry's first page. A match
  moved by a correction since is reported, never replaced silently.
- **Coverage**: the documents searched out of those in scope, those with nothing read yet, the
  pages or parts still to read or failed; finding nothing is said not to mean absence.
- **Local and derived.** Nothing is sent. The text is kept, folded for matching, in an index
  beside the job database, brought up to date with the results, corrections, preferences and
  links before each search, and made again from them when it is lost or damaged: it holds
  nothing they do not. Opening Search prepares the text of every result tied to the project in
  the background, its progress shown, so that the first search need not wait; a search begun
  meanwhile takes over from where it got to.

### Words in context, quotations, reused passages and the timeline

Four ways to read a project's texts as a whole, on this computer and with no model
([decision](decisions/2026-12-23-reading-a-corpus.md)).

- **One reading per document.** A count takes each document once: its preferred reading, or the
  only one it has. Several readings with none preferred leave the document out, and it is named. By
  default the documents' own words are read (a correction before the extraction it corrects); a
  translation, or the text of any one task, can be read instead; an analysis's answers cannot. What
  was not read is said with every result.
- **Words in context** ([#479](https://github.com/fmadore/Kalamu/issues/479)): every occurrence of a
  word or of words side by side, whole words, accents and all, with `*` for any letters, `OR`
  between alternatives, words near each other, accents or capitals set aside or not, and the
  spellings of early print. Lines sorted by document or by the word before, after or found, each
  opening the review there. Occurrences per 10,000 words by document, by year and by decade; the
  words often beside it. A thousand lines at most are shown, spread over the documents; everything
  is counted and exported (XLSX with CSV).
- **Quotations** ([#478](https://github.com/fmadore/Kalamu/issues/478)): one quotation typed, or all
  those of a Word, LibreOffice or RTF draft (between quotation marks, five words or more, or paragraphs set apart; text
  and notes), found in the corrected text and graded exact, close, different or not found, with the
  words that differ and, where the draft cites a page, whether it agrees. Up to five other documents
  that hold the same words are named, and one that quotes them itself is said to. The draft is read,
  never written, never kept. The list and a Word report are exported.
- **Reused passages** ([#672](https://github.com/fmadore/Kalamu/issues/672),
  [decision](decisions/2026-12-30-reprints-and-reused-passages.md)): what a document, or words
  selected in its review, shares with the project's other documents, 25 words or more unless asked
  otherwise (half of a shorter selection, 8 at least), over changed, misread, added and
  missing words and over page breaks. Each passage is shown as both texts write it, side
  by side, what differs marked alike in the two, the words before and after it muted,
  each side opening its review there. The tolerances are said above the list.
  The researcher says what it is: likely reuse, boilerplate, unrelated or undecided, with a note.
  Both wordings are kept with that decision, and once one of the texts reads otherwise there it is
  said to have been made on another text. What was called boilerplate is listed last from then on.
  Kalamu never says which text came first, nor who took from whom: dates are shown as recorded and
  order nothing. The passages and the decisions are exported (XLSX with CSV).
- **Dates** in the documents' descriptions narrow a concordance, a check of quotations and reused
  passages; a document whose date cannot be read is then left out, and counted.
- **The timeline** ([#482](https://github.com/fmadore/Kalamu/issues/482)): the documents by the date
  of their descriptions, by year or decade, up to five collections, tags or the
  documents of a search or a concordance compared. A date is read as written (day, month, year,
  decade, century, range; French, English, German and Arabic; other calendars recognised, not
  converted) or listed as not read; it is never guessed. Uncertain dates are drawn lighter, ranges
  longer than a bar apart.

### Search by meaning and the map

Beside the search by words, which stays the default, a project can be searched by what a
passage means and its documents laid out on a map, from numbers a model works out from the
text ([decision](decisions/2026-11-18-search-by-meaning-map-passage-correction-added-items.md),
[#86](https://github.com/fmadore/Kalamu/issues/86)). No chat, and no answer without its passages.

- **An answer from the passages found**, when asked. Under a search by meaning's results,
  *Write an answer from these passages* sends the question and the 12 closest passages, 16,000
  characters at most, numbered, with no title, file name or project name, to a model that
  analyses text, chosen from the catalogue, after that provider's own consent; the panel says
  to whom, how much and at what cost before *Write the answer*. The answer is a few sentences,
  each citing passages by number with their words. Kalamu places every quotation in its
  passage, word for word: a sentence with no quotation found is shown apart as unchecked,
  never as part of the answer, and "The passages found do not answer this question." is an
  answer in its own right. It rests on those passages only, which the panel says: not on the
  project's other documents, nor on what the model knows. It belongs to the search it was written
  from: another one closes it, the same question with other filters included. The answer is kept
  in the result cache, so the same question over the same passages with the same model costs
  nothing; it has an `answer` line in the spending ledger, is stopped by the month's ceiling, and
  is refused for a project kept on this computer unless the model runs here. It names the model
  that wrote it, with its exact version where that is known, and the day, on screen and when it is
  copied, as a synthesis and a brief do. It is not yet kept with the project, listed or exported
  ([decision](decisions/2026-12-02-ask-a-project-a-question.md),
  [#323](https://github.com/fmadore/Kalamu/issues/323)).

- **A model the researcher chooses**, from the catalogue's embedding models: Gemini
  Embedding 2, OpenAI's two, Mistral Embed, EmbeddingGemma 2 run on this computer after a
  download in Settings, or an embedding model of an Ollama server of the researcher's own
  that passed its trial (#373). They are a list of their own, never offered by New job.
  Numbers from two models, or of two lengths, are never compared: a project has one current
  model, and another's numbers are kept until removed, their size shown. A server's model
  pulled again under the same name is another model: its digest, asked of the server before
  each preparation and question, tells them apart, and the text is prepared again.
- **Nothing without the researcher starting it.** Before a preparation the screen gives an
  estimate (pieces, stretches of text, characters, tokens and cost, said to be an estimate)
  or says that nothing is sent. A cloud model needs consent for that project and model,
  naming the provider and what is sent: the corrected text now, each question afterwards; a
  server's model on the network too, naming the server and its host, asked again when its
  address changes; one on this computer needs none, has nothing to pay, and is the only kind
  of server's model offered to a project kept on this computer. A question is refused
  without it. After corrections the screen says how many pieces changed
  and offers an update; it never updates by itself.
- **Through the engine, and resumable.** A preparation is cut into calls within the model's
  limits, with the engine's retries, a pause and a cancel; each call's numbers are kept as
  it returns, so a run stopped by a quit goes on without sending anything twice. Each run
  and what it cost, and the cost of the questions, are kept with the project.
- **Documents of any length.** Each piece's text, as the review shows it, is cut into
  stretches of about 1,200 characters, never more than the model takes, a seventh shared
  with the next, cut at a paragraph, else a sentence, else a word, in any script. A stretch
  with almost no letters is left out and counted. The search compares the question with
  every stretch and lists documents by their best passage, three at most for each, so a long
  book is neither diluted nor favoured against a letter of one page. Each passage opens the
  review where it stands. The nearness shown is a number, not a probability.
- **Coverage said with every search**: what was prepared, what was not, and what changed
  since, so that finding nothing is not read as absence. Text corrected since it was
  prepared is left out until updated; marking a page reviewed costs nothing.
- **The map.** One point for each document, from one reading of it (the preferred one): the
  mean of its stretches, weighted by their length. The points are placed on the two
  directions along which the documents differ most (principal components, the same input
  giving the same map), grouped by collection or tag with a shape and a colour each. The
  screen says which model drew it and when, how many documents are placed and why the others
  are not, that positions are approximate and the axes mean nothing, and that a long
  document's point is an average of everything in it. Beside it, always, a list reachable
  by keyboard: the documents placed, and the ten nearest to the one chosen, worked out from
  the full numbers rather than the map. Under five documents there is no map. **Documents
  like this one** is offered from a search result too.
- **Local and derived.** The numbers are in a file of their own (`vectors.sqlite`), made
  only from the results and, when asked, from the documents' own pictures and recordings;
  losing it loses what preparing again costs, and nothing else. A result's numbers are removed
  with its job, a picture's or a recording's with its document.
- **Later**: a projection that keeps close groups apart (UMAP or t-SNE; no Rust library
  passed the licence and size checks), the map following the search's filters, analyses'
  answers, and a choice of the numbers' length. Multimodal search over images, PDF pages, audio
  windows (4-minute 16 kHz mono WAV via bundled FFmpeg) and video files (4-minute audio-track
  windows with Kalamu's bundled audio-only LGPL FFmpeg, or 1-minute 4-frame JPEG windows when a
  full FFmpeg build with video decoders is present) is available locally with EmbeddingGemma 2's
  optional 555 MB projector (`mmproj`) in the same 768-dimension vector space (#475): opt-in per
  search (*Include images, audio & video*, `--media` on the command line), with every non-text
  hit labelled by modality and page or time range, leaving the text default and document map
  unchanged.

## Export formats

Results are stored once and exported to several formats at the same time; the default selection
is remembered per task. Details are in [formats.md](formats.md).

| Task | Formats |
| --- | --- |
| **Text extraction** | `.txt`, `.md`, `.docx`, `.json`, `.xlsx`, `.csv`; a searchable PDF (invisible text layer over the original, from PDF sources) and ALTO XML (each block, line and word with its place) only from models that report where text sits on the page: Tesseract, word by word, and Mistral OCR, LightOnOCR-3 and Soma-1X Lite (on a server of the researcher's own too), by block (in ALTO their lines and words are then estimated); a corrected page keeps its words' places; PAGE XML (one file per page, the same places) from the same models; TEI XML |
| **Transcription** | `.txt`, `.md`, `.docx`, `.json` (segments with speakers and timestamps), `.srt`, `.vtt`, `.xlsx`, `.csv`, TEI XML |
| **Analysis** | `.txt`, `.md`, `.docx`, `.json` (answers by field, with reasons), `.xlsx` and `.csv` (one row per document, one column per field; for records one row per entry); later a column added to an existing `.xlsx` |
| **Detailed table of contents** | `.md` and `.docx` (a heading per entry), `.xlsx` and `.csv` (one row per entry, a column per field), `.txt`, `.json`; its items' pages as one PDF each, with a list of them as `.xlsx`, `.csv` and `.json` |
| **References** | `.bib`, `.ris` and `.csl.json`, each with every reference kept; `.xlsx` and `.csv` (one row per reference, those left out included), `.json`; `.txt`, `.md` and `.docx` as an analysis |
| **Correction** | As text extraction; ALTO XML, PAGE XML and searchable PDF are offered when correcting a placed extraction (frozen with text positions from Tesseract, LightOnOCR-3, Soma-1X Lite or Mistral OCR), laying the corrected text back onto the frozen boxes ([#262](https://github.com/fmadore/Kalamu/issues/262)) |
| **Translation** | As a correction but those that place text on a page, and SRT and WebVTT for a transcript translated with its times |

**TEI, made by rule.** The `.tei.xml` of a text is TEI P5 written from what Kalamu holds: pages,
paragraphs, tables and lines, with a line's place where the engine gave it and the text still reads
line for line; a transcript with times as utterances on a timeline; `[illegible]`, `[inaudible]`,
`[word?]` and emphasis as TEI's own elements; and a header with the source's description, the
model, and what was corrected and reviewed. No model is called and no name, date or place is
tagged. A project's description of an interview stays out of it. It is the first stage of
[#37](https://github.com/fmadore/Kalamu/issues/37) ([decision](decisions/2026-12-23-finishing-shipped-features.md)).

**Tables: a workbook for Excel, CSV for other tools.** Every table Kalamu writes (a job's
results, a table of contents' items, the project's descriptions and export profiles, the review
manifest, the dictionary's forms) is offered as an Excel workbook (`.xlsx`) and as CSV. The
workbook opens by double-click in Excel, LibreOffice or Numbers set to any language: one sheet,
the headings in bold on a row that stays in view, columns as wide as their text within a bound,
long text wrapped. Every cell is text exactly as written, never read as a number, a date or a
formula, so a telephone number, a date as the source gives it or a formula quoted on a page stay
as they are and need no guarding apostrophe; a cell longer than Excel's 32,767 characters is
cut and says so. The CSV stays as it was (commas, UTF-8 with a byte-order mark, a guarding
apostrophe before what a spreadsheet would compute) for R, Python and other tools. New job says
which to pick ("for Excel", "for other tools"); a table of contents and records tick the
workbook by default. The same table gives the same workbook, byte for byte
([decision](decisions/2026-11-20-xlsx-tables-corrected-per-row.md), [#209](https://github.com/fmadore/Kalamu/issues/209)).

## Prompts and analyses

- **Defaults per task**, ported and tested from `zmo-ai-pipelines` and `iwac-ai-pipelines`.
- **Edit, save and name** a prompt or an analysis, duplicate one as a starting point, and reset
  any default. They are stored locally and kept across updates.
- **Write a new one** with *New prompt*: the researcher chooses the task it belongs to, which
  New job then offers it for, and writes its instructions; its request, and an analysis's or a
  table of contents' fields, start from that task's default. New job's help on *Prompt* says
  where the prompts are kept and links to them.
- **Variables** `{languages}` and `{speakers}` are filled from the job's settings, so one prompt
  works across projects.
- **Pages full of text.** A text extraction prompt can say its pages are dense (the newspaper
  default does), so fewer go together when a job reads several pages in one call. The hint is
  the prompt's, never read from its name, and travels with it when it is copied or shared.
- **Records: one row per entry.** In the field editor, *One row per entry* makes an analysis's
  fields the columns of a repeating group (text, one choice, several choices, a list), for a
  directory, a register, a membership list or a ledger. The group is then the analysis's only
  field, and there is one. Such an analysis reads a PDF, images or a document of images page by
  page, as an extraction does (a text file whole, but for a bibliography), and answers each page with
  its entries in reading order, held to the columns by the provider's structured output. Whether it
  does is read from its fields, never its name; a comparison cannot mix it with an analysis read once
  per document. The review lists the page's rows beside the scan: a cell is corrected, a row
  added or removed, in the correction layer, each change made in Rust and the model's rows
  kept; a page that failed or was cut off says so and shows no rows. In the exported table and
  JSON rows, `corrected` is a row's own: true only for a row the researcher typed into or
  added, found by lining the page's rows up with the model's by their cells, so a row removed
  above marks none below it; `reviewed` stays the page's. Two ready-made examples,
  a directory and a register, keep what is written (ditto marks included) and carry nothing
  down from a heading ([decision](decisions/2026-11-15-records-regions-batch-files.md)); a third reads
  [the works a publication cites](#tasks). *Read each page with the page before*, in New job, is
  offered for records only and is off until asked for; a bibliography's pages are always read so. Each
  page after a document's first is then sent with the last entry the model read on the page before, as
  text and as context, never as instructions; the box says what it adds (about 2,100
  tokens a page, sent and written, and its price for the job). An entry cut by the page
  break is marked as continuing, and a value such as "the 14th of the said month" is
  completed beside what is written, never in its place, with the words it rests on, which
  Kalamu must find in the entry sent or in the page's other rows, or the value is left out
  and counted. A document's pages are read in order; each page's cache key holds the entry
  it was sent with, so a page whose page before did not change is not read again, and a
  stopped job resumes without sending a page twice. Such set-ups are never batched: economy
  mode sends them at once at the usual price, and says so. The review shows what each page
  was read with, each continuation and each inferred value, which the researcher removes or
  marks; the tables gain a column for each inferred value, `inferred_from` and `continues`,
  only when the option is on. Beside that table, which keeps every row on its page, a second one
  (`.joined.csv`, `.joined.xlsx`, and `joined` in the JSON) sets each entry a page break cut on
  one row, its parts in the pages' order and nothing mended
  ([decision](decisions/2026-12-23-finishing-shipped-features.md)). A job without it sends the same requests as before
  ([decision](decisions/2026-12-02-neighbouring-pages-context.md)).
  Opt-in named register check sets (#678) run locally on corrected literal values (never substituting
  inferred values, coercing zero-padded identifiers to integers, or treating blank cells as zero),
  supporting required cells, allowed values, grouped unique keys, serial numbering sequences with
  explicit reset boundaries, and opt-in subtotals with explicit group, unit and rounding rules.
  Findings separate broken rules from incomplete input (such as unread pages or blank keys), link
  every fragment of a continued entry back to its original page, surface in *To check* and review,
  record rule version, row identities, reading version and researcher decisions (acknowledge with a
  note, defer or reopen) without rewriting historical irregularities, and export exceptions beside
  the normal table and through `kalamu-cli checks`
  ([decision](decisions/2027-01-02-register-checks.md)).
- **Share** prompts and analyses by exporting and importing them as small JSON files.
- **Recorded in provenance.** Each output's `provenance.json` stores the full prompt text and
  the analysis's fields, so results stay reproducible after a preset is edited.

## Keeping models current

- **A model catalogue as data, not code**: each provider's models, tasks, languages, limits and
  prices in a catalogue file the app refreshes from this repository without a new release. What
  shapes a model's request (whether it takes a prompt, labels speakers, has a server-side
  fallback on a refusal) is a field of its entry, never read from its name, so a new model is
  a new entry ([decision](decisions/2026-11-10-model-abilities.md)).
- **A recommended model per task**, reviewed whenever a provider releases something better.
- **A tier for every model**, where it stands among its provider's own as the provider presents
  it: most capable, balanced or lightweight; an offline model among its own family. New job
  lists models by provider (a provider field, then its models under their tiers) or by tier (one
  list of every provider's models, most capable first, those on this computer apart), as the
  researcher last chose. Each model in the list is shown with its tier's mark (three bars) and
  its summary, a few words shown whole that never move under the pointer, so it is read about
  before it is chosen; the chosen model's full description stays under the field. A tier compares a provider's models with each other, never with another provider's
  ([decision](decisions/2026-11-12-gemini-4-hydrogen.md)).
- **Only the newest model of each line is offered.** When a provider names a newer model as the
  replacement of an older one (Claude Fable 5.2 for 5.1, Claude Opus and Sonnet 5.6 for 5.5), or
  releases one that improves on it at the same price (Voxtral 3.1 on 3,
  [decision](decisions/2026-12-21-claude-5-6-and-voxtral-3-1.md)), the older entry stays in the
  catalogue with a `successor` and is no longer offered for new work; models of separate lines (Gemini 4
  Carbon and Neon, Gemini Helium, Claude Opus and Sonnet) are all offered. A pipeline, comparison,
  workflow or job that names a replaced model keeps it, shows its name, and runs it while its provider
  serves it, so its results stay comparable; New job marks it and offers its replacement in one
  click, never switching on its own. A model its provider no longer serves is marked `retired`:
  a job naming it is refused before anything is sent. No entry is ever removed, and an id the
  catalogue corrected is kept as an alias of the model's id now
  ([decision](decisions/2026-11-11-model-successors.md)).
- **The researcher's own servers are not in the catalogue file.** Their models join the
  catalogue the app holds as each model's trial showed, again after every refresh, and are
  never refreshed themselves; a downloaded catalogue that names one is refused
  ([A server of the researcher's own](#a-server-of-the-researchers-own)).
- **The exact model version is recorded** in `provenance.json`, with the settings each request
  carried (reasoning effort, output limit, media resolution), kept with each result when it
  was sent so that an update of the app never rewrites them. Where a provider says what exact
  model it serves under a name, asked once at the start of each run (a server of the
  researcher's own: the model's digest, quantisation and size, the program's version, the
  temperature the server applies), that is kept with each result too, with the server as it
  stood, and `provenance.json` lists it page by page (`read_on`).

## Offline mode

- **Audio transcription with Whisper** (whisper.cpp), with models downloaded once from Hugging
  Face from Settings and verified before use. It runs on the graphics processor: through Metal
  on a Mac, and on Windows and Linux through Vulkan in a helper program shipped beside the app, when it
  finds a usable graphics processor and Settings allows it (the same device as the OCR models
  below, which Settings may choose); otherwise on the processor, and a
  recording that fails on the graphics processor is transcribed again on the processor
  ([decision](decisions/2026-11-08-whisper-graphics-processor.md)). Where the voice-activity
  model is downloaded, and verified as they are, only each window's speech is decoded, its times
  mapped back to the recording; it is given quiet passages made louder, so that a recording made too
  low keeps its words ([decision](decisions/2026-12-29-quiet-recordings-heard.md)), as with every offline speech
  engine. Each window of about two minutes is decoded in the language chosen, or in the
  language detected on its loudest thirty seconds of speech, so a recording that changes
  language is followed. Lines are kept to subtitle length, cut between words at
  the times Whisper gives each word; the text joins them into one sentence a line. New job
  takes a list of names and words to spell (Whisper's prompt, fitted to the model's own
  tokenizer; lines that only read it back are dropped; Voxtral takes the same list, sent to
  Mistral as `context_bias`, up to 6,000 characters), which a job started from
  a project can fill from the project's dictionary, and for the models trained to translate
  (not Turbo), can have the speech written in English. Whisper's loops (a word or a line said
  over and over, subtitle credits written over silence) are cut back, and lines it was unsure of
  in a window it judged silent are dropped. A line is folded into the one before only from the
  third time it comes, in the same speaker's voice, with no pause over two seconds and up to
  thirty seconds in all, so the same reply given by several people, or again later, stays at its
  time. A pause lets the piece being transcribed finish; a stop at once ends it within one pass of
  the model. Provenance records each of these settings and the device.
- **Audio transcription with Cohere Transcribe 2** (`transcribe-cpp`), as a second offline
  speech engine beside Whisper ([decision](decisions/2026-12-14-cohere-transcribe-2.md)): Nano
  (528 MB, Q8_0, default) and 2B (1.4 GB, Q4_K_M), downloaded once from Hugging Face from
  Settings and verified before use. Because `transcribe-cpp` and `whisper-rs` each statically
  link their own ggml with 632 overlapping symbols, Cohere Transcribe 2 runs in a bundled
  processor-only helper (`helpers/transcribe-helper`) over the same length-prefixed protocol as
  `whisper-vulkan`, shipped on Windows, macOS and Linux. It pairs with Silero VAD to skip silent
  passages (preventing silence hallucinations), splits pieces into two-minute windows cut at
  pauses, rebuilds sentence-level timed segments from its 10 ms word alignments, and supports
  fourteen languages (`en`, `fr`, `de`, `it`, `es`, `pt`, `el`, `nl`, `pl`, `zh`, `ja`, `ko`,
  `vi`, `ar`) with no vocabulary prompt or translation. Provenance records
  its device (`cpu`), VAD, helper and runtime version.
- **Audio transcription with GigaAM Multilingual v2** (828 MB, Q8_0, MIT), in the same helper and
  under the same rules as Cohere Transcribe 2 but in windows of twenty seconds, for twenty-one languages Whisper reads badly or not
  at all among them: Kazakh, Kyrgyz, Uzbek, Tajik, Turkmen, Azerbaijani, Tatar, Bashkir, Armenian
  and Georgian ([decision](decisions/2026-12-23-central-asian-languages.md)).
- **Audio transcription with Omnilingual ASR 1B** (Meta, Apache 2.0; 1.0 GB, int8), on the processor,
  inside the app, through RTen, a runtime for such models written in Rust
  ([decision](decisions/2026-12-29-omnilingual-asr-for-african-speech.md)). For the languages of West Africa that no
  other engine here reads (Mooré, Dioula, Fon, Fula, Zarma, Baoulé, Kabiyè and others), and most others of
  the list. It is not told the language: with one chosen, only the letters that language is written with are
  kept, and with it left to detect, every language it knows is written, those Kalamu does not list
  included. It hears one passage of talk at a time, about twenty seconds at most with its silences, cut where
  nobody speaks for longest; a silence of three seconds or more is left out. It
  writes neither capitals nor punctuation, so a line ends at a pause or where another voice begins. No
  vocabulary list, no translation. Provenance records its device (`cpu`), VAD and runtime.
- **Offline speaker diarisation** (`pyannote-segmentation-3.0` +
  `wespeaker-voxceleb-resnet34-LM`, 33 MB together, downloaded once from Hugging Face in Settings
  › Offline models and verified against their pinned SHA-256 digests), shared by the offline
  speech models ([decision](decisions/2026-12-14-offline-speaker-diarisation.md)). Runs in pure
  Rust through RTen and `rustfft` on the processor (no Python, no native ONNX Runtime libraries
  to bundle, identical across Windows x64/ARM64, macOS Apple Silicon standalone and Store builds,
  and Linux x86-64; [decision](decisions/2026-12-30-speaker-labels-by-rten.md)). When *Label
  speakers* is ticked in New job, segmentation runs on overlapping 10-second windows, WeSpeaker
  256-dim embeddings are extracted, both in parallel across processor cores, and clustered across
  the entire recording piece with average-linkage AHC, and segments are aligned, numbered
  `Speaker 1`, `Speaker 2`, … in order of first appearance, and joined into turns. If the
  diarisation model is not downloaded yet, New job disables Start with a **Download in Settings**
  button (or the researcher can turn off *Label speakers*), and a job whose diarisation model was
  removed pauses with *Paused by Kalamu*. Provenance records `diarize`, `diarisation_model`,
  `diarisation_device` (`cpu`), and `speakers` when explicitly specified.
- **Text extraction with Tesseract** (Tesseract 5, built into the app), for clean print: PDFs
  and images read page by page on the computer, each word with its place on the page, so ALTO
  and a searchable PDF come from it too. Its language data is downloaded once per language from
  Settings, from a pinned revision of Tesseract's own `tessdata_best`, and verified before use;
  Settings lists the languages downloaded and finds the others by name in a search box;
  languages written in Latin letters that Tesseract has no model for (Hausa, Mooré, Wolof,
  Bambara…) read with its Latin script model. Tesseract does not detect the language, so New
  job asks for it. It has data for Kazakh, Kyrgyz, Uzbek (in either alphabet), Tajik, Uyghur,
  Mongolian and Pashto among others, and, beside Hebrew, for Hebrew in older print (HeOCR R8b, from
  a pinned revision on Hugging Face), a language only Tesseract offers. Its speed depends on the computer's processor, from about a second to
  several seconds a page, and Settings and the model's description say so. It takes no prompt, and
  neither do the OCR models below: the handwriting presets, as any prompt, go to the cloud's models
  and to those of a server of the researcher's own ([decision](decisions/2026-11-04-tesseract.md)).
- **Text extraction with OCR vision models** (LightOnOCR-3 1B and 4B, GLM-OCR, Soma-1X Lite 2B), for print
  Tesseract reads badly: degraded type, old newspapers in columns, mixed layouts, tables,
  African-language diacritics and historical handwriting. Each
  model and its image encoder are downloaded once from Settings, from a pinned revision on
  Hugging Face (about 1.1, 4.8, 1.4 and 2.7 GB), and verified before use. On CPU, Apple Silicon
  Metal, and Windows/Linux Vulkan they run warm inside Kalamu's bundled loopback `llama-server`
  (staying loaded across pages of a document and unloading after idle time or removal, using
  `--reasoning off` so Qwen3.5-based OCR models such as LightOnOCR-3 4B and Soma-1X Lite emit
  clean layout blocks without thinking wrappers); on Snapdragon's Adreno, where Vulkan reads
  wrongly, GLM-OCR's image encoder runs through `llama-mtmd-cli` with OpenCL. On the processor a
  page takes from tens of seconds to over a minute, or on the graphics processor several times
  faster: through Metal on a Mac, and on Windows and Linux through Vulkan with `llama-server-vulkan`
  when it finds a graphics processor with memory enough (a discrete card before integrated
  graphics and, among cards, the one with the most memory), and on Snapdragon's Adreno through
  OpenCL for GLM-OCR's image encoder alone, the only model and part measured correct there. Settings names that graphics processor and can keep the
  models on the processor; when more than one usable graphics processor is found, Settings also
  lets the researcher choose among them, by the device's name, for Whisper, the OCR and the
  language models alike, a choice that applies from the next page and falls back to Kalamu's own
  when the device named is no longer there
  ([decision](decisions/2026-12-15-which-graphics-processor.md)). A page that fails on the
  graphics processor is read again on the processor, which the rest of the session keeps to
  unless another device is chosen. Provenance records the device that read
  each page (`cpu`, `metal`, or `vulkan` or `opencl` with the device's name, and for OpenCL
  that it ran the image encoder only). Settings and New job show the
  seconds a page took on this computer, on the device the next page goes to, once it has read
  some, rather than a promise. They take a fixed
  instruction, no prompt and no language; LightOnOCR-3 and Soma-1X Lite place each block of text on the page,
  which gives ALTO, PAGE XML and a searchable PDF by block, while GLM-OCR returns the text alone. Like
  any language model they can write text that is not on the page, which their descriptions
  say: compare doubtful pages with Tesseract or a cloud model. A page whose answer reaches the
  output limit is marked as cut short, one whose answer the engine closed before the model ended
  it fails, as an analysis does, and a line repeated over and over at its end is kept
  once. Three more models each read one script better than these and are not meant for anything
  else: Historic German Handwriting 1B (1.5 GB, handwriting mostly of the 19th century, with the
  writer's deletions and insertions marked by signs kept as written), Nuqta OCR 0.8B (1.1 GB,
  printed Arabic) and Urdu Nastaliq OCR 2B (2.7 GB, modern print); they return the text alone
  ([decision](decisions/2026-12-23-specialist-ocr-models.md)). A pause lets the page
  being read finish; a stop at once ends it, and it is read again on resuming
  ([decision](decisions/2026-11-06-ocr-vision-models.md),
  [#105](https://github.com/fmadore/Kalamu/issues/105)).

- **Analyses, tables of contents, corrections and translations with curated offline language
  models** (Google's Gemma 4 E4B, E2B, 12B, 26B A4B and 31B and Alibaba's Qwen 4 35B A3B under
  Apache 2.0, Sunbird AI's Sunflower 9B under Apache 2.0 and McGill NLP's AfriqueQwen 8B under
  CC BY 4.0, plus Mistral's Mistral 5 Nano 95B-A7B
  preview under the non-free Mistral 5 Ecosystem Open-Weight License), for material that must not
  leave the computer. Gemma 4 E4B (about 6.1 GB) and
  Gemma 4 E2B (about 4.3 GB) are the 8 GB laptop defaults shown directly in Settings; a RAM-tiered
  *Choose a larger language model* picker offers the larger tiers — 16 GB+ (Gemma 4 12B, 7.2 GB, and
  two for texts in African languages, which read no page images: Sunflower 9B, 5.7 GB, offered for
  translations only, [decision](decisions/2026-12-29-sunflower-9b-offline.md), and AfriqueQwen 8B,
  5.0 GB, [decision](decisions/2026-12-26-afriqueqwen-8b-offline.md)),
  32 GB+ (Gemma 4 26B A4B MoE, 15.6 GB; Gemma 4 31B dense, 18.9 GB), 64 GB+ (Qwen 4 35B A3B
  MoE, 38.2 GB), and 96 GB+ (Mistral 5 Nano 95B-A7B MoE, MXFP4 + `mmproj-Q8_0`, 55.2 GB, with its
  licence named and linked before download in Settings and `kalamu-cli offline`).
  Each model, with its vision projector when it reads page images, is downloaded once from a pinned
  revision on Hugging Face and verified by size and SHA-256 before use (hashed when installed, and
  again only when the file's length or write time has changed since). Settings and `kalamu-cli offline` read this
  computer's physical RAM and detected graphics-processor memory locally and label each offline
  model with a green (*Comfortable*), yellow (*Slow or tight*), or red (*Too large*) usability
  indicator, asking confirmation before downloading a red-tier model. Every offline model opens on
  one line, *Good for:*, naming the material and languages it suits (the catalogue's `good_for`), in
  Settings, in New job and in `kalamu-cli models`. All offline language models
  run inside Kalamu's bundled `llama-server` bound strictly to `127.0.0.1` with a per-start random
  bearer key, taking turns with the OCR, embedding and decision models, staying warm across the
  pieces of a job and unloading after idle time or when removed. Structured analyses send the
  JSON schema directly via `response_format` (`json_schema`, strict), greedy decoding, thinking
  off; page images are sent inline as base64 data URLs. They read a text of up to about 11,000
  words at once (a context of 32K tokens). An analysis that quotes the text reads a longer
  one in parts; for any other, New job names it above Start, which stays off; a PDF is
  analysed once its text is extracted. On a Mac they run on Metal; on Windows
  and Linux they follow the OCR models' graphics processor and Settings choice through
  `llama-server-vulkan`, with `--fit on` placing as many layers on the graphics processor as its
  memory holds and the rest on the processor. Snapdragon's Adreno runs them on the processor until
  OpenCL is measured correct for them. Even the larger local models remain weaker than frontier
  cloud models on difficult material, which their descriptions say
  ([initial decision](decisions/2026-11-07-offline-language-models.md),
  [warm server and RAM tiers](decisions/2026-12-19-offline-language-models-server-and-tiers.md),
  [#543](https://github.com/fmadore/Kalamu/issues/543)).

- **The search by meaning with EmbeddingGemma 2** (Google, Apache 2.0): its 310 MB text model
  downloaded from Settings, plus an optional 555 MB multimodal projector
  (`mmproj-embeddinggemma-2-Q8_0.gguf`, in the same 768-dimension space), both run by llama.cpp's
  `llama-server` on `127.0.0.1`, the texts' kept loaded between two questions
  ([decision](decisions/2026-12-22-text-embeddings-in-the-warm-server.md)), to embed images, PDF
  pages and windows of sound on this computer without re-embedding existing text vectors (a
  video's sound too: the FFmpeg Kalamu carries takes no pictures from a video)
  ([decision](decisions/2026-12-19-embeddinggemma-2-multimodal.md)): on the processor on Windows,
  through Metal on a Mac, taking turns with the
  OCR and language models. A passage is 2,000 characters at most
  ([decision](decisions/2026-11-18-search-by-meaning-map-passage-correction-added-items.md)).

Offline results are a fallback, not the default for difficult material: the app says which
engine produced a result and records it like any other.

## A server of the researcher's own

Universities and computing centres run models for their members, usually behind an
OpenAI-style address, and some researchers may send their material only there; others run
Ollama on a stronger computer in the office ([#283](https://github.com/fmadore/Kalamu/issues/283),
[decision](decisions/2026-11-26-a-server-of-the-researchers-own.md)). Such a server is added
in Settings › *Ollama and other servers*, the only place the feature shows until one is added, by a
name of the researcher's choosing and an address, with a key only when the server asks for one.
Nothing else is described by hand. Once added, the server is a provider like the others in New job,
workflows and every dialog, under its name, usable at once without a restart.

- **Kalamu finds what the server is.** An address that answers Ollama's `/api/version` is
  Ollama; one that lists models at `/v1/models`, or else at `/models`, is an OpenAI-style
  server (vLLM, llama.cpp, LM Studio, a university's gateway, OpenRouter). Otherwise the
  failure is said in plain words: nothing answers there, something answers that is not such a
  server, or the server asks for a key or refuses the one given. One that is not ready, as a
  service that starts only when it is asked, is waited for up to three minutes. The server's models are
  listed with what it says of each: for Ollama, read from `/api/show` a few models at a time,
  its size on disk and in parameters, its quantisation, and whether it reads images. Those
  Ollama runs at ollama.com rather than on the server are shown as not on it and cannot be
  chosen: an address on this computer must not send a page to a company unseen, and their
  details are never asked for. A model the server says writes no answer is listed apart,
  with what it is, and cannot be chosen, unless Kalamu has a trial for what it does: a speech model
  of an OpenAI-style server, for transcriptions (below); a decision model, for quick decisions; an
  embedding model of Ollama's (`embedding` without `completion`), for the search by meaning alone,
  whose trial is one short text, which must come back as a vector of the
  length the server says, finite and not all zeros
  ([decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#a-servers-embedding-models-for-the-search-by-meaning-10-december-2026)).
- **Each model chosen is tried before it is offered**, with a few small requests that carry
  Kalamu's own material only: a one-line question, which any answer passes; a small picture
  bundled with Kalamu that holds a number, which the answer must contain; and a form of two
  fields about one sentence, which must come back filled with the right values. A model is
  offered for reading pages (text extraction, a region read again) only if it read the picture,
  and for analyses, corrections and translations of text only if it filled the form; an
  analysis of images and the pages of a table of contents need both. A model that did none of what it
  was asked is not added. Where Ollama says a model reads no pictures, the picture is not sent and the
  answer is no; where it says the model reads them, a model that answers nothing to the
  question is still shown the picture, and if it reads it is offered for reading pages only.
- **A model that says where its text sits is known by its trial too.** One that looked at the
  picture and did not fill the form exactly as asked is shown a small bundled page, with the prompt
  Soma-1X Lite was trained with. When it gives the page's blocks in their places, it is asked for
  every page that way, takes no prompt of the researcher's, and its text extractions can be written
  as ALTO, PAGE XML and a searchable PDF, as the Soma Kalamu downloads. Its name is never read. A job
  keeps the way it was read when its model is tried again
  ([decision](decisions/2026-12-25-soma-on-a-server-of-ones-own.md)).
- **What a model does is never declared.** The researcher cannot tick an ability: trying again,
  after a model was updated on the server, repeats the trial. The model's catalogue entry is written
  from its trial, so New job, workflows and every dialog obey it through the rules every model obeys,
  and a saved pipeline or workflow that asks it for anything else is refused before anything is sent.
- **Never a reading in part.** Ollama is spoken at its own address (`/api/chat`), never its
  OpenAI-style one, which cannot refuse a cut: every request names the context the model is run
  with (`num_ctx`) and its longest answer, with `truncate: false` and `shift: false`, so a page
  or text longer than the model reads on that server is refused with where to raise the limit,
  never cut short in silence. An OpenAI-style server is sent `max_tokens` and no field that only
  some servers read; after each answer to a text, the tokens the server says it read are
  compared with the characters sent, and fewer than one token for eight characters is refused
  as a reading in part, since no language is written so compactly. A server that does not say
  what it read is taken at its word. OpenRouter's compression of long texts is turned off.
  A model Ollama says thinks has reasoning levels in New job, as every model that thinks does,
  from the values of `think` it takes (`false` as *None*, a level it names by its name, `true`
  alone as *High*), and starts at its lowest, off where it can stop, for every task until runs
  show a better start for analyses; one that cannot stop is offered only what it takes. An
  analysis left empty is asked again with more thinking, as for every model. A model without
  thinking is sent no `think`, which it would refuse; a model tried before its levels were read
  is sent what it was before until tried again. Provenance records what was sent.
  Thinking is kept out of the answer, and so is a picture's marker (such as `<start_of_image>`)
  a model echoes at its very start or end; one inside the text is kept as the page's own. A
  model reads one page a call. A failure names the
  server by the researcher's name for it, and a server that does not answer is not blamed on
  the internet connection.
- **Ollama's answers are streamed**, read line by line as the model writes them: a page fails
  for silence, ten minutes without a word, never for taking long, up to four hours in all, as
  with the streamed cloud providers. Pausing a job lets the answer under way finish, and keeps
  it; cancelling it, or *Stop now*, closes the connection, which stops Ollama's work on the
  machine at once, and the page is read again from its start when the job resumes. An error Ollama writes in the middle of an answer is read as the failure it
  names. An OpenAI-style server's answers are not streamed: they end at 15 minutes, and a stop
  takes effect once the page in hand is answered.
- **An answer that repeats itself is stopped.** While Ollama's answer streams in, the same short
  stretch (a token, a word, a line of at most 400 bytes) ending it at least a hundred times in
  a row over at least 4,000 bytes stops the request, as a cancel does. The page fails, nothing
  of it kept, saying that the model wrote the same words over and over and what to try:
  another model, or the page turned or cropped, then *Retry failed pages*; it is not tried
  again by itself. A page's own repeats (a column of ditto marks, empty rows, dotted leaders,
  ruled lines, a refrain) stay well under both thresholds. Nothing is asked of the server to
  repeat less, which would change the reading.
- **A server on this computer is reached directly**, never through the proxy the system's
  network settings may name; a server on the network goes through it, as the cloud providers
  do.
- **Each model's limits are filled by Kalamu and changed by the researcher**: how much it reads,
  from what the server already runs the model with where Ollama says (never more than the
  model was trained on), else the model's trained context capped at 16,384 tokens (8,192 where
  the server says neither), the trained context said beside it; its longest answer, 4,096
  tokens or a quarter of what it reads if that is less; and a price per million tokens in and
  out, none by default. Per server, how many requests go at once, one by default and eight at
  most. What the model reads less its longest answer is the most its catalogue entry takes, so
  the engine refuses or splits a longer text before anything is sent. Every request of a job
  to a model reads in that one context. Limits saved are kept as they are when the suggestions
  change. A model's trial asks with a context of 4,096 tokens, whatever it will read, so that
  trying a model does not take the memory a larger context would.
- **A largest side for the pictures a server's model is sent**, 2,048 pixels by default, set
  per model from 512 to 7,680: a page is made smaller to fit, in its own format, before
  anything is sent, and provenance records the side. A model saved before the setting takes
  2,048. A page already read at its full size is served from the cache as it was read, and
  records no side.
- **On this computer, or on the network**, decided by the address and one box. `localhost`, any
  address of `127.0.0.0/8` and `::1` are this computer: nothing leaves it and no consent is
  asked, unless the researcher ticked *This address leads to another computer (for example an
  SSH tunnel)*, offered only for such an address: Kalamu cannot see where a tunnel leads and
  does not guess from the port, so the box alone moves the server onto the network, for every
  rule that asks where its files go (consent, asked again when the box changes; a project kept
  on this computer refused; the search by meaning's consent; Ollama asked to keep a model
  loaded). One function answers it, `kalamu_core::address::server_on_this_computer`
  ([decision](decisions/2026-12-16-a-server-reached-through-a-tunnel.md)).
  The connection itself is still made to this computer, without a proxy. Any other address, a doubtful one included, is the network: consent is asked once,
  naming the server by the researcher's name for it and its host, and saying that the files go
  to a machine someone runs, under that person's rules, not to a company under the
  researcher's account; it is asked again when the address changes, and a job made before the
  change asks again when it is resumed or its failed pieces retried, as does a workflow step
  approved whose next steps use the server. Only `http` and `https`
  are taken, without a user name, password, query or fragment in the address. Plain `http://`
  is accepted, Ollama speaking nothing else, and Settings says that on the network the files
  travel unencrypted, and the key with them.
- **Kept with the rest of the app's data.** The servers, their models' limits and what each
  trial showed are kept in `servers.json` in the data folder, beside the cached catalogue and
  never refreshed with it; a file that cannot be read is moved aside as `servers.json.bad`,
  never overwritten, and the app starts without servers. A key is kept in the system's keychain
  (Credential Manager on Windows, the Keychain on macOS) under the server's id, made once and
  kept through a rename, as its results and cache are; it is sent only to the address it was
  saved for, so a changed address forgets it and the form asks for it again; removing the server
  removes its key. Two servers' models of the same name are kept apart.
- **Provenance names it.** `provenance.json` records `engine` as `own` and a `server` with the
  server's name and address as they stand when the files are written, and, page by page
  (`read_on`), the server as it stood when the page was read and the exact model that read it:
  asked once at the start of each run, on Ollama its digest, quantisation and size, Ollama's
  version and the temperature its settings state; on an OpenAI-style server what its list of
  models says of the model, and no more. The temperature is sent only when the set-up gives
  one; otherwise each answer records that the server's default applied. No seed is sent, and
  each answer records why: a fixed seed repeats an answer on one machine, not across machines.
- **A model changed on the server is another model.** A model pulled again, or another copied
  under its name, has another digest: its pages are read again rather than served the other
  model's answers. Before a job starts, resumes or retries its failed pages, a model whose
  digest is no longer its trial's is said, with the offer to try it again first in Settings ›
  *Ollama and other servers* or to start anyway; the job is never refused for it. Above a job whose
  pages failed, the same is said when it may be why. There, in Settings and for the diagnostics
  file, only a server on this computer or its network is asked: one on the internet may start, and
  be paid for, because it was asked. A trial says on screen why a model was not
  found to read pages or fill forms, and *Try again* that leaves a model out says so under the
  server's list.
- **How a model runs, and how long a page takes.** After a model's trial, and once in each run
  of a job when its first page has loaded the model, Kalamu asks Ollama what it holds in memory
  (`/api/ps`) and says in one sentence, in Settings › *Ollama and other servers* and on the job's
  page, whether the model is wholly in the graphics memory, partly (with what helps: a smaller
  model, a lower *Reads up to*), or on the processor, said as what it is on a computer without a
  graphics card, not as a fault; its context and when it will be unloaded beside it. Each answer
  keeps the durations Ollama gives (the model's loading, reading, writing), summed for each document
  in `provenance.json`, and New job says *about N s a page on this server* for a model that has read
  pages there for the task, from its last twenty, the loading said apart. An OpenAI-style server
  says none of this.
- **A model kept loaded through a job, and read one model at a time.** Each request of a job to
  a server on this computer asks Ollama to keep the model loaded fifteen minutes after it
  (`keep_alive`), so a pause does not unload it, and its record says so; a server on the network
  keeps its own setting, since others share it, and a trial asks nothing. Kalamu never unloads a
  model. A job with several models on one such server reads every page with one model, then
  every page with the next, rather than changing model at every page; it resumes where it
  stopped, and its results are the same. A workflow's steps that read the same sources still
  run side by side.
- **Not changed under a running job.** While a job or a workflow run that sends to a server
  runs, the server cannot be removed, its address or way of speaking cannot change, and a model
  that job uses cannot be unticked: Settings says to pause the job or let it finish first. A
  rename, new limits or prices, or a model added are free. A job paused or interrupted does not
  hold the server: resumed after the address changed, it asks consent again; after the server
  was removed, it cannot be finished, and says that the server was removed in Settings ›
  *Ollama and other servers* and that a server added again is a new one, to start a new job with. A
  saved pipeline or workflow that names a removed server fails with the same sentence.
- **Ollama on this computer, without a terminal**
  ([#374](https://github.com/fmadore/Kalamu/issues/374),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#ollama-without-a-terminal-10-december-2026)).
  When Settings › *Ollama and other servers* opens, Ollama's usual address on this computer,
  `http://localhost:11434`, is asked its version once, for two seconds at most and without a
  proxy; no other address, port or host is asked, and the network is never searched. If it
  answers and no saved server is at that address (by the one rule for addresses, so
  `127.0.0.1` and `localhost` are the same), the tab says that Ollama is running on this
  computer, and one button fills the form's name and address and connects, the server then
  added as any other. If it does not answer, the tab shows only a link to the guide.
- **A suggested model downloaded by Ollama on this computer.** For Ollama at an address of this
  computer only, ticked as leading to another computer or not, never a server on the network
  (refused in Rust, not only hidden), the form
  lists a short set of models shipped with the app, beside the catalogue and never in the
  downloaded list: what each is suggested for (reading pages, analyses, the search by meaning,
  quick decisions),
  its download size and the memory of a computer it is suggested for (a recommendation, not a
  measurement), less those the server already has: Gemma 4 by the computer's memory
  (`gemma4:e2b`, `gemma4:12b`, `gemma4:26b`), `qwen4:35b-a3b` for a 64 GB computer,
  `mistral-5-nano:95b-a7b` (text-only reasoning model, Ollama 0.40.25+, Mistral 5 Ecosystem
  Open-Weight License) for a 96 GB+ workstation,
  `qwen3:4b` for analyses, `embeddinggemma-2:270m`, EmbeddingGemma 2 as the offline search by meaning
  runs it, for the search by meaning, and `nemotron-3.5-decision:8b` (NVIDIA Nemotron 3.5 Decision
  8B, text-only, OpenMDW-1.1, 16 GB+) for quick decisions. The computer's memory is not read, and the list is not
  filtered by it: the form says where the system shows it. Before asking, the room on the disk
  where Ollama keeps its models by default (or where `OLLAMA_MODELS`, as Kalamu sees it, says)
  is checked for the model and a quarter of a gigabyte; Ollama started with another folder is
  beyond what Kalamu can know, and its own failure is then said. *Download* asks Ollama
  (`POST /api/pull`, streamed), one download at a time: its stages and bytes are read line by
  line and shown, a line of error is the failure in Ollama's words, and *Stop* closes the
  connection, Ollama keeping what came down and going on from there when asked again. Ollama
  makes the download, from ollama.com, not Kalamu, and the form says so. Once downloaded, the
  model is ticked and tried by the usual trial: what it is offered for is still earned there.
  Removing a model is left to Ollama. For a server said to lead to another computer, the form
  says the model is downloaded by the server and kept on its disk, no room is checked on this
  computer (the room is the server's, and unknown), and the suggestions are marked as fitting or
  not the memory the researcher typed for the server (Ollama's API does not report it), by one
  rule (`kalamu_catalog::fits_memory`), or recommended none when it is left empty. When Ollama
  says it could not look up or reach ollama.com, the failure is worded as the server's side, or
  this computer's for Ollama on it, with Ollama's own words kept under the details.
- **Audio transcription on OpenAI-style servers:** speech models served through
  `/audio/transcriptions` (`speaches`, `faster-whisper-server`, `whisper.cpp` server, vLLM,
  university gateways) earn `AudioTranscription` in their trial via a short synthetic WAV clip and
  support `verbose_json` (with one-shot fallback to `json`), two-letter language hints, and
  vocabulary prompts. Ollama has no transcription endpoint.
- **Not in this version:** economy mode's batches, embeddings through an OpenAI-style
  server's `/v1/embeddings`, reasoning levels on an OpenAI-style server, and the models Ollama
  runs at ollama.com. Services that need a sign-in of their own (Azure OpenAI, Vertex AI,
  Bedrock) are not reached this way.

## The command line

`kalamu-cli`, a program beside the app for researchers who script their work: a saved pipeline
run on files without the window, a corpus read overnight, results exported on a machine without a
screen ([#345](https://github.com/fmadore/Kalamu/issues/345),
[decision](decisions/2026-12-12-a-command-line-beside-the-app.md)). It is a second shell over the
same engine, never a second way of doing the work:

- **The same data folder and job database as the app,** found as the app finds it, a folder moved
  in Settings › Storage included; `--data-dir` points elsewhere. The jobs it makes appear in the
  app's list, and the app's in its own.
- **Commands:** `run --pipeline <name> <files…>` (a saved pipeline, by name or id, with
  `--name` and `--out` for this run; folders walked as New job walks them, what the task cannot
  read set aside and named; `--files-from <list>` for files listed in a text file, one a line, which
  a command line could not hold; `--dry-run` for the warnings and the estimate with nothing made or
  sent; `--text-of <job>` to read a finished job's corrected text, frozen as *Use this text*
  freezes it; `--like <job>` for an earlier job's set-up in place of a pipeline; `--only-new` for what the
  pipeline, or that set-up, has not read yet; `--turn`, `--split-double-pages`
  and `--fold` for every page, [as *Turn or crop…* and *Split double
  pages*](decisions/2026-12-25-every-page-turned-from-the-command-line.md); `--pages` for the pages to read of
  a file, `--bibliography-pages` for those of its bibliography), `watch <folder>` (each new
  file read as it lands), `resume <job>`, `retry <job>` (its failed pieces), `pause <job>` and
  `cancel <job>` (one that the open app runs), `jobs`, `status <job>`,
  `rename`, `delete` (asked at a terminal, `--yes` in a script), `text <job>` (the corrected text
  on the standard output), `export <job> <format>` (`--source` for one file, `--replace` over files already there), `references <job>`
  (the works its publications cite: listed, those to check alone, corrected, checked, left out, joined or split,
  and written as one file), `transcripts check|import|pair` (subtitle files looked at, imported as finished
  jobs, and paired with their recordings), `models` (with the
  reasoning levels each takes, and the resolutions of a decision model; `--refresh` checks for an
  updated model list), `pipelines`, and `pipelines show|new|delete|export|import`, `prompts`, `prompts
  show|new|edit|duplicate|delete|export|import`; `workflows` and `workflows
  show|save|duplicate|delete|export|import` (a workflow saved from its JSON); `runs
  start|show|approve|resume|cancel|delete`, a run followed until it finishes or a step waits; `servers`
  and `servers find|add|try|remove` (each model earning its tasks in a trial, as in the app), `ollama`
  and `ollama pull`, `offline` and `offline download|remove`; `projects` (projects, documents,
  collections, tags, jobs tied to documents, preferred results, a project saved as one file and
  opened, originals found again, memos, the exports of descriptions, answers and the review
  list, a project's search, words in context, quotations and reused passages, its search by meaning
  with an answer written from the passages, and its themes with a synthesis and the next
  interview's brief); `settings` and `settings set`, `keys` and `keys save|test|remove` (a key typed unseen
  or read from the standard input, never an argument), `spending` and `spending export`,
  `storage` (what the folder takes, unused answers and listening copies cleared), `copies` and
  `copies bring-in` and `copies second-place`; `run` without a saved pipeline (`--task`, `--model`
  once per set-up), on a project's documents (`--project`), on files that become them (`--project`
  with files, `--make-project` when there is none), on a library's IIIF volume (`--library`, with
  `library` to read the manifest alone) or on a sample of pages (`--sample`); `compare` (with
  another model, reviewed, scores, agreement, diff) and `sample`; `interview`, `projects screen` and
  `projects pseudonyms … analyse`; `projects continue` (a pipeline given the documents kept, shown
  first and approved by a code) and `projects continued`; `projects describe`, `references`,
  `dictionary`, `pseudonyms`, `compare`; `workflows new --step` and `workflows step`; `profiles`,
  `qda`, `units`; `diagnostics` and `diagnostics save`, `about`. A pipeline is made from what is
  typed (`--model`, `--task`, `--prompt`, `--reasoning`, `--language`, `--pace`, `--format`,
  `--out`; `--pace economy` only where the provider batches the task with the model) and a
  prompt of the researcher's own from a text or Markdown file, each written where the app writes
  it, so the app offers them too
  ([decision](decisions/2026-12-15-pipelines-and-prompts-from-the-command-line.md)). Each choice
  is checked against the catalogue and the prompts and refused with what would be accepted,
  never replaced by the nearest; a name already saved is replaced only with `--replace`, and a
  ready-made prompt never. A job is named by the first characters of its id. Progress is printed as lines; `--json` prints one
  JSON object a line instead. Output is in English in this version.
- **Everything through the engine:** the cache, resuming, the spending ledger and ceilings
  (`--ceiling`, and Settings' month ceiling and pause past the estimate), the refusal of work that
  would leave a project kept on this computer. Ctrl+C pauses the job, which `resume` takes up
  where it stopped.
- **Consent as a flag.** A provider agreed to in the app's Settings counts; otherwise
  `--allow-send` (or `--yes`) agrees for this run only and is never saved. At a terminal it asks;
  in a script without the flag it refuses before anything is made or sent. The same holds for a
  project's text sent for its search by meaning: the engine holds that agreement for the run
  beside the recorded one and records nothing.
- **Keys** from `KALAMU_<PROVIDER>_API_KEY` (for example `KALAMU_GEMINI_API_KEY`), then the
  keychain's entry Settings saved; never printed, logged or written. A command the open app runs
  uses the app's own keys, and says that the environment's is not read.
- **One engine per data folder, shared with the open app.** When the desktop app is closed,
  `kalamu-cli` holds `kalamu-cli.lock` and `kalamu.lock` and runs standalone (another `kalamu-cli`
  or an app launch waits or refuses with exit 3). When the desktop app is already open on the data
  folder, it listens on `127.0.0.1:0` with a per-launch random token in `kalamu-ipc.json`
  ([decision](decisions/2026-12-19-app-and-command-line-together.md)): `kalamu-cli` hands its
  command, working directory, piped input and `Ctrl+C` over that local channel to the running app's
  live engine so jobs appear live in the window and cache, rate gates and ceilings stay unified.
- **Provenance** records `"interface": "command line"` in the generator of the files it writes;
  those the open app writes for it are the app's.
- **`export` writes through the engine** (`Engine::export_to`): one format of a job's stored
  results into the chosen folder, named as the job's own files are (the task's ending, a
  comparison's labels, sources whose names meet there numbered), with the job's rule for formats
  that need positions and the job's atomic writes. A copy, not the job's output: no
  `provenance.json`, and the job's marks of files out of date or unwritten are left alone. Files
  already there under those names are replaced only when the researcher says so, asked in the app;
  one the job read never is.
- **A folder watched** ([decision](decisions/2026-12-25-a-folder-watched-from-the-command-line.md)):
  `watch <folder> --pipeline <name>` reads each file that lands, once it has stayed as it is for five
  seconds (`--settle`), until Ctrl+C. The app itself never starts a job on its own. Files that land
  together are one job, and those already there are left alone without `--existing`. A file the
  pipeline has read is known by its content, whichever shell read it, and what Kalamu wrote is never
  read. Consent is asked once, for the providers named then; `--ceiling` is for the whole watch, else
  Settings' for a job. A page failed, a file refused, a lost connection or a disk away does not end it;
  a job paused for the researcher's decision does, and whatever would refuse every file. The data
  folder is free between two readings, so the app can be opened and closed meanwhile, and is waited
  for while another command uses it. A pipeline at the economy pace is refused.
- **A lost connection** pauses the job and ends the command (7), or is waited for with
  `--wait-for-connection` (`run`, `resume`, `retry`), as the app does.
- **Stable exit codes:** 0 finished, 1 an error, 2 a command not understood, 3 the data folder in
  use, 4 consent missing, 5 refused for a project kept on this computer, 6 finished with pieces
  failed or cancelled, or with new files that could not be read, 7 paused (a ceiling, the estimate, a
  provider), 8 a job, pipeline or file not found, 9 a workflow run waiting for the researcher to
  approve a step, or a selection that changed before it was approved, 130 interrupted.
- **Not in this version:** the review itself (correcting beside the source, regions drawn on a
  page, the player); a photograph cropped, or only some of a job's pages turned (`--turn`,
  `--split-double-pages` and `--fold` act on every image); running a workflow straight from an exported
  file without importing its prompts first; a background daemon. Consent to send is never saved from
  the command line, and the data folder is never moved by it. The app's own launch duties (the day's
  copy of the database, batches collected, the catalogue refreshed) stay the app's.
- **Settings › General › Command line** says where the program is and copies its path, and makes
  it reachable from a terminal, then undoes it: on Windows (installer) its folder added to or
  removed from the user's `Path` (never the machine's, no administrator); on Windows (Microsoft
  Store MSIX) nothing to do, the package registering `cli\kalamu-cli.exe` as an
  execution alias of the app (`%LOCALAPPDATA%\Microsoft\WindowsApps\kalamu-cli.exe`,
  sharing the package's data folder and local IPC channel); on
  macOS (`.dmg` / Homebrew) one symbolic link, `/usr/local/bin/kalamu-cli` (macOS asks for an
  administrator's password when that folder is not writable); on Linux (`.deb`) nothing to do, the
  package having put `/usr/bin/kalamu-cli` on the `PATH`. Nothing else outside Kalamu's folders is
  changed, never a shell's profile, and the Windows uninstaller removes the `Path` entry. Where
  the program is not carried (the Mac App Store build, whose App Sandbox forbids shipping a
  standalone CLI executable that reads arbitrary files outside its container; the Linux AppImage;
  a development build) the section says so and offers nothing
  ([decision](decisions/2026-12-15-the-command-line-in-the-app.md)).
- **What the app does, the command line does,** or the list in
  [command-line-parity.md](command-line-parity.md) says why not; what is missing today is listed
  there too.

## Privacy

In offline mode, nothing leaves the computer, nor with a server of the researcher's own at an
address of this computer. With a cloud provider, files go directly from the computer to that
provider; there is no intermediate server. With a server of the researcher's own on the
network, they go directly to the address the researcher gave: Kalamu knows only that address,
and what the machine there does with the files is under its owner's rules. For a YouTube video only its link is sent, and
Google reads the video from YouTube; the app also asks YouTube for the video's title when the
link is added, and loads YouTube's player in the review only when the video is played. Reading
a volume from a library's address asks that library's server for the manifest, the thumbnails
and the pages chosen, and sends nothing of the researcher's: the library sees the computer's
address and what is read, as when its site is visited; the dialog says so before the first
request. It is allowed in a project kept on this computer, since it brings a document in and
sends none out. API keys
stay in the system's keychain: Credential Manager on Windows, the Keychain on macOS.
The developer receives no files, keys, results or telemetry. A project saved to a file holds
the documents' text, the researcher's corrections and, if chosen, the original files, and
never a key: it leaves the computer only when the researcher moves or sends it. The record of
spending (Settings › Spending) stays on the computer: it is sent nowhere and never written into
a project file.

Before the first job, workflow run or dictionary proposal sent to a cloud provider, the app asks
once for that provider: it names it, says what is sent (the pages, recordings or text, with any
personal information they hold), that it goes under the researcher's own account and the
provider's terms, and links the privacy policy. For a server of the researcher's own on the
network, it names the server and its host and says that the files go to a machine someone
runs, under that person's rules; changing the server's address, or removing the server,
withdraws the agreement. Nothing is sent until the researcher agrees, which the settings keep;
the engine refuses work for a provider not agreed to, so no path skips the question: a job
created, started, resumed or retried, a workflow run started or a step approved (for the steps
it may start), a dictionary proposal, a passage or a region asked. A job resumed after its
server's address changed, or made by an older version or brought in a project file, is asked
about as a new one is. A job that seemed to have every answer already, and finds a page to read
again, is paused before it sends that page, until the researcher agrees. Offline engines, and
servers at an address of this computer, are never asked about. Apple's Guideline 5.1.2(i) asks
for this in the Mac App Store; it applies on Windows too
([decision](decisions/2026-11-04-ai-consent.md)). The search by meaning asks its own consent,
for each project, before a project's text goes to a cloud embedding model or to a server's
embedding model on the network; a server's address changed or the server removed withdraws it
for every project.

A project **kept on this computer** sends nothing of its documents to a cloud provider or to a
server on the network, consent given or not: the engine and the shell refuse such work wherever
it is made ([Projects](#projects)).

**What is kept, and where.** Everything Kalamu keeps is in its data folder on the computer.
Settings › *Storage* shows the folder, with a button to open it in File Explorer or
Finder, and what each part takes (offline models, original files from project files, the job
database, frozen texts, the search's index and vectors, safety copies, logs, working copies),
measured from the folders' listings off the window's thread, with what clearing each costs:
downloading a model again is free, embedding a project's text again is paid. The copies for
listening can be cleared there. Deleted text is overwritten in the job database, the search
index and the vectors as it is deleted (SQLite's `secure_delete`), so it is not left in the
file's free pages; it stays in the safety copies until they are replaced, three days of
launches for the daily ones. Deleting a job deletes its corrections; the answers it was given
stay in the store for later jobs until *Clear unused results* removes them, with those a project
asked for outside a job.

**A copy in a second place.** The safety copies are on the computer and are lost with it. Under
Settings › Storage › *Safety copies*, *Also keep a copy in another folder…* has Kalamu put the
newest daily copy in a folder the researcher chooses too, often one a cloud service keeps in
sync, or a USB drive. It is off until asked for, and asks first, saying where the copy goes,
which service syncs the folder when its path says so, and that a copy holds everything. Only a
finished copy goes there, never the database in use; one is kept there, the one before removed
once the new one is whole, and Kalamu removes there only the file it put there itself. Kalamu
sends nothing itself and needs no account: the service does the syncing. No copy is sent while
a project is kept on this computer, since a copy holds every project. *Open a copy from another
folder…* brings a copy in on a new computer or after a loss, checked before it is offered: a
file that is not a job database, one a newer Kalamu made, or one damaged or half synced changes
nothing ([decision](decisions/2026-12-02-safety-copies-second-place.md)).

**Moving the data folder.** *Move…*, under *Storage*, copies the data folder to another folder
(a larger disk, an encrypted one), reads each file back and compares its size and SHA-256
fingerprint, and leaves a request for the next launch. At the next launch, before anything
opens a file, what changed since is brought in line, the databases are copied whole by SQLite
(`VACUUM INTO`, never byte by byte while open), the paths the job database keeps inside the
old folder are pointed at the new one, the databases are checked, and only then is a pointer to the
new folder written, atomically, beside the usual folder; the old folder is left as it was until
the researcher removes it. A move cut short at any step leaves the old folder in use. A
destination inside the data folder, holding it, in a folder a cloud service syncs (the job
database would be damaged by a sync mid-write), not empty, or without room for the copy and
1 GB more is refused; the Desktop and Documents on a Mac, which iCloud may sync, are warned
about. The logs, working copies and WebView2's own data stay behind. In the Microsoft Store's
package a destination inside AppData, which the package redirects, is refused; the Mac App
Store's build does not move its data folder, which the sandbox keeps in its container, and says
so. A moved folder not found at launch (a disk not connected) is asked about: the usual folder
for this launch, or quit ([decision](decisions/2026-11-28-storage.md)).

Sending research material to an AI provider, or to a server someone else runs, is still a
transfer of data to a third party.
Researchers remain responsible for consent, confidentiality, copyright and any approval their
institution requires, and should prefer paid API tiers whose terms exclude training on inputs.

## What each task accepts

Which kinds of file a task reads, which models can do it and which formats it writes are the
engine's rules, given to the interface so New job offers only what will run, and checked again
when a job is created: a source the task does not read, or a model that does not do the task or
cannot read a YouTube link, is refused with a plain message, and formats the task does not
write (from a pipeline saved for another task) are left out, as are a searchable PDF, ALTO XML and PAGE XML
when no model of the job reports where text sits on the page; when only some of its models do, New
job, the job's page and the command line name the others. A model of a server of the researcher's
own does only what its trial showed, through the same rules. Where line breaks, samples and pages per
call apply, which models are the app's and each provider's choice, and what a job will cost
at each pace are the engine's to say too; the interface only shows them.

## AI output is not ground truth

Transcriptions, extracted text and analyses can be fluent and wrong: misheard names, skipped
passages, invented words, a tone misjudged. Check a sample against the source before relying on
the results, and keep the originals.

## Glossary

*Keyboard* in the glossary, term help and Settings › About moves focus to the system’s
shortcuts in the glossary. Jumping there within the glossary keeps its search text.

Many researchers meet these tools for the first time. A glossary beside Settings explains the
words the app uses, from OCR and tokens to ground truth, error rates and hallucination, and the
words of its later features (IIIF, open models, a server of the researcher's own, the search by
meaning, a pseudonymised copy, a project kept on this computer), in plain language, and what
each export format suits. A small help mark beside the headings that use a word (pipelines,
workflows, the model and prompt, speed and price, the estimate, formats, the files written, the
errors found in review, a digital library, Ollama and other servers, Working offline, Search's
*Meaning*, the pseudonymised copy, a kept project's notice) opens the glossary on it. Like all
interface text, it is written in the translation files.

The guide (`docs/guide/`, published on GitHub Pages) is opened in the system's browser from the top
of the glossary, from Settings › About and from the first launch's welcome, in the interface
language when the guide is written in it. Kalamu opens on Settings only while no key is saved and
nothing that runs a job is installed offline. The welcome offers routes for a recording,
a scan, existing text or a public YouTube link. It explains where the data goes and
how it is billed. Exploring the routes never sends material or starts a download.
Key entry is explicit. Settings, its search and direct links remain available.
Once a key or usable model is in place Kalamu opens on New job. The Start panel
shows the selected job’s input, destinations, output, estimate and applicable limit.

Settings keeps seven sections in order. *API keys* shows whether each key is saved and
lets the researcher test it before opening the replacement field. *Offline models* and
*Ollama and other servers* follow. *General* starts with *Appearance and language* (theme,
language, interface size and reading size), then *Processing*, *Models* and *Command line*.
*Storage* holds the data folder and its contents with *Move…*, then *Stored answers* with
*Clear unused results*, then *Safety copies* with the latest copy identified. *Spending*
holds *Display currency*, *Limits* (showing this month's spending beside its ceiling) and *What
was spent*. *About* comes last.

The tabs support arrow keys, Home and End. A narrow window offers a single section picker.
Existing links still open their section. A local search of translated labels and related
terms opens the section and moves focus to the setting without changing it. It searches
neither keys nor researchers' data ([design history](decisions/2026-12-15-settings-rearranged.md)).

*Offline models* says once, at the top, what every engine there shares (nothing is sent, no key
or account, no connection once downloaded). It shows what is downloaded, counted and summed,
and any download under way. A task index and filters for installed and available models
help narrow the list. The page retains
the graphics processor's choice, which Whisper, the OCR and the language models follow; then
each engine, its introduction saying only what is particular to it, its downloaded or
part-downloaded models before those on offer, each model's description saying only what tells it
from its siblings; and it ends by pointing to Ollama, added as a server, for a larger or another
model, tried by Kalamu rather than chosen and measured for it.

## Bundled conversion tools

Providers accept different inputs, so the app prepares each file for the chosen model; users
never convert anything themselves. What a model is sent is what both its provider and its own
catalogue entry accept: a text-only model behind a provider that takes PDFs and images is sent
text alone, and a scan has its text extracted first. The tools ship inside the app for Windows
(x64 and ARM64), macOS (Apple Silicon) and Linux (x86-64).

- **PDF to images** with [hayro](https://github.com/LaurenzV/hayro), a PDF rasterizer written
  in Rust, page by page at 300 dpi, or less for a page whose longest side would pass 7,000
  pixels, for engines that read images only (Tesseract, the offline OCR models); the drawn
  page states its resolution, which Tesseract's result records and ALTO measures by; previews are
  drawn in the interface with pdf.js.
- **Image preparation**: multi-page TIFFs split, WebP and BMP converted when the model does not read
  them, oversized scans resized, orientation fixed from EXIF data or from a TIFF's mark of how its
  page lies, unless the researcher turned the page. A HEIC photograph is sent as it is, which only
  Gemini reads.
- **Audio and video with FFmpeg**: the audio track extracted from video, files converted to a
  format the provider accepts, and long recordings split at silences, where the pieces only touch;
  without a silence to cut at, two seconds are heard twice.
- **Reading inputs** for analyses: Word, LibreOffice (`.odt`), RTF (`.rtf`), EPUB (`.epub`), saved web pages
  (`.html`, `.htm`), PDF, Markdown, CSV and plain text, and a
  photographed page as one image (a multi-page TIFF is refused, with a hint to save it as a PDF). A word
  processor's file (`.docx`, `.odt`, `.rtf`) is read with its tables, text boxes, equations and notes: `[^1]` where the text calls a
  note, and the notes after the text. Its headers and footers are not read, nor its pictures and comments,
  which its row in New job counts. The three are read alike, by one set of rules
  ([decision](decisions/2026-12-28-libreoffice-files.md)). An EPUB is read chapter by chapter in spine order
  with its table-of-contents titles, tables and notes, so quotations and pieces name their chapter; DRM-protected
  books are refused. A saved web page is read for its main article text without navigation, sidebars or footers.
  Pictures in EPUBs and web pages are counted on the file's row and not read. A job made before version 2.3, which read none of
  a Word file but its paragraphs and tables, goes on reading its files as it did.

Licences matter for an MIT app in the Store. hayro is MIT or Apache 2.0; Tesseract (Apache 2.0)
and Leptonica (BSD-2-Clause) are compiled into the app, their licences in the third-party
notices, and Tesseract's language data is Apache 2.0. llama.cpp (MIT) is our own build of its
programs, shipped beside the app with its licence and those of the libraries it builds
in (cpp-httplib, nlohmann/json and rotate-bits, MIT; xxHash, BSD-2-Clause; Wuffs, MIT or Apache
2.0); on Windows and Linux also its
Vulkan build, with Vulkan's headers, MIT, compiled in and Shaderc, glslang and SPIRV-Tools
linked in (Apache 2.0, glslang under BSD, MIT and similar permissive terms), and on Windows ARM64
its OpenCL build, with Khronos's OpenCL headers, Apache 2.0; the loaders come with the graphics
driver;
the offline models are downloaded at the researcher's request, each under the licence the catalogue
names (`licence`), which Settings and `kalamu-cli models` show beside it. FFmpeg is our own
audio-only build, LGPL v2.1 or later, run as separate programs rather than linked; its source is
published with each release, and the Store listing carries our own licence terms because
Microsoft's standard terms forbid the reverse engineering the LGPL must allow. Details are in
[ffmpeg.md](ffmpeg.md) and [store-license-terms.md](store-license-terms.md).

## Technology

- [Tauri 2](https://tauri.app/) with a Rust back end and a Svelte front end.
- Provider calls in Rust; no bundled Python.
- SQLite for the job database and result cache, and its full-text search (FTS5) for project
  search; exporters in Rust.
- [whisper-rs](https://crates.io/crates/whisper-rs) (whisper.cpp) for offline transcription.
- [Tesseract](https://github.com/tesseract-ocr/tesseract) 5, through
  [kreuzberg-tesseract](https://crates.io/crates/kreuzberg-tesseract), for offline text
  extraction, and [hayro](https://crates.io/crates/hayro) to draw PDF pages for it.
- [llama.cpp](https://github.com/ggml-org/llama.cpp)'s `llama-server`, built from a pinned
  release and run as a separate program that only this computer reaches, for the offline OCR,
  language, embedding and decision models; on Windows and Linux a second build of it with Vulkan
  for the graphics processor; and `llama-mtmd-cli` with OpenCL, on Windows ARM64, for GLM-OCR on
  Snapdragon's Adreno.
- Native builds for Windows x64 and ARM64, macOS on Apple Silicon and Linux x86-64. What differs
  between the systems lives in one place per layer ([AGENTS.md](../AGENTS.md)).

The crate layout, modularity rules and architecture reviews are in [AGENTS.md](../AGENTS.md).

## Distribution

The [Microsoft Store](https://apps.microsoft.com/), from version 1.0.0: Store packages are
signed, install without a security warning and update themselves, which matters for colleagues
who are not comfortable installing software. The MSIX package (x64 and ARM64 in one bundle)
carries FFmpeg and every licence, declares network access and no microphone, and keeps keys in
Credential Manager; the privacy policy is published with the listing, and every installation
lists its third-party components with their licences. winget's `msstore` source installs the same
copy (`winget install 9MXT5555BZ1H -s msstore`). Installers are also attached to GitHub releases,
for PCs that cannot use the Store, with the checksums and build attestation that let a researcher
check them; they are unsigned until a certificate of the project's own exists, and the Store comes
first until then ([decision](decisions/2026-11-28-windows-signing.md)). The submission, the policies it must meet, the package and the listing text are
in [microsoft-store.md](microsoft-store.md), [packaging-msix.md](packaging-msix.md),
[store-listing.md](store-listing.md) and [privacy.md](privacy.md).

On macOS (Apple Silicon, macOS 14 and later), a disk image attached to each GitHub release,
with FFmpeg and every licence inside. From 1.4.0 it is signed with an Apple Developer ID and notarised, so
Gatekeeper opens it without a detour through System Settings
([decision](decisions/2026-11-04-macos-notarisation.md)). Keys are
kept in the Keychain. A Mac App Store build of the same code, sent to Apple and not in the store
yet, runs in the App Sandbox, keeps the folders and files the researcher grants as security-scoped
bookmarks, asks for a source's folder before writing results beside it, and has no support link
([feasibility](decisions/2026-11-04-mac-app-store-feasibility.md),
[build](decisions/2026-11-04-mac-app-store-build.md)). Which version is in review, the setup at
Apple, the answers in App Store Connect and the steps are in [mac-app-store.md](mac-app-store.md).

The command line is carried by the direct installers: the Windows installer (x64 and ARM64) puts
`kalamu-cli.exe` in a `cli` folder of the app's own, the macOS disk image signs and notarises it
inside the app (`Kalamu.app/Contents/MacOS/kalamu-cli`), and the Linux `.deb` installs
`/usr/bin/kalamu-cli`. The Microsoft Store package carries it too, behind an execution alias. The
Mac App Store build and the AppImage do not: the first would need a sandboxed program sharing the
app's container, the second has no place on the PATH
([decision](decisions/2026-12-15-the-command-line-in-the-app.md)).
