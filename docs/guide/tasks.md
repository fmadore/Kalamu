---
layout: guide
title: What Kalamu can do
nav: The tasks
order: 3
lede: Eight kinds of job, all started from New job and all checked the same way, side by side with their source.
description: Text extraction, transcription of recordings and YouTube videos, analysis, tables of contents, correction, translation and quick decisions in Kalamu.
---

[Français](fr/tasks.md)

## Extract text

For printed and handwritten documents as PDFs or images. Lines can be kept as on the page or
joined into running text. Pages are read one at a time or several together, and always
reviewed page by page.

With Mistral, **Mistral OCR 4.1** is the default for fast, unprompted OCR that returns layout
blocks (needed for searchable PDFs, ALTO and PAGE XML), while **Mistral 5 Nano** and **Mistral 5
Flash** take your prompt and read each page as an image (PDF pages are rendered to images before
sending) so the model reads handwriting and degraded scans directly.

Offline, **Tesseract** reads clean print for free and gives each word its place on the page.
For degraded print, old newspapers in columns, tables and African-language archives, three offline
OCR vision models (**LightOnOCR-3** 1B & 4B, **GLM-OCR** and **Soma-1X Lite**) also run on your
computer. Handwritten German, printed Arabic, printed Urdu and older Hebrew print each have a
[model of their own](offline.md#models-for-one-script). See [Working offline](offline.md).

![A handwritten page beside its transcription](../store/screenshots/windows/en/03-handwriting.png)
*Handwriting, read by a cloud model and checked against the page.*

## Transcribe audio and video

**Transcribe audio** takes recordings and video files on your computer (MP3, M4A, WAV, MP4, MOV,
WebM, MKV, AVI, MPEG) and
returns the text with speakers and timestamps. In the cloud, or offline with **Whisper**,
**Cohere Transcribe 2** or **GigaAM** (with offline **Speaker labelling** for all three), skipping silence and music.
In the review, the player follows the text: choose a line to hear it.
Speakers can be given their real names once, for the whole recording, under **Speakers** below
the transcript in its review.

With Whisper, Gemini Transcribe 1, OpenAI's GPT Transcribe or Mistral's Voxtral, New job offers
**Names and words to spell**: people, places and terms as you write them, one per line, or **Add
the names in this project's dictionary**. Whisper reads them on your computer; Gemini Transcribe
1 receives up to 1,000 terms on Google's servers as custom vocabulary, GPT Transcribe receives
them with each part of the recording on OpenAI's servers as words to listen for, and Voxtral on
Mistral's (the first 6,000 characters or so). They are hints: the model writes a name only when
it hears it. Gemini Transcribe 1, GPT Transcribe and Voxtral take no prompt (a plain
transcript needs none); GPT Transcribe and Voxtral are billed by the minute of recording, and
Gemini Transcribe 1 by the tokens it reads and writes. Left to detect the language, both Gemini
Transcribe 1 and Voxtral say which one they heard.

GPT Transcribe returns the text without timestamps: New job leaves **Timestamps** off for it and
says *This model cannot give timestamps*, and its transcripts cannot be exported as subtitles.

A long recording is sent in parts cut at pauses, joined again in one transcript: parts of up to
20 minutes, or shorter where a model takes less (12 minutes with Gemini Transcribe 1, which
labels speakers in no more than 15). Speakers' labels may differ from one part to the next. With
**Label speakers** off, Gemini Transcribe 1 is sent an hour at a time: fewer seams, at the same
price, since it is billed by what it reads and writes (pieces over 15 minutes are uploaded
temporarily through Google's Files API and deleted as soon as the answer returns). When you
choose a language for Gemini Transcribe 1, Kalamu sends all of its regional variants (for example
both European and Canadian French). If a cloud or own-server transcription returns no speakers
despite **Label speakers** being on, returns no text, or gives out-of-range timestamps, the
review view (and `kalamu-cli`) shows a warning banner while keeping the model's output intact;
answers caught in a repetition loop are rejected and retried automatically. New job counts the parts with the model
and settings chosen: in its diagram (*Cut at pauses into 3 pieces of about 60 min*) and, under a
recording of more than two hours, in the note *Long recording (…): it will be sent in 3 pieces*.

**Read a YouTube video** takes the links of public videos and reads them with Gemini, sound and
picture. Under the links, **What to ask of the video** offers five choices:

- **Transcript**: what is said, with timestamps and speakers, as for a recording.
- **Transcript with visual notes**: the transcript, with timed notes of what is seen (text on
  screen, slides, a change of scene, a document shown), each on a line of its own that begins
  with `[Visual: …]`. Subtitle files (SRT and VTT) leave the notes out; the other formats keep
  them.
- **Visual description**: what the video shows, scene by scene, with timestamps, the text on
  screen and the people, places and organisations named. Useful when the picture is the source:
  footage with little speech, a ceremony, a demonstration.
- **Summary**: what is said and shown, its main parts with timestamps, so each point can be
  checked against the video.
- **Closed questions**: ask a saved [quick decision](quick-decision.md) question set of the video
  with Gemini Decision 2 and get probabilities rather than free text.

The description and the summary are analyses: their answers come in fields, reviewed and exported
as any analysis is. Each choice starts from a ready-made prompt (*Transcript with visual notes*,
*Visual description, scene by scene*, *Video summary, with its main parts*) that you can change
like any other.

Whatever you ask for, Google reads the video itself from its link, in one call: nothing is
downloaded to your computer, and the video is billed by its length. A summary made from a
transcript, in a workflow of two steps, costs less but sees only the words. Reading YouTube links
is a preview feature of Gemini, and each video is read in one go, which suits videos up to about
two hours. In the review, the video plays from YouTube beside its transcript. On macOS and Linux, where YouTube's player does not play inside Kalamu, **Open on YouTube**
opens it in your browser, and a click on a line opens it at that moment.

![A transcript with speakers and timestamps beside the audio player](../store/screenshots/windows/en/06-transcript.png)
*A transcript: speakers, timestamps, and the recording to listen to while you check.*

## Analyse texts

An analysis asks the same questions of every document and returns the answers in fields you
define: a summary, the people, places and organisations named, the tone with a reason, themes
from your own list. It reads text files, Word files, PDFs, and the results of earlier jobs.

Ready-made analyses cover common needs, among them:

- a summary with keywords;
- people, places and organisations;
- the question, argument, methods and findings of a scholarly publication, for a literature
  review;
- **Image description and keywords**, for photographs, posters, maps and other images with
  little or no text: what is visibly there, the kind of image, and keywords.

In New job, the step *Which analysis should the model make?* shows each of them with a
sentence saying what it does, and under the one chosen, what it fills in.

Under **Prompts**, the field editor lets you write your own: name each field, say what kind of
answer it takes (a text, a list, a choice from your own list), and describe what you want.

Each text is sent whole, so it must fit in what the model reads at once: about 11,000 words for
the offline Gemma 4 models, far more for the cloud models. A text that does not fit is named
above **Start** in New job, and Start stays off until you choose another model or split the
text, for example: *long-text.txt is too long for Gemma 4 E2B: about 48,000 words, where it
reads about 11,000 at once. Choose another model, or split the text into shorter documents.*
Nothing is sent and no job is made. An interview is read in parts instead (below).

![An analysis: fields with their answers beside the document](images/en/analysis.png)
*An analysis, field by field, with the document it was read from.*

### An interview

An interview is analysed from its transcript. In the transcript's review, choose **Use this
text in a new job**, then **Analyse this interview**. One box asks **What is your research
about?**: a sentence or two helps the model pick out what matters to your work, and it may be
left empty. Tick **Keep this for my next interviews** to find it there next time. The model and
estimated cost are shown on one line; press **Analyse**. Closed without analysing (with
**Cancel** or <kbd>Esc</kbd>), the dialog keeps what you typed until you open it again, as long
as Kalamu stays open.

![Analyse this interview: the research question, the model, the estimated cost and your own themes](images/en/interview-dialog.png)
*Analyse this interview, with More choices open: the model and your own themes.*

Under **More choices** you can choose **Analysis approach** (**Themes and quotations** by
default, **Local terms and code-switching**, **Interactional and reflexive notes**, **Life
history and social ties**, **Group discussion and consensus**, or **Check indirect identifiers**), change the model, and type **Your own themes or interview
guide**, one theme per line (optionally with an inclusion definition after a dash or colon,
such as `Land tenure — how plots are inherited or disputed`). You can also tick **Include a
counter-reading pass (looks for tensions, counter-examples and silences against each theme)**. Each theme in the answer then says whether it comes from your list
or emerged from the interview, and a theme of yours the interview does not take up is listed as
missing rather than backed with weak quotations. An interview too long for the model to read at
once is read in parts, then brought together; Kalamu says so beside the cost.

The answer gives a summary, themes, keywords, named people/places/organisations (added to your project dictionary) and passages worth quoting, each with who speaks
and when: [Check an analysis](review.md#check-an-analysis) says how to check it. Beside the
transcript, Kalamu writes a Markdown memo (each quotation with its speaker and time), a JSON
file, and two tables, each as a spreadsheet for Excel (`.xlsx`) and as a CSV: the answer's
`.analysis.xlsx` and `.analysis.csv`, and `.analysis.quotations.xlsx` and
`.analysis.quotations.csv`, one row per quotation, with a column saying whether you added it.
The formats you chose in Settings are written as well.

![An interview's analysis beside its transcript: themes, where each comes from, and quotations with speaker and time](images/en/interview-review.png)
*Each theme says whether it comes from your guide, and each quotation can be heard where it is spoken.*

From a terminal, `kalamu-cli interview` does the same on a finished job: see [Analysing an
interview](command-line-jobs.md#analysing-an-interview-interview).

### A register or a directory as a table

An analysis set to *One row per entry* reads each page of a directory, a register or a list
into one row per entry, in the columns you define (surname, trade, address; date, name,
place). You check and correct each row beside its page and export one spreadsheet.

#### Entries that run over a page

Each page is read on its own unless you ask otherwise. When an entry begins at the foot of one
page and ends at the head of the next, or a clerk writes "the 14th of the said month" because
the month stands on the page before, tick **Read each page with the page before**, under
**Entries that run over a page** in New job. It is offered only for an analysis set to *One row
per entry*.

- **What it does.** Each page after the first is sent with the last entry read on the page
  before. A first row that is the rest of that entry is marked as continuing it. A value the page
  leaves incomplete stays in its column exactly as written; the full value goes beside it as
  *Inferred*, with the words it comes from, and only when those words are found in the page
  before's entry or in another entry of the same page. An inference whose words cannot be found
  is left out, and the review says how many were left out.
- **What it sends.** Each page goes to your model as usual, with that one entry as text: the
  model's own reading of the page before, never your corrections. Nothing of another document is
  sent: each file starts afresh.
- **What it costs.** About 360 more tokens a page, sent and written; New job shows what that
  adds to the job's price before you start. The pages of one document are read one after
  another, so a long register takes longer, though several documents are still read side by
  side. In **Cheaper** mode, these pages are still sent immediately, one by one, at the usual
  price rather than as a batch, since each page needs the answer to the one before it.
- **What is read again.** A page already read with the same entry before it comes from the
  cache and costs nothing. If a page is read again (it failed the first time, say), the page
  after it is read again only when that page's last entry now reads differently; at worst, every
  page after it.
- **In the review**, a line above the rows says what the page was read with (the first page, the
  page before, or why it was read alone). A continued entry says *Continues the last entry of
  page 3*; **Not a continuation** takes the mark away, **Mark as continuing the page before**
  puts it back. Under a cell, *Inferred* shows the full value and its words; the cross beside it
  removes it. Your changes are kept apart from the model's answer, like every correction.
- **In the table**, each text column gets an `(inferred)` column beside the others, then
  `inferred_from` (the column, the page and the words) and `continues` (the page whose last
  entry the row continues). A register read without the choice is exported as before.
- **One row per entry.** Beside the table, a second one ending in `.joined.xlsx` (or
  `.joined.csv`) puts each entry a page break cut back into one row: `pages` and `positions`
  say where its parts stand, and each text cell gives them in the pages’ order. Nothing is
  mended: a word cut by the break stays in two pieces. The first table keeps every row as it
  stands on its page. An entry continues only where the review says it does, so a mark you
  take away there parts the two rows here.

## Make a detailed table of contents

For a long document scanned in one piece: a newspaper or magazine issue, an archival file, a
book or a report. One model reads each page; a second, cheaper one combines the pages into one
entry per article or item, with its pages, authors, date or summary. Each entry can then become
an item of its own, whose pages are extracted, analysed or exported apart from the rest.

![A table of contents made from a newspaper issue](../store/screenshots/windows/en/09-contents.png)
*A newspaper issue, one entry per article with its pages.*

## Correct existing text

For text that a machine already read badly: the text layer of a PDF, a text file from a digital
library, or a text frozen from an earlier extraction. Before sending anything, Kalamu checks the
first pages of a PDF locally and warns if a page’s text layer cannot be read (wrong encoding,
garbled OCR, or letters drawn as shapes), naming the affected pages and offering **Extract text**
instead. A model corrects it page by page, keeping
the spelling and wording of the time, and every change is shown against the original so you can
inspect each one before accepting it. Choose **Printed document or newspaper** for printed text,
**Handwritten document or manuscript** for a transcription of handwriting, or **OCR correction
keeping the layout** to fix misread words line by line without moving words across lines so ALTO
XML, PAGE XML and a searchable PDF keep their positions.

When your source is a PDF or a frozen extraction and your chosen model reads images, **Page
images** offers **Send each page’s image alongside its text**. Ticking it sends each page’s
rendered image alongside its OCR text so the model can verify unclear words against the scan; it
costs more than correcting text alone (the estimate includes the image tokens), and **New job**
states above **Start** that each page’s image will be sent.

**Keeping word positions (ALTO, PAGE XML, searchable PDF).** If the text comes from a placed
extraction (Tesseract, LightOnOCR-3, Soma-1X Lite or Mistral OCR), **Results** offers **ALTO XML**, **PAGE
XML** and **Searchable PDF** (for PDFs) on the correction job too, laying the corrected text
back onto the frozen boxes (and falling back to a whole-page estimated block if a page was
heavily rewritten). In **Workflows**, the **Read and correct, keeping positions** example runs
Tesseract offline followed by vision-assisted line-for-line correction; in the workflow editor you
can set the document language for Tesseract and choose whether Step 2 sends each page’s image. Use
it only on pages
Tesseract already reads legibly: on degraded scans, complex columns, tables or handwriting that
Tesseract misreads heavily, extract directly with LightOnOCR-3 (offline) or Mistral OCR instead.

## Translate a text

Translate a text file, a PDF text layer, or your corrected output from an earlier job into your
chosen language, page by page, without summarising or omitting content and keeping proper names
as written. As with **Correct existing text**, Kalamu checks a PDF’s first pages locally before
sending and warns if the text layer cannot be read, offering **Extract text** instead. The review
screen displays the translation beside its source.

**A glossary, so a term is always translated the same way.** Under **Glossary**, write the terms
and names whose translation you want to choose, one a line, as *medersa | médersa = madrasa*: a
bar separates the spellings of one term, and the translation to use comes after the equals sign.
Capitals, accents and line breaks do not matter. Each page is sent only the terms found on it, so
a long glossary adds a few words to a page, which the estimate does not count, and a page that
holds none is sent as before. The model is asked to follow the glossary, and may inflect a term
to fit its sentence; the review is where you check that it did. Change a term later and start
again: only the pages that hold it are translated, and paid for, again. The terms sent with each
page are kept in `provenance.json`, and a pipeline you save keeps its glossary.

If you started the job from a project, **Add this project’s translations into …** fills the
glossary from [the project's dictionary](projects.md#translations-for-a-glossary).

## Quick decision

**Quick decision** asks the same few closed questions of every picture, PDF page, text file,
recording, video file or YouTube link
(is this page handwritten, which kind of document is it, how legible is it) and answers each with
how sure the model is, to sort a box of scans before reading any of it closely. The questions are
a question set you save in **Prompts** › **Question sets**. See
[Quick decision](quick-decision.md).

## One job after another

Any text you have checked can go straight into a new job with **Use this text in a new job**:
analyse it, correct it, or translate it, without reading the files again.

When you repeat the same chain often, save it:

- a **pipeline** is a job's settings (task, model, prompt, options) saved under a name with
  **Save as a pipeline**, to start the next batch in one click and to export for a methods
  section. To change one, save the new settings under its name: Kalamu asks before replacing it;
- a **workflow** runs several pipelines one after another on a folder or on a selection of a
  project's documents, pausing where you asked to check the text first. Each step is a job of
  its own, and running a workflow again pays only for the steps that changed. When a provider
  replaces a step's model, the workflow's page marks it *(replaced)* and offers **Use …** with
  the newer one; a model no longer served is marked *(no longer served)*.

![A workflow run stopped after its first step, with Continue, waiting for the text to be checked](../store/screenshots/windows/en/04-workflow.png)
*A workflow: extract, check, then analyse.*

From a terminal, `kalamu-cli workflows` builds workflows step by step and `kalamu-cli runs` runs
them: see [Workflows](command-line-pipelines.md#workflows-workflows).
