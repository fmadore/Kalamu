# What to try by hand before 2.3.0

A short list for a Windows PC and a Mac. The automatic tests run on both, but they cannot ask a
provider's real service, open a file in Word, plug in a scanner or run a model on a graphics card.
In each part, what matters most comes first. With a page or two of each file, what is sent costs
less than $0.10 in all.

The [Windows pass](windows-test-pass.md) and the [Mac day](mac-test-day.md) hold what is left of
earlier versions. This page is written again for each version.

**Claude can do most of it.** Put your own files in the folder `mine` that its brief speaks of. On
the PC, give it [the Windows pass's brief](windows-test-pass.md#if-claude-runs-the-pass), without
its step 5. On the Mac, give it
[the Mac day's](mac-test-day.md#if-claude-runs-the-day-on-the-mac-itself), without its step 2. In
place of that step, write: *Read docs/hand-test.md on the repository's main branch and work through
it in order. The files in `samples` and `mine` may be sent to Mistral and Gemini.*

## Before you start

- [ ] **The live check is green.** It runs on Mondays, or when you start it: open [Live
  check](https://github.com/fmadore/Kalamu/actions/workflows/live.yml), then **Run workflow** (about
  $0.02). It is the first time Mistral's real service sends its answers as they are written, as
  2.3.0 asks it to.
- [ ] **The candidate is built.** Push the tag `v2.3.0-rc1` on `main`'s last commit
  ([how](development.md#releases)). Its draft, among the
  [releases](https://github.com/fmadore/Kalamu/releases), holds the installers and
  `kalamu-samples.zip`.
- [ ] **Your own files are ready:** a scan with a table on it, a chapter in Word that quotes
  documents you have in Kalamu, a Zotero collection exported as BibTeX, a photo of an open book, a
  PDF printed in Arabic, a page of an Urdu newspaper, and a text in Yoruba or Swahili.

## Once, on either computer

- [ ] **1. A table read by Mistral OCR** ($0.004 a page). In **New job**, choose **Extract text**,
  your scan, *Mistral OCR 4.1*, and the formats **Word (.docx)** and **Text (.txt)**. The table is a
  table in the review and in Word. Pasted into a spreadsheet, the lines of the text file fall into
  columns. `tbl-0.html` is nowhere.
- [ ] **2. A folder watched for your scanner** (the price of its pages). In a terminal, with one of
  your [pipelines](guide/workflows.md#pipelines-a-set-up-you-can-start-again). If the terminal does
  not know `kalamu-cli`, do step 12 first.

  ```bash
  kalamu-cli watch scans --pipeline Letters --ceiling 1
  ```

  Scan two pages into the folder, one after the other, or copy two photos there if no scanner is at
  hand. Each is read once, and whole. <kbd>Ctrl</kbd>+<kbd>C</kbd> ends the watch. If your scanner
  saves its pages on their side, add `--turn 90`.
- [ ] **3. A translation with a glossary** (about a cent). **Translate a text** on `bulletin.txt`,
  into English, with `commandant de cercle = district officer` under **Glossary**. The translation
  says *district officer*.
- [ ] **4. References from Zotero** (nothing is sent). In a project that holds the collection's
  PDFs, choose **Project**, then **Fill descriptions from Zotero**. The authors, the dates and the
  accents are right, and **Export descriptions** writes a table with a `citation_key` column.
- [ ] **5. An interview's quotations in your own program** (nothing is sent), if you have NVivo, MAXQDA
  or ATLAS.ti. On the page of an interview you analysed, choose **Export as a REFI-QDA project…**, and
  import the file there as a new project. Each passage covers the words quoted, not the ones beside
  them. A text file saved on Windows is the best one to try.

## On each computer

- [ ] **6. The update.** Install the candidate over the version you use. Your jobs, projects,
  settings and keys are there, and **Settings › About** says *Version 2.3.0*. A search in a project
  finds what it found before. The first one takes longer.
- [ ] **7. Your chapter's quotations.** In the project's **Search**, choose **Quotations**, then
  **Check a draft…**, with the chapter still open in Word or LibreOffice. The verdicts are right, those of
  the notes too, and **Open in the review** shows the page.
- [ ] **8. Words in context and the timeline**, in your largest project. List a common word, open one
  of its lines, and export the counts to Excel. Open **Timeline**. Neither makes you wait. Then
  choose French in **Settings › General** and look at both again: nothing is in English, and nothing
  is cut off.
- [ ] **9. A photo of an open book** (under a cent). In **New job**, choose **Turn or crop…**, then
  **Two pages side by side**, and read it with *Tesseract*. In the review, choose **Show text
  regions**, then **Draw a region** on the right-hand page, and **Read this region again…**. The box
  stays where you drew it, and the text is the right-hand page's. The **Original** button opens the
  photo.
- [ ] **10. The new offline models** (nothing to pay). In **Settings › Offline models**, download
  **Urdu Nastaliq OCR 2B** (2.7 GB) and read the Urdu page. You get the page's text, not noise. This
  model has never run on a graphics card. Now it did if `provenance.json`, beside the text, gives
  `vulkan`, `opencl` or `metal` as its `device`, and not `cpu`. Download **GigaAM Multilingual v2**
  (828 MB) too, and transcribe `interview.wav`, in English. Then **Omnilingual ASR 1B** (1.0 GB), with
  the same recording: its text has no capitals and no full stops, and its lines follow the pauses. On a
  computer with 16 GB of memory, also download **Sunflower 9B** (5.7 GB), under **Choose a larger
  language model**, and translate a text of several paragraphs in Yoruba or Swahili, then a subtitle
  file: every paragraph and every line comes back in its place. New job offers this model for
  **Translate a text** only.
- [ ] **11. An Arabic word in a searchable PDF** (nothing to pay). Read the Arabic PDF with
  *Tesseract*, as **Searchable PDF**. Open the result in Edge, or in Preview on the Mac, and look for
  a word, typed as usual. It is found, and marked where it stands.
- [ ] **12. The terminal beside the app.** Under **Settings › General › Command line**, choose **Add
  to the PATH**, or **Make the link** on the Mac. While Kalamu reads a long document, `kalamu-cli
  jobs` in a new terminal lists the job, and `kalamu-cli pause <JOB>` pauses it in the window.
- [ ] **13. A safety copy opened** (nothing is sent). This part was written again for 2.3.0, and your
  jobs are what it moves. In **Settings › Storage › Safety copies**, choose **Open this copy…** beside
  the newest one. Kalamu restarts with your work as it was that day. Then open the one marked **Set
  aside**: everything is back.

## On the Mac only

- [ ] **14. The disk image** opens with macOS's usual question and no warning. Under an account where
  Kalamu has never run, the app opens on **Welcome to Kalamu**.
- [ ] **15. The Keychain.** Read a page with `kalamu-cli run` and an online model. macOS asks whether
  it may use the key that Kalamu saved. After **Always Allow**, it no longer asks.

## On Windows only

- [ ] **16. A project file on the network**, if you have a shared folder. Save a small project there
  with **Save to a file…**, then open it with **Open a project file…**. Its documents and results are
  there.

## When you have finished

- **Something is wrong:** open an issue. Its fix needs a new candidate, on which you try again only
  what it touched.
- **You left a step out:** say so under *Known limitations*, in [the
  notes](release-2.3.0.md#known-limitations).
- **All is well:** go on with [the release](development.md#releases), from step 4.
