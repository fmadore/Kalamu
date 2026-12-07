# Mac test day: results

Checklist: `mac-test-day.md` from `main` at 5100bf1c (with `windows-test-pass.md` and
`store-listing.md`). Candidate: `Kalamu_1.13.0_aarch64.dmg`; H1's starting point:
`Kalamu_1.12.0_aarch64.dmg`, both already in this folder.

## The Mac

- **Chip and memory**: Apple M1, 8 GB (the slowest Mac Kalamu runs on: times written down in
  A4, A7, A8, B9). Gemma 4 E2B needs everything else closed, Ollama included.
- **macOS**: 26.7.3 (25G342).
- **Display**: 1920 × 1080 at the start, not 1440 × 900 (Part F needs a 16:10 size).
- **Samples and screenshot material**: already unzipped. `mine/` (for H3, H4, H10) is absent.
- **Ollama**: the app is installed; its server was not running at the start.

## Steps

### H1. The update over 1.12.0: passed

- 1.12.0 installed from its disk image (checksum matches the published release). Keys for
  Gemini, OpenAI, Claude and Mistral pasted by the maintainer; each *Test* says the key works.
- Tesseract French downloaded (4 MB). `bulletin-page.jpg` read with Tesseract 5, French: done in
  a few seconds, text, Word, JSON and provenance written beside it.
- Project *Bulletin de l'AOF, 1957* made, the job added through *Add an existing job*. Kalamu quit.
- Note, not a Kalamu fault: a background (non-frontmost) click on the language list's option
  closed the list without choosing; Return chose it. Finder's open panel needs the app in front.
- After A1 installed 1.13.0 over it: the window opened with the job and the project in the
  sidebar, the four keys saved, and Gemini's *Test* answered at once, so no Keychain prompt held
  it up (macOS system dialogs are hidden from computer use, and the maintainer saw none).
- Settings › General › Safety copies lists "Dec 6, 2026 · Before an update" and a daily copy.
- Settings › About: "Version 1.13.0"; "To cite Kalamu in a publication, give the version above
  and its DOI: https://doi.org/10.5281/zenodo.24730622"; the link opened Safari.

### A1. Gatekeeper: passed

- Candidate image marked quarantined as the brief says, opened (mounted read-only with
  quarantine), Kalamu dragged onto Applications, Finder asked to replace the older item:
  *Replace*. `spctl`: accepted, "Notarized Developer ID", Developer ID Application:
  Frédérick Madore (3HMSG8WB7K).
- First open: macOS asked once whether to open an app downloaded from the internet, naming the
  developer; answered *Open* by the maintainer (computer use may not touch system dialogs).
  No "damaged" or "unidentified developer".

### A2. The window: passed (one minor note)

- The window opens; sidebar, New job and Settings show without error; About gives 1.13.0.
- Shortcuts read ⌘: the scan's hint "⌘ + wheel: zoom · drag: move · double-click: zoom in";
  Glossary › Keyboard writes ⌘F, ⌘+, ⌘−, ⌘0, ⌥→, ⇧F; the review's *Mark as reviewed* shows ⌘↵.
- Minor: Glossary › Keyboard, "On a name in an analysis: the menu to rename or remove it" lists
  "↵ or Space or ⇧F10 or Menu key". ⇧F10 and the Menu key are Windows keys; a Mac keyboard
  has no Menu key. Not tried whether ⇧F10 does anything here.
- Help menu holds only "Kalamu Website" and "Report a Problem…".
- 1.13.0's job page no longer shows the *Latest result* text block 1.12.0 showed (by design?).

### A3. The Keychain: passed

- Keys pasted in 1.12.0, Kalamu quit, 1.13.0 opened: all four keys there, Gemini's *Test*
  works, no password prompt.

### A4. Whisper with Metal: passed

- Whisper Base (60 MB) downloaded in a few seconds; the voice-detection model
  (`ggml-silero-v5.1.2.bin`, 0.9 MB) came with it; Settings shows no separate entry for it.
- `interview.wav` (21 s) transcribed in about 12 s on the M1. `interview.provenance.json`
  holds `device = metal`, `vad = true`, `vad_model = ggml-silero-v5.1.2` (as `request` name/value
  pairs, not top-level `"device"`/`"vad"` keys as the checklist words it).
- `interview-two-speakers.wav` (1 min 30) paused 2 s after starting: "Paused" within a second,
  Kalamu's CPU at 0 % three seconds later; resumed, it finished; the transcript is right.
- Notes: New job's Whisper model menu defaults to Large v3 Turbo, which is not downloaded, and
  does not say which models are on this computer. After a job, New job falls back to Mistral as
  the transcription provider rather than the last one used.
- Note: starting a second model download while one runs shows a toast "Another model is
  downloading; wait for it to finish. (Another model download in progress)": the parenthesis
  repeats the raw error, and the toast stayed until closed.

### A5. The player: passed (sound not checked)

- Play: the time runs. A click on the 00:00:47 line moved the player to it; the line is marked
  on the left and the passage in the text on the right, kept in view, and the mark follows
  playback (00:00:58 ten seconds later). Whether sound comes out was not checked: computer use
  cannot hear.

### A6. Tesseract: passed (one note on the checklist)

- `bulletin-page.jpg`, Tesseract 5, French, with ALTO XML, PAGE XML and *Searchable PDF* ticked:
  done in a few seconds; `….tesseract-5.alto.xml` and `….tesseract-5.p0001.page.xml` written,
  but no PDF. New job's *How it works* says "The searchable PDF for PDF files only", so this is
  by design and the checklist's A6 asks for something the app does not offer for an image.
  The form lets *Searchable PDF* be ticked for an image without saying it will be skipped.
- So the PDF was tried on `daily-nebraskan-1911.pdf` (1 page), Tesseract, English: New job said
  "Language data not yet on this computer: English. Download it once in Settings, then start",
  and its *Download in Settings* button opened Settings at English ("New job needs this
  language. Download it here."); back in New job the form was kept. The page took about 30 s on
  the M1; `daily-nebraskan-1911.searchable.pdf` written. In Preview, a search for "University"
  highlights exactly over "UNIVERSITY" in the masthead line.
- Note: Settings showed Whisper Base "In use by a job" while no job was running.

### A7. The OCR vision models with Metal: passed

- LightOnOCR-3 1B (1.1 GB) and GLM-OCR (1.4 GB) downloaded, one after the other (Kalamu takes
  one model download at a time). Both read `bulletin-page.jpg` correctly on the M1:
  LightOnOCR-3 in 38 s, GLM-OCR in 19 s (`ocr-models/speeds.json`, and Settings › Offline
  models: "On this computer, with its graphics processor: about 38 s a page" / "about 19 s").
  New job shows the same figure under the model. Both `provenance.json` name `device = metal`
  (llama.cpp 0.9.0-dev, commit 762bb84).
- LightOnOCR-3's blocks show as boxes under *Show text regions*.
- Note: LightOnOCR-3's text keeps Markdown marks; the review shows them literally
  ("*Dakar, le 3 mai 1957*" with asterisks, "#" headings removed but italics not).
- Note: after a click on *Download* (Gemma 4 E2B), the row still read "Not downloaded" for 2-3
  s; a second click then raised "Another model is downloading" for its own download.


### A9. The window closed for a whole job: passed

- Tesseract (English) on `daily-nebraskan-1911-issue.pdf` (4 pages) started, window closed at
  once with ⌘W. Kalamu asked first: "Jobs are still running. They can keep running in the
  background, with Kalamu in the menu bar. Or quit now: the jobs pause, finished pages are
  kept, and you resume them next time from Jobs." (*Cancel*, *Pause and quit*, *Keep running in
  the background*). The checklist does not mention this question; it reads well.
- *Keep running in the background*: Kalamu stayed in the Dock, its icon in the menu bar. The
  job finished in under a minute; the maintainer saw the notification that it finished. A
  click on the Dock icon opened the window on the job, done, 4 of 4.
- Not checked: the menu bar icon's progress while running (too short a job to catch).
- Note: New job does not remember the last Tesseract language; English had to be chosen again.

### A10. ⌘Q while a job runs: passed, with a failure on a resumed page (see problems/)

- LightOnOCR-3 on `daily-nebraskan-1911-issue.pdf` (4 dense newspaper pages): page times on
  the M1, 113 s and 134 s. At 2 of 4, ⌘Q: Kalamu asked first, with the same question as A9
  ("Jobs are still running…", *Cancel* / *Pause and quit* / *Keep running in the background*).
  Differs from the checklist: it does not say how many pieces are in flight, and the button
  is *Pause and quit*, not *Quit now*. *Pause and quit* quit at once; no `llama` process left.
- Next launch: the sidebar's foot "To resume: daily-nebraskan-1911-issue.pdf, Paused · 2 of 4
  pieces" with **Resume**; resumed ("… resumed." toast), it read only pages 3 and 4 (the log
  has no new read of pages 1-2).
- **Failed**: page 3 read (159 s), but page 4 failed: "Done with errors, 3 of 4 pieces · 1 failed",
  with "Unexpected response from the provider: The offline model's engine failed:
  1:09.557.654 E error: Insufficient Memory
  (00000008:kIOGPUCommandBufferCallbackErrorOutOfMemory)". Screenshot:
  `problems/A10-lightonocr-metal-out-of-memory.jpg`. 8 GB M1, nothing heavy open (Claude, Finder,
  Safari; 80 % memory free reported a few minutes before; Gemma's 4.3 GB download had just
  finished). *Retry failed pages* then read page 4 in 98 s, so not reproducible at once.
  Expected: on an 8 GB Mac a Metal out-of-memory error either avoided or explained in words a
  researcher can act on ("close other apps / retry"), not the engine's raw line.
- The failure is not in `~/Library/Logs/Kalamu/kalamu.log.*` at all (the log has only the
  successful page reads), so the diagnostics file would not show it.

### A8. An offline analysis: passed

- Gemma 4 E2B (4.3 GB) downloaded. *Analyse texts* › *Summary and keywords* on `bulletin.txt`
  with Language models (on this computer) › Gemma 4 E2B: finished in about 35 s on the M1, with
  both fields answered (a faithful French summary; keywords). Provenance: `device = metal`.
- Note: as for Whisper, the model menu defaulted to Gemma 4 E4B, which is not downloaded
  ("This offline model has not been downloaded yet"), while E2B was; *Start* stayed enabled.

### A11. Consent before the first online job: passed

- `dodington-1755.jpg` with Google Gemini (Gemini 4 Hydrogen): before sending, Kalamu asked once,
  naming Google Gemini, saying what is sent, and giving the privacy page
  (kalamu.frederickmadore.com/privacy); *Send*. Done for $0.018, read well. (The README's note
  that Gemini refuses this image is out of date.)
- The second Gemini job (A12) asked nothing.

### A12. YouTube: failed (the player does not play in the window)

- New job › Transcribe YouTube, `https://www.youtube.com/watch?v=jNQXAC9IVRw` ("Me at the
  zoo", 19 s), Gemini 4 Hydrogen, results to `youtube/`, stop at $0.25. No consent dialog.
  Done in about 3 s for $0.006; txt, docx, srt, json and provenance written; transcript right.
- Note: on the job page the file row read "0/1" with an empty bar for a moment after "Done
  1 of 1"; it caught up to 1/1 within seconds.
- **Failed**: in the review, the player showed "Me at the zoo, Plays from YouTube, in its
  privacy-enhanced player"; a click on play turned it into "This video cannot be played here:
  its owner may not allow it, or this computer is offline." with *Open on YouTube*. This video
  allows embedding and the Mac is online. Screenshot: `problems/A12-youtube-player-cannot-play.jpg`.
  Likely cause (not confirmed, no web inspector): on macOS the page's origin is
  `tauri://localhost`, a custom scheme, so `origin=` names it and WebKit sends no `Referer`
  to youtube-nocookie.com; YouTube now refuses embeds without a referrer (its errors 152/153).
  `youtube.test.ts` only covers `http://tauri.localhost` (Windows). Nothing in the log.
- *Open on YouTube* opened Safari on "Me at the zoo - YouTube": passed.

### A13. A folder with accents: passed

- `interview.wav` and `bulletin-page.jpg` copied into `~/Documents/Données Frédérick`. Both
  read there (Tesseract 5 French; Whisper Base), results written beside them, and the
  folder icon (*Show in Finder*) next to `bulletin-page.txt` opened Finder on "Données
  Frédérick" with the file selected. The review's player plays the wav from that path.
- These two came from Kalamu's cache (same bytes as earlier jobs; the review's foot reads
  "ggml-base-q5_1 · From cache"), so the engines didn't read the accented path. To be sure,
  files with new bytes and accented names too: `entretien-réencodé.m4a` (an AAC re-encode,
  Whisper Base: fresh transcript, its line breaks differ) and `page-réimprimée.jpg` (a JPEG
  re-encode, Tesseract French: right text). Results written beside them under their accented
  names (`entretien-réencodé.txt` …, `page-réimprimée.txt` …).
- Note: the language and the Whisper model are still not remembered between jobs (French and
  Base chosen again for each).

### A14. WebKit at real sizes: passed (notes)

- The window's minimum is exactly 640 × 560, so "narrowest" and "640 × 560" are one size. There
  Kalamu folds the sidebar into an icon bar. New job (top to bottom), a project, Settings
  (API keys, Offline models), the jobs list, a job page and a text review: nothing scrolls
  sideways or overlaps. Full screen (View › Toggle Full Screen): New job, the project,
  Settings and the review are fine.
- Note: at 640 × 560 New job's cost panel is pinned at the bottom and takes about a third of the
  height, leaving roughly 200 pt for the form; and the text review stacks the scan above the
  text with only about 80 pt for the scan.
- Note: ⌃⌘F (macOS's Enter Full Screen) opened Kalamu's *Search this document* bar in the review
  instead: the app seems to take ⌃⌘F as ⌘F. View › Toggle Full Screen worked.
- Note: in full screen, Settings' key fields stretch across the whole width.
- #192: text review of `page-réimprimée.jpg` at full height, window narrowed slowly by its right
  edge (about 20 pt steps, 0.4 s apart) from 1920 pt: around 1300 pt wide the scan stops
  overflowing (it fits, back at the top). Held still there, the scan stayed put (no
  flicker between frames 1.5 s apart). Crossed narrowing only: widening back across the point
  meant dragging over Safari's window, which computer use may not touch.
- Settings › Offline models again shows Whisper Base "In use by a job" with no job running.

### A15. French: passed

- Settings › General › Language of the interface › Français: the whole window switched at once.
  New job (top to bottom), a job page, the text review, the project, Chaînes de traitement,
  Prompts, Glossaire, Paramètres (Général, Dépenses, À propos): all in French. The macOS
  menu bar stays English (known). Prompt texts stay English by design ("Les prompts … gardent
  leur propre langue").
- Dépenses: 0.024 $ in all, 17 calls, which matches A11 ($0.018) and A12 ($0.006).
- Put back afterwards: language and theme both "Same as the system" again, as at the start
  (the theme had been set to "Clair" by a mis-aimed click and was restored too).

## Part H (on the disk image's copy)

### H2. New job: the model, then the prompt: passed (one part not tried)

- Extract text on `bulletin-page.jpg`: *03 Which model should do the work?* comes before *04 Which
  prompt should the model follow?*; the prompts are cards with a sentence under each. With
  Tesseract: "Tesseract 5 takes no prompt: it works its own way, so there is nothing to choose
  here."
- Analyse texts has nine analyses, shown as cards. Two copies of *Summary and keywords* made in
  Prompts (Duplicate) to get eleven: step 04 became one menu. It is a native macOS pop-up, so
  it lists all eleven over the page, the page cannot scroll while it is open, and Esc closes it.
  Copies deleted afterwards.
- *Read or change these instructions in Prompts* opened *Printed or typed document*; a sentence
  added to the per-page request and *Save* ("Edited", *Reset to default* appears); *Back to New
  job*: the form as it was left, file included, with a *Start over* button now at the top.
  Prompt reset to default afterwards.
- At 640 pt wide and 150 % (⌘+ three times, "Interface size: 150%"): steps 03 and 04 hold
  together (one column, nothing cut or overlapping); ⌘0 back to 100 %.
- Not tried: the 640 pt / 150 % view in French (French at full width was checked in A15).
- Note: in Prompts, *Delete* removes a prompt at once, with no question and no undo seen.

### H5. Pseudonyms: passed (keyboard part and TestFlight not tried)

- *People, places and organisations* on `bulletin.txt` with Gemma 4 E2B: done in under 45 s.
  It found Dakar, Bamako, Kayes, Bafoulabé, Ségou, Mopti, but as "people" only titles
  ("Gouverneur général; imam"): the sample names no person. Job added to the project
  *Bulletin de l'AOF, 1957* (*Add an existing job*, "1 file added to the project").
- Dictionary › *Pseudonyms* adds a *Replace with* column and the warning that a pseudonymised
  copy is not anonymous. Places: Bamako › *Suggest* gave "Place 1", *Save*; Dakar › "Place 2".
- The document's page › *Show the pseudonymised copy*: "Bamako → Place 1, 2 times", "Dakar →
  Place 2, 2 times", names marked. A click on a mark puts "Dakar" back ("1 left as written"); a
  second click replaces it again.
- *Export the pseudonymised copy…*: Finder's save panel offered `bulletin (pseudonymised)`;
  `samples/bulletin (pseudonymised).txt` read with `cat`: no Dakar or Bamako left (0 matches),
  "Place 1"/"Place 2" in their place.
- *Save the replacement table…*: one save panel wrote both `… replacement table.xlsx` and
  `… replacement table.csv` (field, label, forms, replacement; Bamako → Place 1, Dakar →
  Place 2). Toast: "Replacement table saved. It links every pseudonym to the real name: keep it
  apart from the copies you share."
- Note: both exports are written with permissions `-rw-------` (owner only).
- Not tried: the marked names from the keyboard (needs keyboard navigation turned on: Part C),
  and the TestFlight build.

### H6. An answer from the passages found: passed with Gemini; Gemma's answer wrong

- EmbeddingGemma 2 (310 MB) downloaded (Search › Meaning › *Open Offline models* lands at the
  top of Offline models, not at EmbeddingGemma). The project prepared ("2 passages to prepare,
  1,487 characters") in about 15 s. Question: "Who met the Governor and what did they ask for?":
  `bulletin-page`, similarity 0.66.
- **Gemma 4 E2B on Metal**: "Written on this computer by Gemma 4 E2B; nothing is sent." / "On
  this computer, at no cost." Answer in under 15 s on the M1, but it was "The passages found
  do not answer this question.", which is wrong: the passage names the delegates of the
  Mission catholique and the Union culturelle musulmane and their request for evening classes.
  (Either the small model's answer, or its quotations failed Kalamu's word-for-word check and
  were dropped; the panel does not say which.)
- **Gemini 4 Hydrogen**: "Sent to Google Gemini: your question and the passage closest to it,
  from 1 document, numbered (1,102 characters). No title or file name is sent." *About $0.007*;
  *Write the answer*: two right sentences, each with its quotation; cost $0.006. A quotation
  opened the review of `bulletin-page.jpg` with a search for its first words, highlighted.
- *Copy the answer*, `pbpaste`: question, the two sentences with [1], the passage with its
  quotations, and "Written by a model only from these passages, each quotation checked by
  Kalamu to stand in its passage." (Accents right when read as UTF-8.) The quotations keep the
  OCR's line breaks, one with a blank line inside it.
- The same question again (both Gemma and Gemini): "Asked before: the answer kept is shown
  again, at no cost.", and the answer came back with "Asked before: shown again at no cost."
- Note: going back from the review (its ←) empties Search: the question, results and answer are
  gone, and the question has to be typed again.

### H7. A copy in a second place: passed, with one issue (TestFlight part not tried)

- `~/Documents/Kalamu second place`: Kalamu said what the copy holds and that iCloud Drive may
  sync it; **Keep a copy there** wrote one copy (`jobs-daily-2026-12-06-134828.sqlite`, 0.36 MB)
  in `Kalamu safety copies`; **Show in Finder** opened it.
- **Issue: contradictory messages on a small disk.** With a 50 MB disk image as the place, the
  toast said "A copy is now kept there too" while the panel said "No copy was put there: its
  disk would have been left with too little free space (52 MB free)". Cause: `SPARE_BYTES` is
  1 GiB (`crates/store/src/protect.rs:36`), so any disk with under ~1 GiB free is refused, even
  for a 0.36 MB copy. The refusal is defensible, but the toast should not say a copy is kept,
  and the panel could say how much must stay free (1 GB). Screenshot:
  `problems/H7-second-place-small-disk.jpg`.
- With a 2 GB disk image (`/Volumes/KalamuCopies2`), choosing it said Kalamu cannot tell
  whether a service syncs the folder, then wrote the copy. Quit, ejected, reopened: no launch
  error; Settings: "This folder cannot be reached just now (a drive not plugged in, or a
  service signed out), so no copy was put there. Kalamu tries again the next time it opens."
  Log: `the second place for copies cannot be reached reason=/Volumes/KalamuCopies2 is not there`.
- Mounted again: no error. **"The next launch sends the copy" not fully tried**: no newer
  daily copy exists until tomorrow. Deleting the copy from the folder and relaunching did not
  send it again, which is by design (`second.rs:162`: "Told by the record, never by the file,
  which may be online only"); Settings still said "Copy there: Dec 6, 2026" with the file gone.
  The checklist expects the TestFlight build to resend a deleted copy with no question: check in
  Part E whether the bookmark path differs, or correct the checklist.
- Project kept on this computer: choosing a second place was refused with a toast naming the
  project ("The project "Bulletin de l'AOF, 1957" is kept on this computer, so no copy of your
  job database may leave it: a copy holds every project"). The folder picker still opens first.
  A place chosen *before* the project was kept stayed shown as "Copy there" with no warning
  until the next send. Lock lifted afterwards (dialog asked first).
- Not tried: iCloud Drive (off on this Mac), the TestFlight build.

### H8. A copy opened from another folder: passed (TestFlight part not tried)

- Backed up the current database myself first (`db-current/jobs-current-1602.sqlite`, 18 jobs,
  integrity ok), in case the way back failed.
- **Open a copy from another folder…** (a file picker) with H7's copy in `~/Documents/Kalamu
  second place`: Kalamu checked it, listed it as "Dec 6, 2026 · From another folder", and asked
  ("Open the copy of Dec 6, 2026 in place of your job database? Kalamu will restart. Your
  database as it is now is kept in the copies folder…"). **Open and restart**: Kalamu restarted
  on the 14:48 copy (no jobs, no project); the database as it was became
  `jobs-set-aside-2026-12-06-150347.sqlite`, shown in Settings as "Set aside · 2 MB" with a
  note that Kalamu never deletes it. A before-update copy was also made at that restart.
- The way back from inside the app: **Open this copy…** on the set-aside line, same question,
  restart: 18 jobs and the project are back; a word search for "Bamako" finds its 2 matches.
  (The first restart logged "deleted jobs removed from the search index jobs=2"; the search
  still worked after the way back.)
- Not tried: the TestFlight build from a folder never given to the app.

## Part G (on the disk image's copy)

### G1. Text size in WKWebView: passed, with one layout note

- ⌘+ four times: toasts "Interface size: 110%", "125%", "150%", then "150%, the largest"; the
  layout reflowed at each step. ⌘− twice: 125%, 110%; ⌘0: 100%.
- At 150% and 640 pt wide: New job holds together (sidebar becomes an icon bar; the cost panel
  takes nearly half the height). Settings holds together (tabs wrap onto two lines).
  **The review is cramped**: the scan pane gets a strip of about 60 pt, mostly covered by the
  zoom toolbar (`problems/G1-review-640-150-scan-strip.jpg`). Usable through the text, but the
  scan is not.
- In the review, ⌘+ / ⌘0 zoom the scan (to 144%), not the interface, with no toast. That seems
  intended, but worth knowing: the interface size has to be changed from another page.
- Scan sharpness at 125%: by eye from captures, as sharp as at 100% (drawn smaller, as the pane
  is narrower).
- Launch at 125%: a blank white window, then 125% directly; no 100% frame seen (screenshots
  ~0.3 s apart). Size restored to 100%.

### G2. Moving the data folder: passed, with two notes (iCloud and TestFlight not tried)

- **Move…** to `/Volumes/KalamuData` (a 12 GB disk image): Kalamu asked first ("Copy 7.3 GB
  into /Volumes/KalamuData/Kalamu? That disk has 12.6 GB free…"), copied with progress
  ("927 MB of 7.3 GB, 13 of 25 files"), checked it in 46 s, then offered **Restart now** /
  **Cancel the move**. After the restart: every job and the project found; Kalamu has
  `/Volumes/KalamuData/Kalamu/jobs.sqlite` open; `Kalamu location.json` sits beside the usual
  folder, which stays as it was.
- Quit, ejected the disk, started Kalamu: before any window, a question appears, drawn by
  macOS's UserNotificationCenter (an `rfd` dialog before the app's loop), so computer use can
  neither see nor press it. Its text, from `src-tauri/src/start_failure.rs:277`: "Kalamu's data
  folder cannot be found. Kalamu's data was moved to /Volumes/KalamuData/Kalamu, which cannot
  be found. If it is on a disk that is not connected, quit, connect it, and open Kalamu
  again. Kalamu can also open with the folder on this computer, … as it was before the move.
  Work done there is not in the moved folder." Buttons: **Use the folder on this computer**,
  **Quit**. The same dialog came back at a second launch.
- The maintainer confirmed the dialog's title, text and buttons on screen; they match the code.
- **Note: a quit command answers it with the default button.** My first attempt quit the
  windowless Kalamu with `osascript … quit`; the log then shows "the moved data folder cannot
  be found; the usual one is used for this launch", so the quit was taken as **Use the folder
  on this computer** (the default button) and Kalamu ran ~20 s on the old folder. A researcher
  who quits from the Dock while this question is up would likewise get the old folder, not
  Quit. Worth making Quit the default, or treating "no answer" as Quit.
- Second time, the maintainer pressed **Quit**: Kalamu ended; the pointer still named the moved folder.
  Disk mounted again, Kalamu opened on `/Volumes/KalamuData/Kalamu` with all 18 jobs, and
  Storage said "The previous data folder, /Users/m1/Library/Application Support/Kalamu, is no
  longer used. You may remove it."
- Moving back with **Move…** to `~/Library/Application Support` was refused: "…/Kalamu
  already holds files: choose an empty folder, or another place." There's no way back to the
  usual folder in the app while the old one exists. Restored by quitting and moving
  `Kalamu location.json` aside (kept as `G2-Kalamu-location.json`); Kalamu is back on the
  usual folder with 18 jobs. Disk image ejected.
- Not tried: a folder in iCloud Drive (off on this Mac); the TestFlight build's Storage text
  (Part E).

### G3. A ceiling, after a restart: passed, with one note (Numbers not installed)

- Gemini 4 Hydrogen, Extract text, `daily-nebraskan-1911-issue.pdf` (4 pages); estimate
  $0.081; **Stop at (USD)** `0.02`. Paused at 2 of 4 pieces: "Paused by Kalamu: this job has
  cost $0.053, which reached its ceiling of $0.020. Nothing more was sent; finished pieces
  are saved, and nothing is sent or paid for twice. To go on, set a higher ceiling or none."
  with **New ceiling**, **Resume with this ceiling**, **Resume without a ceiling**.
- **Note: the overshoot is large for a small ceiling.** $0.053 is 2.6× the $0.020 ceiling,
  because the first two pages were sent together ($0.025 + $0.027). The form says so ("calls
  already sent are paid"), but a ceiling below one page's cost × the calls sent at once can't
  hold. Kalamu could send one call at a time while the ceiling is less than a few pages' cost.
- ⌘Q, opened again: the job is still "Paused · 2 of 4 pieces" under Unfinished and "To resume",
  with the same notice.
- Settings › Spending: $0.083 in all for December (21 calls). **Export as a spreadsheet…**
  (save panel in `samples/`, toast "Spending exported.") wrote `Kalamu spending.xlsx`
  (one sheet, "Table") and `Kalamu spending.csv` beside it: 26 rows, $0.0828 in all, Gemini's
  two pages at $0.025174 and $0.027357. Both files are -rw-------. **Numbers is not installed**
  on this Mac, so "Numbers opens it" is not tried; the .xlsx is well formed.
- The job is left paused (not resumed: no further spend).

### G4. A lost connection and the Mac kept awake: half passed, half not tried

- During the G3 job, `pmset -g assertions` listed `pid 53969(kalamu) PreventUserIdleSystemSleep
  named: "Kalamu is running a job"`; once the job paused, nothing for Kalamu.
- **Wi-Fi off mid-job: not tried.** This Mac mini is on wired Ethernet (en0; Wi-Fi en1
  inactive), and that link carries the remote session and Claude's own connection, so cutting
  it would end the test day. Try it on a Mac with Wi-Fi and local access, or with the network
  link turned off by someone at the machine.

### G5. A library's address in the sandbox: for Part E (TestFlight build only)

## Part D

### D2. A crash (`kill -9`): passed

- LightOnOCR-3 on `daily-nebraskan-1911.pdf` (1 page); `kill -9` on Kalamu while
  `llama-mtmd-cli` read the page. 2, 5, 10 and 20 s later: no `llama`, no `ffmpeg`, no
  Kalamu. Opened again: log "files of interrupted offline runs deleted swept=1" and "jobs
  interrupted at last close count=1"; the job shows **Interrupted** ("This job stopped before it
  finished, when the app closed or a key stopped working. Finished pieces are saved: resuming
  continues where it left off, and nothing is sent or paid for twice."). **Resume**: page read
  in 148.5 s on Metal, results written beside the PDF.

### D3. Whisper: passed, with one issue

- **Issue: a Whisper model that is not downloaded can be chosen and started, and its failure
  is shown as "Interrupted".** New job › Transcribe audio › Whisper (on this computer) chose
  Whisper Large v3 Turbo by default; only Base is downloaded. The model list does not say which
  models are on this computer. Start was allowed; the job stopped at once and the page gave the
  generic Interrupted text ("…when the app closed or a key stopped working"), with **Resume**.
  Only the log says why: `job stopped … error=Not installed: whisper-large-v3-turbo`.
  Screenshot: `problems/D3-whisper-model-not-installed-shown-as-interrupted.jpg`.
- Whisper Base on a 90 s file finished before the kill could land (a few seconds). With a
  15-minute WAV (`crash/entretien-long-d3.wav`, the interview ×10): `kill -9` 8 s in, Kalamu at
  24% CPU, no output yet. 3 and 10 s later: no `ffmpeg`, `llama` or Kalamu (no `ffmpeg` was
  seen during the run either: the WAV is read directly). Opened again: "jobs interrupted at last
  close count=1", the job Interrupted, 0 of 1; **Resume** finished the 15 minutes in under a
  minute; transcript written.
- Note: New job does not remember Whisper or its model; it comes back to Mistral each time.

### D1. A Force Quit: not tried

- Force Quit (⌥⌘Esc) needs the system's own window, which computer use can't press, and the
  maintainer could not reach it over the remote connection. `kill -9` (D2, D3) sends the
  same signal as Force Quit, so D2 covers what D1 checks.
- Note from setting it up: **Pause** on a running LightOnOCR job stopped the page in progress
  at once (llama ended, job "Paused · 0 of 4 pieces", "Resume to continue where it left off")
  rather than finishing it. Harmless on this computer; worth knowing for a 2-minute page.

### D4. The logs: passed

- `find ~/Library -name "kalamu.log*"`: `~/Library/Logs/Kalamu/kalamu.log.2026-12-06` (the
  day's log); D2 and D3 left their lines ("files of interrupted offline runs deleted swept=1",
  "jobs interrupted at last close count=1", D3's "Not installed: whisper-large-v3-turbo").
- `du -sh /Applications/Kalamu.app`: **103M**. `Contents/MacOS/kalamu`: **46,873,616 bytes**
  (44.7 MiB), symbol table kept (`nm` lists 52,319 symbols). Beside it: ffmpeg 4.9 MB,
  ffprobe 4.7 MB, llama-completion 16.0 MB, llama-embedding 16.0 MB, llama-mtmd-cli 17.6 MB.

### D5. A crash's names: passed

- `KALAMU_PANIC_TEST=1 /Applications/Kalamu.app/Contents/MacOS/kalamu` (Kalamu not running):
  ended at once, exit 134 ("panicked at src-tauri/src/setup.rs:165:9: KALAMU_PANIC_TEST is
  set…"). `~/Library/Logs/Kalamu/panic.log` (2.5 KB): "Kalamu 1.13.0 (aarch64), anchor
  kalamu_lib::setup::record_panics at 0x…", and the frames **name functions**:
  `kalamu_lib::setup::record_panics::{closure#0}`, `kalamu_lib::setup::setup`,
  `kalamu_lib::run::{closure#1}`, tauri's and tao's `did_finish_launching`; only macOS's own
  frames (14 onwards) are `<unknown>`.

### D6. The diagnostics file: passed, with a small layout note (TestFlight part for Part E)

- **Settings › About › Save a diagnostics file…**: a dialog lists what's in the file (README.txt,
  about.json, settings.json, the day's log, panic.log) and what never is, "The file will take
  12 KB"; **Save…**, save panel → `crash/kalamu-diagnostics-2026-12-06.zip` (4.5 KB).
- Layout note: in that list each size sits on its own line after a stray comma (", 1 KB"),
  under the file name.
- In the zip: the user name `m1` and `/Users` appear nowhere; paths keep their last two parts
  (`…/Application Support/Kalamu`, `…/KalamuData/Kalamu`, `…/Volumes/KalamuCopies2`);
  settings.json shows `"last_folder": "(a folder chosen)"`. `about.json`: `"system": "macOS
  26.7.3 (25G342)"`, `"copy": "disk image"`, `"webview": "21624.5.1.11.3"`, `"ffmpeg":
  "9.0.2"`, `"llama_cpp": "0.9.0-dev (build 1, commit 762bb84)"`, `"tesseract": "5.5.2"`, the
  models installed and their Metal devices, LightOnOCR 116.9 s and GLM-OCR 19.5 s a page.
  `"graphics_processor": null` on this Mac (Metal is named per model instead). `panic.log` is
  there, identical to D5's.

## Part E: not tried

- The maintainer could not sign in to the Apple account on this Mac (the SMS code did not
  arrive), so TestFlight and the Mac App Store build could not be installed. Not tried: E1–E9,
  and the TestFlight halves of G2 (Storage text), G5 (IIIF in the sandbox), H5, H7 (bookmark,
  copy sent again), H8 (a folder never given) and D6 (`about.json` saying *Mac App Store*).
- The disk image build (1.13.0) is still the one in /Applications.

## Part C: keyboard (with macOS *Keyboard navigation* off; the "on" pass and VoiceOver follow)

Keyboard navigation was off throughout (`AppleKeyboardUIMode` unset). Even so, Tab reaches
Kalamu's buttons: the app makes them focusable itself, so very little depends on the setting.

### C1. Tab through New job, a review and Settings: passed, with one note

- New job: the order follows the screen: task cards (each its own stop, Space or Return
  chooses; the arrows do not move between them), *Play again*, *Add files*, *Add a folder*,
  IIIF, *Tips*, help, Provider/Tier, the Provider and Model lists, Thinking, *Compare*, the
  prompt cards, … Formats, Results, Then, then the side panel (Stop at, Start, Save as a
  pipeline).
- Note: Tab first walks the whole sidebar, every job and its "…" (about 46 stops before
  New job's first card), with no skip link.
- The sidebar's buttons and Settings' tabs are all reached. The shortcuts (⌘N, ⌘, …) work.

### C2. The menus: passed from the keyboard, **failed on layout** (see problems/)

- A job's "…" menu and a name's menu (an analysis's People) open with Return. Down/Up move,
  Home and End go to the first and last item, Escape closes and gives the focus back to the
  button or name. Down skips the job menu's "Add to a project" label, as it should.
- **Layout bug:** every menu built on `ContextMenu.svelte` opens stretched to the window's
  whole height, its items spread over it (a huge *Rename* row). That covers the job's menu,
  the name's menu, the name's *Rename* box (very tall Cancel and Save buttons) and the passage
  menu (Shift+F10). It happens whether the menu is opened by keyboard or by mouse. The
  readings popover, which is a different component, is drawn correctly. Screenshots:
  `problems/C2-job-menu-stretched-from-keyboard.jpg`, `problems/C2-name-menu-stretched.jpg`,
  `problems/C4-rename-popover-stretched.jpg`.
  The likely cause is WebKit's popover sizing: `.menu` is `position: fixed; inset: auto` in
  the top layer, `place()` sets only left and top, and `display: grid` stretches the rows.

### C3. The two language pickers: passed

- New job's *Translate into*: typing "fre" lists French; Down then Return chooses it (a
  French tag appears, the box is emptied and the list stays open for another). Escape closes
  the list and keeps the typed text, and the list stays closed.
- Settings › Offline models › *Download a language for Tesseract*: "germ" lists German (9 MB).
  Escape closes the list and keeps "germ", and it stays closed. Down reopens it, Return
  downloads German. German was removed afterwards.
- Note: the option Down moves to is not drawn differently, though Return takes it.

### C4. Readings, names, regions: passed

- A comparison made for this, `dodington-1755.jpg` with Gemini 4 Hydrogen and GPT-6.2 Sol
  (estimate $0.038, **spent $0.029**), gives 36 differences. A first try on `bulletin-page.jpg`
  ($0.019) gave none ("The models agree").
- **F** (next difference) opens the readings popover with the focus on *Use this reading*;
  Return takes it ("Corrected", "Saved; the result files follow…"). Tab walks the popover:
  move handle, close, *Use this reading*, own reading, Apply. Escape closes it, and the focus
  stays on the difference. F does nothing while the focus is on a checkbox.
- Analysis (`bulletin.txt`, Gemma): in People, Tab reaches the first name and the arrows go
  from name to name. Return opens the name's menu, Return again gives *Rename*; ⌘A, typing
  and Return rename it ("l'imam de Bamako"). The menu, then End and Return, gives *Remove
  from the answers*: the name goes, an Undo message shows, and the focus moves to the name
  before. Undo put it back.
- Text regions (`page-réimprimée.jpg`, Tesseract): with a region chosen, Right goes to the
  next one; its text is highlighted in the text and shown in the region's card.

### C4b. The newest screens: passed, with interview cards not tried

- A region drawn by pressing *Draw a region* twice: the arrows move it, Shift and the arrows
  resize it, Return saves it. Its text is typed and saved with ⌘Return. *Move or resize* and
  the arrows move it again. *Remove* (reached with Tab) removes it, with an Undo message, and
  the focus goes back to *Draw a region*.
- The passage menu: a word selected, then **Shift+F10** opens it (*Copy*, *Correct this
  passage with a model…*). It has the stretched layout of C2.
- Search: Tab reaches *Words* and *Meaning*, and Space switches between them; the focus stays
  on the button.
- An interview's cards, *Listen* and a quotation's *Remove*: **not tried**, because no
  interview analysis exists on this Mac (Part A's transcriptions were not analysed).

### C5. What to check and the sidebar's Resume: passed, with two small notes

- *To check* in the project: a seed typed (42), Tab and Return on *Draw at random* draws
  the sample, and the focus stays on *Draw again*. Tab reaches the item's *Keep aside*; Return
  opens the note box with the focus in it; typing and Return set the item aside with its note
  (*Put back* then offered). Tab to the row and Return open its review ("1 of 2 to check");
  the review's ← (first Tab stop) and Return come back to the list, with the sample and the
  note kept. Escape in the review does not go back.
- **Note:** while the note box is open, the item's first line is drawn over the summary line
  above it ("2 of 2 pages nothing flags…"); it is right again once the item is set aside
  (`problems/C5-keep-aside-note-rows-overlap.jpg`).
- **Note:** after coming back from the review, the focus starts at the top of the page
  (*← Projects*) instead of on the row that was opened.
- The sidebar's *Resume*: Tab from "2 more" reaches *Resume* directly (the job's name is
  skipped). Return resumes `nebraskan-d1.pdf` ("resumed"), and the focus moves to the next
  job's *Resume*.

### C1–C5 with keyboard navigation on: not tried (skipped by the maintainer)

### C6. With VoiceOver on: not tried (skipped by the maintainer)

Spending so far today: about $0.13 of the $3.

## Part B

### Ollama, for B11 and H9

- Ollama 0.40.21 was already in /Applications (installed 4 December), with `gemma3:4b`
  (3.35 GB) and `qwen3:1.7b` (1.36 GB) pulled. Launched at 17:07, the app asked macOS for an
  administrator password to install its command-line link (left to the maintainer). Its
  server answers at `http://localhost:11434` (`/api/version` → 0.40.21).
- The Mac has 8 GB of memory. Both models load; with both in memory, gemma3:4b runs 39 % on the CPU.

### B11 / G8. Ollama on this Mac: passed, with notes

- Settings › Other servers › Add a server: name *Ollama on this Mac*, address
  `http://localhost:11434`. Connect showed "Ollama 0.40.21, on this computer" and both models.
  No consent was asked for this computer, and New job shows the cost as "not priced".
- The trials:
  - gemma3:4b reads pages and fills the form. It is offered for text extraction, analyses,
    corrections and translations, and tables of contents.
  - qwen3:1.7b reads no pictures. Its form trial is flaky: it passed once, then failed three
    times with "The answer stopped at the model's output limit…". When it fails, Kalamu says
    "Not offered: it did neither…" and leaves the model out, which is right.
- Jobs run on the server:
  - Text extraction of `bulletin-page.jpg` with gemma3:4b.
  - Analysis of `bulletin.txt` with qwen3:1.7b and, later, with gemma3:4b.
  - The provenance names the server and address, and gives `cost_usd` null.
- **The roadmap's three points:**
  1. **A model without thinking accepts the request:** gemma3:4b takes the top-level
     `think:false` that Kalamu sends. Its trials and jobs came back 200.
  2. **A text too long is refused rather than cut:** yes.
     - Ollama reads the top-level `truncate:false` / `shift:false`: the error changes when
       they are sent. (num_ctx 256 is raised to 2048 by Ollama.)
     - In Kalamu, a text longer than the model reads is refused by Kalamu before anything
       is sent.
     - A page that fits is read whole at the 4096 the server was given.
  3. **Ollama's exact words** (HTTP 400 both times):
     - With `truncate:false`: "request (2148 tokens) exceeds the available context size
       (2048 tokens), try increasing it".
     - Without it: "the prompt is longer than the context length currently available to the
       model; shorten the prompt, adjust the context length in settings, or use a model with
       a longer context length".
     - `overflows()` (crates/providers/src/own.rs) matches both, because they hold "context"
       and "exceeds" / "longer than". The fixture `ollama_overflow.json` should be replaced
       with these real words.
- Kalamu's model menu on this page is drawn right (not stretched like C2's menus).

### G10. A model refused or changed on the server: passed in part, **one issue**

- A model that fails its trial is left out, with the reason shown (see above).
- **A model changed on the server is not noticed.** I re-created a `kalamu-test` model,
  switching it from gemma3:4b to qwen3:1.7b, which reads no pictures. A page job then ended
  "Done with errors", with only "Temporary problem reaching the provider…" after three retries.
  - On this 8 GB Mac, Ollama itself first ran out of GPU memory.
  - It then panicked ("interface conversion: interface {} is []int, not string",
    llama_server.go:1803) when given an image for a text-only model, and restarted (exit
    status 2, four times, in `~/.ollama/logs/app.log`).
  - Kalamu took that for a network problem.
  - "Try again" on the model then removed `kalamu-test` without a word on screen. The reason
    ("says this model reads no pictures") is only in kalamu.log.
  - Proposed issue: when a model's job fails this way, offer to try the model again. When a
    trial removes a model, say why on screen.
- `kalamu-test` was removed from Ollama afterwards (`ollama rm`).

## Part H (continued)

### H9. A server's key and its address: passed, with one note

- I gave the server the key `kalamu-test-day-words`, and it showed "Key saved".
- Address changed to `http://127.0.0.1:11434`:
  - Kalamu emptied the Key field, with "The saved key was given for the address as it was:
    type it again for this address."
  - I typed the key again, then Try and add. It saved with "Key saved" at 127.0.0.1.
- Address changed back to `http://localhost:11434`: the same message and an empty Key.
  I typed the key again and saved.
- A job then ran on it: analysis of `bulletin.txt` with gemma3:4b, Done. Ollama logged
  `POST /api/chat` 200 at 17:54, and the provenance address is `http://localhost:11434`.
- Notes:
  - With "This server asks for a key" ticked and the Key left empty, Connect still connects.
    Ollama checks no key, so nothing shows that the key is missing until Save.
  - A first try with text extraction of `bulletin-page.jpg` ended Done in 3 seconds without
    any request to Ollama. Kalamu reused the page it had already read with the same model.
    That is right for cost, but it means a job alone doesn't show the server was reached.

Spending so far today: about $0.13 of the $3. Ollama costs nothing.

## Part F: store screenshots

### Method

- Taken from the disk-image build of 1.13.0, as the maintainer asked, so "Buy me a coffee" shows in the
  sidebar.
- 1280 × 800 window captures of Kalamu alone: no full-screen grab, no orange glow, no alpha.
  1280 × 800 is a Mac App Store size.
- Light mode. The day's data (jobs, search, vectors, backups) was moved to
  `~/Library/Application Support/Kalamu-testday-aside` while the shots were taken, so the
  job list holds only the listing's jobs.
- Saved as `screenshots/en/` and `screenshots/fr/`, `01-comparison.png` … `10-offline.png`.
  Each one was shown to the maintainer as it was taken.

### Runs made (store-listing.md's list)

| Run | Job | Models | Cost |
| --- | --- | --- | --- |
| 1 | Workflow *Newspapers* on the nine issues, "Daily Nebraskan, spring 1911" | Gemini 4 Hydrogen, step 1 on the newspaper preset | about $1.35 |
| 2 | *Daily Nebraskan, 5 April 1911*, two set-ups, newspaper preset | Gemini 4 Hydrogen + Claude Sonnet 5.5 | about $0.15 |
| 3 | *Dodington report, 1755*, lines as on the page | Claude Sonnet 5.5 | $0.021 |
| 4 | *Interview, Ouagadougou* | Mistral Voxtral (see below) | $0.006 |
| 6 | *Daily Nebraskan, 24 May 1911*, detailed table of contents | Gemini 4 Hydrogen | $0.059 |
| 7 | Search by meaning, prepared | Gemini Embedding 2 (309 passages) | about $0.016 |
| 8 | Screening *Athletics, spring 1911* | Gemini 4 Hydrogen | $0.20 |

- Not done: run 5 (the analysis with two set-ups) and the dictionary merge proposals. Both
  are for the guide's images, not the store's ten.
- Scenes 8 and 10 were captured before Start and never started.
- Part F cost about $2.2, so the day's spending is about $2.35. That is within the $3 plus $6.

### The ten scenes (English and French)

1. Comparison: the 5 April review, page 1 marked reviewed, the readings "tht" / "the" open
   in the agricultural students column.
2. Project: All documents, collections, tags, the 15 February row selected with the
   selection bar.
3. Handwriting: Dodington, "tattitude" corrected to "latitude" (blue), next to the model's text.
4. Workflow: the *Newspapers* run stopped after step 1, Continue in view (taken earlier).
5. Search by meaning: "students kept away from classes by illness" (French: "étudiants
   empêchés d'aller en cours par la maladie"). The closest passages are the quarantine and
   "Mumps for smallpox" items.
6. Transcript: Aminata Ouédraogo and Adama Sawadogo, the player running, the spoken line
   highlighted.
7. Screening: **taken in the job's review, not the project table** (see below). It shows
   "Relevant", the reason and the passage highlighted in the issue. No Keep was pressed.
8. New job: the nine issues (a folder of the nine PDFs, `daily-nebraskan-1911/`), set-ups A
   Gemini 4 Hydrogen and B Mistral OCR 4.1, newspaper prompt, estimate $1.57 (A $1.43 + B $0.14),
   not started. The listing's $1.57 matches. The task's drawing is above the frame.
9. Contents: the 24 May issue, 12 entries, page 1.
10. Offline: New job with Tesseract 5 on `bulletin-page.jpg`, French chosen, $0.000, Start active.

### Findings from Part F

- **Gemini 3.5 Transcribe gives no speakers.** Its card says it labels speakers, but the
  two-voice interview came back as one 89-second segment with no speakers. Mistral Voxtral
  labelled Speaker 1 and Speaker 2, so scene 6 uses Voxtral. (store-listing.md run 4 says
  Gemini.)
- **The screening row in the project table is cramped at 1280 × 800.** The answer, reason
  and passages are squeezed into the Document column (about 100 px wide), and the rest of the
  row is empty. Screenshot: `problems/F-screening-row-narrow-column.png`. That is why scene 7
  is from the job's review.
- **The job page's "Latest result" shows the model's text, not the corrected one.** After
  "tattitude" was corrected, `dodington-1755.txt` has "latitude", but the job page still shows
  "tattitude".
- The screening job's automatic name stayed in French ("Ma question : …") after the switch to
  English. It was renamed by hand.
- The French workflow's step 2 says "Le texte de l'étape 1 (Lire le texte)", while the step is
  named "Read the text".
- French wording:
  - "1 segments sur 1" on a job page should be "1 segment sur 1".
  - "Texte de 9 documents sur 11 comparé" should be "comparés".
  - New job shows "Arrêter à (USD)" next to "0,000 $US".
- French layout at 1280 wide:
  - In the review, the file name after "/" is cut down to "/ 1" or "/ dod…".
  - "Tracer une zone" is cut off.
  - The correction field's hint "Tapez ce que porte l…" is cut off.
  - The transcript review's header wraps onto two rows.
- The project says "2 documents have not been read against [question]" for the manuscript
  and the recording, which a text screening cannot read anyway.

### After Part F

- Kalamu was quit. Part F's data (jobs, search, vectors, backups and the *Newspapers*
  workflow) was moved to `~/Library/Application Support/Kalamu-partF-store`.
- The day's data was moved back into `~/Library/Application Support/Kalamu`, and both job
  databases pass `quick_check`.
- To see the listing project again, quit Kalamu and swap the folders back.
- A copy of the nine issue PDFs, made for scene 8, is in `~/kalamu-test-day/daily-nebraskan-1911/`.
