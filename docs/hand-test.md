# What to try by hand before 2.4.0

A short list for a Windows PC and a Mac. The automatic tests run on both, but they cannot ask a
provider's real service, open a file in Zotero, read your own documents or run a model on a graphics
card. In each part, what matters most comes first. What is sent costs less than $0.50 in all, most of
it for the long recording of step 2.

The [Windows pass](windows-test-pass.md) and the [Mac day](mac-test-day.md) hold what is left of
earlier versions. This page is written again for each version.

**Claude can do most of it.** Put your own files in the folder `mine` that its brief speaks of. On
the PC, give it [the Windows pass's brief](windows-test-pass.md#if-claude-runs-the-pass), without
its step 5. On the Mac, give it
[the Mac day's](mac-test-day.md#if-claude-runs-the-day-on-the-mac-itself), without its step 2. In
place of that step, write: *Read docs/hand-test.md on the repository's main branch and work through
it in order. The files in `samples` and `mine` may be sent to Mistral, OpenAI and Gemini.*

## Before you start

- [ ] **The live check is green.** On 28 December, Anthropic refused its three steps
  ([#559](https://github.com/fmadore/Kalamu/issues/559)): settle that first. Then open [Live
  check](https://github.com/fmadore/Kalamu/actions/workflows/live.yml) and choose **Run workflow**
  (about $0.02). Run it once more with the set `roadmap` and a ceiling of `1.50` (about $0.78): its
  step `roadmap-references` counts the references that a model of each provider leaves out or misreads.
- [ ] **The candidate is built.** Push the tag `v2.4.0-rc1` on `main`'s last commit
  ([how](development.md#releases)). Its draft, among the
  [releases](https://github.com/fmadore/Kalamu/releases), holds the installers and
  `kalamu-samples.zip`.
- [ ] **Your own files are ready:** two articles or chapters with a bibliography, as PDFs with their
  text; a PDF in Arabic that has its text too; the long recording whose transcript had minutes missing;
  an interview recorded too low; subtitles with their recording; and a chapter written in LibreOffice
  that quotes documents you have in Kalamu.

## Once, on either computer

- [ ] **1. A document kept on this computer, in two projects** (nothing may be sent). Put one document of
  a project in a second project, and mark the second **Keep on this computer**. In the first, choose an
  online model for **Meaning** in the search, for **Write an answer from these passages**, and for
  **Synthesise across interviews…**. Each is refused, and names the document.
- [ ] **2. A long recording read by Gemini Transcribe 1** ($0.19 an hour). Transcribe again the one that
  had minutes missing, without speakers. Every minute has its words, and each line its time.
- [ ] **3. A corrected transcript, as subtitles** (nothing is sent). On the page of a transcript you
  corrected with 2.3.0, choose **Subtitles (.srt)**, then **Export…**. Your corrections are there, and
  each subtitle has its time.
- [ ] **4. A PDF in Arabic** (about a cent a page). Give it to **Correct existing text**, or to
  **Translate a text**. In the review, the original reads in the right order, with its words apart.
- [ ] **5. The references of two articles** (about a cent each with *GPT-6 Luna* or *Mistral 5 Flash*, and
  15 with *Gemini Helium*). In **New job**, choose **Extract bibliographic references**. Kalamu finds the
  right pages. Beside them, count the works left out and those misread. Export the list as **RIS**, and
  open it in Zotero with **File › Import…**: the authors, titles, dates and accents are right.
- [ ] **6. A small literature review** (a few cents an article). Extract the text of the two articles.
  Then choose **Use this text in a new job** and **Evidence for a literature review**. In their project,
  open **Comparison table**. A passage opens the review at the page that holds it, and the table exported
  to Excel reads well.
- [ ] **7. A translation looked at again** (about a cent). **Translate a text** on `bulletin.txt`, into
  English. In the review, delete a paragraph of the translation and change a number: both are listed among
  the passages to read again.
- [ ] **8. Subtitles you already have** (nothing is sent). In **New job**, under **Transcribe audio**,
  choose **Import a transcript…**, then **Pair with a recording…**. In the review, a click on a line plays
  it.
- [ ] **9. A chapter written in LibreOffice** (nothing is sent). In the project's **Search**, choose
  **Quotations**, then **Check a draft…**, with the chapter still open. The verdicts are right, those of
  the notes too.

## On each computer

- [ ] **10. The update.** Install the candidate over the version you use. Your jobs, projects,
  settings and keys are there, and **Settings › About** says *Version 2.4.0*. A search in a project finds
  what it found before. The first one takes longer.
- [ ] **11. Who speaks, offline** (nothing to pay). Transcribe an interview that the model has not read
  yet, with **Label speakers**. The turns go to the right speaker. This part runs on another engine since
  2.3.0, tried on Linux alone so far. Then transcribe again the interview recorded too low, with the model
  that left sentences out: they are there.
- [ ] **12. The new offline models** (nothing to pay). In **Settings › Offline models**, download
  **Omnilingual ASR 1B** (1.0 GB) and transcribe `interview.wav`, in English. Its text has no capitals and
  no full stops, and its lines follow the pauses. On a computer with 16 GB of memory, also download
  **Sunflower 9B** (5.7 GB), under **Choose a larger language model**. Translate a text of several
  paragraphs in Yoruba or Swahili, then a subtitle file: every paragraph and every line comes back in its
  place. New job offers this model for **Translate a text** only.
- [ ] **13. Reprints in your largest project** (nothing is sent). In **Search**, choose **Reused
  passages** and a newspaper article. The answer comes in a few seconds, and the words that differ are
  marked in both texts. Say what one of them is, close Kalamu, and look again: your decision is there.
- [ ] **14. Every screen, once**, in the light theme and in the dark one, then in French
  (**Settings › General**). Nothing is cut off, and nothing is in English. The new ones are **Reused
  passages**, **Models**, **Comparison table**, **Reviewed selection** and the import of a transcript.
- [ ] **15. An answer you do not wait for** (under a cent). Ask an online model for **Write an answer from
  these passages**, and press **Stop waiting**. Ask another question, and quit Kalamu at once: it says that
  an answer is awaited. Once you are back, asking the same two again costs nothing.
- [ ] **16. New files in a folder** (nothing is sent). Add two files to a folder that a project's documents
  came from, then open the project. A line above the table says that there are two, and **Add what is new…**
  adds them.
- [ ] **17. Names merged by a model on this computer** (nothing to pay). In the dictionary, take a field of
  a few hundred names. Look at **Possible variants** first, then ask *Gemma 4 E4B* for its **Proposed
  merges**. Most of those it calls certain or likely are right.

## On the Mac only

- [ ] **18. The disk image and the Keychain.** The disk image opens with macOS's usual question and no
  warning. Read a page with `kalamu-cli run` and an online model: macOS asks whether it may use the key
  that Kalamu saved. After **Always Allow**, it no longer asks.

## On Windows only

- [ ] **19. A screening from PowerShell** (under a cent). In a folder of texts or scans, with one of your
  question sets, here *Press*:

  ```powershell
  Get-ChildItem -Name > list.txt
  kalamu-cli run --task quick_decision --questions "Press" --files-from list.txt --project "Press" --make-project
  ```

  The files are in the project, with readable titles. On the job's page, **Sort and decide** takes two
  questions together.

## When you have finished

- **Something is wrong:** open an issue. Its fix needs a new candidate, on which you try again only
  what it touched.
- **You left a step out:** say so under *Known limitations*, in [the
  notes](release-2.4.0.md#known-limitations).
- **All is well:** go on with [the release](development.md#releases), from step 4.
