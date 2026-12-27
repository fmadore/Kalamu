# A day on a rented Mac

What the next version adds is in a short list of its own, [hand-test.md](hand-test.md), to do first.

A checklist for one day on a cloud Mac. The first such day, before 1.6.0, was Kalamu's first
run on real Apple hardware, with the Mac App Store build and the App Store screenshots
([decision](decisions/2026-11-02-macos.md)). This is the second, held on `v1.13.0-rc1`: what that day did not write
down as tried, and everything written since, which CI builds and tests on macOS but no one has
opened on a Mac. [Part G](#part-g-what-1120-added-in-webkit-and-the-sandbox-2-hours) is what
1.12.0 added that only a Mac can show,
[Part H](#part-h-what-1130-added-on-a-mac-2-hours) what 1.13.0 added, and
[Part F](#part-f-the-mac-app-stores-screenshots-all-ten-in-both-languages-3-hours) retakes the
Mac App Store's ten screenshots, which are still 1.5.0's.
[What the day can close](#what-the-day-can-close) names the issues each part settles. The
Windows share is in [windows-test-pass.md](windows-test-pass.md).

**The order, for one rental.** The parts add up to some twenty hours, more than a day of
waking hours, so they are done in this order, the ones only a Mac can show first: H1 (the
update, which must come before anything else is installed), then Parts A, H, G, D, E, C,
Part B, and Part F last, since it clears the day's jobs from the app. Part B is the longest
and runs code the Windows pass runs too: it stops when four hours of the rental are left, which
are Part F's, and what it did not reach is written under *Not tried* in the results.

A virtual Mac on a Windows PC is ruled out by Apple's licence (macOS runs only on Apple
hardware) and would not run the Apple Silicon build anyway; a rented Mac mini is real hardware,
controlled from Windows over VNC. Apple's licence makes 24 hours the shortest rental, so plan
the day to use it.

Each step has a letter and a number, which the results name. Tick each box, and write what went
wrong in [Results](#results) as you go: the screen, what was done, what was expected, what
happened. A screenshot of anything odd costs nothing and saves guessing later.

**What CI now does of it.** WKWebView has no driver, so the *App driven* workflow's Mac job
only starts a test build (a debug build with its own data folder and the providers at a
stand-in), from its app bundle and from a disk image, checks that it opens its database, and
quits it ([decision](decisions/2026-11-25-app-driven-in-ci.md)); the flows themselves run on
Windows, which covers the Windows list's steps marked **CI** for the shared code but not for
WebKit. Here one step is done by CI in part (A2), marked **CI, in part**: every step is still
left by hand, one of them shorter.

## Before booking

Everything here costs nothing and makes the rented hours count.

- [ ] **The checklists merged into `main`**: the brief reads them from there.
- [ ] **A validation build of `main`**: a hyphenated tag (`v<version>-rc1`, the version the
  files of `main` give) pushed, and the release workflow finished
  ([development.md](development.md#releases)). Its draft holds `Kalamu_<version>_aarch64.dmg`,
  signed and notarised, and `kalamu-samples.zip`. A draft's files need a GitHub login, which
  stays off the rented Mac: download both on the PC, to copy across at the start of the day.
- [ ] **The same build in TestFlight**, for Part E: the *Mac App Store* workflow run on that
  tag with *upload* ticked, and the build shown as ready under TestFlight in App Store Connect
  (processing takes up to an hour; an email says if it was refused). If App Store Connect
  refuses a build while 1.6.0 is in review, leave Part E out and say so in the results.
- [ ] **A tester**: under TestFlight → Internal Testing, a group with the Apple ID you will sign
  in with on the rented Mac. A separate Apple ID is fine, and simpler to remove afterwards.
- [ ] **Test keys** for Gemini and Mistral, each with a low spending cap. They are revoked at
  the end.
- [ ] **The screenshots' material**, for Part F: `kalamu-screenshot-material.zip`,
  downloaded from the draft release *Screenshot material*
  ([store-listing.md](store-listing.md#screenshots)), to copy across with the disk image.
- [ ] **Your own material**, for Part H, in a folder `mine`: two photographs of pages taken
  with a phone (one sideways, one of a book lying open), and a Zotero collection of a few items
  with their PDFs, exported on the PC as BibTeX and as CSL JSON, with those PDFs. A file
  exported on Windows and read on a Mac is one of the things to try.
- [ ] **A VNC viewer on Windows**: [TigerVNC](https://tigervnc.org/) or RealVNC Viewer. Windows'
  own OpenSSH (`ssh`, `scp`) copies files to the Mac and back.
- [ ] **This checklist open on Windows**, not on the Mac.

## If Claude runs the day, on the Mac itself

The Claude desktop app runs on the rented Mac, takes control of it and works through the whole
list there: commands in its own terminal, and the screens with computer use on the Mac's own
display, at full resolution.
That is faster and surer than driving the Mac from the PC through a VNC window. It starts as a
fresh session: the checklist and the brief below are all it needs. What it does not do: book or
pay, type a password, sign in to an account, paste an API key into a field, or change a system
setting.

**You do, at the start (30 minutes):**

- [ ] Book the Mac and connect over VNC as in the next section, typing the VNC password.
- [ ] Copy the disk image and the samples across, from Windows:

  ```bash
  scp Kalamu_<version>_aarch64.dmg kalamu-samples.zip kalamu-screenshot-material.zip "user@address:~/kalamu-test-day/"
  scp -r mine "user@address:~/kalamu-test-day/"
  ```

- [ ] **Install the Claude desktop app** on the Mac from
  [claude.ai/download](https://claude.ai/download) and sign in with your account.
- [ ] Open the Code tab with `~/kalamu-test-day` as its working folder, and paste the brief
  below.
- [ ] **When computer use first asks**, allow it under System Settings → Privacy & Security:
  *Accessibility* and *Screen Recording* for Claude. macOS asks for the administrator password:
  type it yourself.
- [ ] **Ollama**, for B10 and B11: install it from [ollama.com](https://ollama.com) and pull two
  small models, one that reads images and one that does not (several GB, so start early).

**You do, when Claude asks during the day:**

- [ ] Paste the test keys into Kalamu's Settings → API keys, once in 1.12.0 for H1 and never
  again if the Keychain keeps them. The consent dialog at the first
  send to each provider is agreed to in the brief, for the sample files.
- [ ] System Settings → Keyboard → *Keyboard navigation*, off and then on, for Part C; and
  VoiceOver on and off (⌘F5).
- [ ] Sign in to TestFlight (and the App Store) with the tester's Apple ID, for Part E; and,
  if you want H7's iCloud Drive half, turn iCloud Drive on for that Apple ID in System
  Settings.
- [ ] Do Not Disturb on for Part F, and read each screenshot before it is kept.
- [ ] Any password macOS asks for.

**You do, at the end** (before giving the Mac back, below): copy `~/kalamu-test-day` to the PC,
then sign out of Claude (Settings → Log out) as well as the Apple ID, revoke the keys and delete
the server. Keep GitHub off the rented Mac: the repository is public, so nothing there needs a
login, and the results come back to the PC to be turned into issues.

**Claude does:** opening the disk image, launching the apps, the steps on screen (jobs,
reviews, dialogs, folder pickers, closing and quitting), every check that reads files (the data
folder, the container, `grants.json`, the logs, results beside the sources), the programs
running (`pgrep`), the test disk image with `hdiutil`, and the results file. With VoiceOver on,
its caption panel shows on screen what it says, so Claude can read it. Safari is read-only to
computer use, so downloads go through the terminal; anything it cannot check (the player's
sound) is written down as such.

**The brief to paste:**

```text
Today is a test day for Kalamu, a desktop app for researchers (https://github.com/fmadore/Kalamu), on this rented Mac mini with Apple Silicon. The disk image, kalamu-samples.zip, kalamu-screenshot-material.zip and a folder mine/ are already in this folder.

1. Download the three documents into this folder (the repository is public; do not log in to GitHub on this Mac):
   https://raw.githubusercontent.com/fmadore/Kalamu/main/docs/mac-test-day.md
   https://raw.githubusercontent.com/fmadore/Kalamu/main/docs/windows-test-pass.md (Part B of the Mac's list sends you to its Parts B, C and G)
   https://raw.githubusercontent.com/fmadore/Kalamu/main/docs/store-listing.md (its two sections named Screenshots, for Part F)
2. Work through mac-test-day.md in the order its introduction gives: step H1 first, then Parts A, H, G, D, E, C and B, and Part F last. Keep the last four hours of the rental for Part F: stop Part B where it is when they come, whatever is left of it. Skip "Before booking", "If Claude runs the day" and "Booking and first connection" except its display, quiet-desktop and memory steps. If time runs out, stop where you are and list the rest as not tried.
3. A file copied with scp is not quarantined, so before opening the candidate's disk image mark it as a browser would, to test Gatekeeper's first-open question:
   xattr -w com.apple.quarantine "0081;$(printf %x $(date +%s));Safari;" Kalamu_*_aarch64.dmg
4. Write results.md in this folder after each step, not at the end: the step's letter and number, then passed, failed or not tried. For a failure: what you did, what you expected, what happened, and a screenshot in problems/. For "not tried": why.
5. I agree now to: the consent dialog at the first send to Gemini and Mistral, for the sample files, the screenshot material and the files in mine/ only; and any job the checklist asks for whose estimate, which you read before starting, is under $0.25, up to $3 in all, and for Part F's runs up to $6 more. Ask me for anything beyond that.
6. Stop and ask me whenever a step needs a password, an Apple ID sign-in, a key in Kalamu's Settings, or a system setting (keyboard navigation, VoiceOver, Do Not Disturb, iCloud Drive): I do those, you never do.
7. Do not change Kalamu's files, settings outside the app, or anything outside this folder and the app's own data, except what a step asks for (the test folder with accents, the test disk image, ending Kalamu in Part D, 1.12.0 installed for H1).
8. Part F's screenshots go in screenshots/en and screenshots/fr under the names store-listing.md gives. Show me each one before you keep it: I read every word in it.
At the end, summarise what failed, what you could not try (for instance the player's sound), and what passed, in that order; then, from "What the day can close", which issues the results allow to close.
```

## Booking and first connection (30 minutes)

- [ ] Book a Mac mini, M4 if offered (Scaleway's *Apple silicon* in Paris is the cheapest found,
  about €0.22 an hour; AWS EC2 Mac and MacinCloud also work). Note the address, the VNC password
  and the SSH command the console gives. An **M1** does as well, and is the oldest Mac Kalamu
  runs on, so its times are the slowest a researcher will see: write them down (A4, A7, A8, B9).
- [ ] **Memory**: Apple menu → About This Mac. With 8 GB, Gemma 4 E2B (about 5 GB while it
  runs) needs everything else closed, Ollama included: quit Ollama before A8, H6 and E6, and
  Kalamu's own models before B11. Write down the memory in the results.
- [ ] **macOS**: 14 or later, which Kalamu asks for; write down the version.
- [ ] Connect with the VNC viewer. If the screen is black, wait a minute: the Mac may still be
  starting.
- [ ] **Display**: System Settings → Displays, **1440 × 900** exactly if it is offered, the
  size of Part F's screenshots; otherwise the nearest 16:10 size the App Store takes
  (1280 × 800, 2560 × 1600, 2880 × 1800).
- [ ] **A quiet desktop**: Appearance *Light*; a plain wallpaper; System Settings → Desktop &
  Dock → hide recent apps. Leave notifications on: A9 looks at one.
- [ ] **Language**: System Settings → General → Language & Region → English.
- [ ] Unzip the samples into `~/kalamu-test-day/samples` and the screenshots' material into
  `~/kalamu-test-day/screenshot-material`.

## Part A: the disk image (2 hours)

The notarised app, as a researcher installs it. The first day tried the Mac App Store build;
most of this was never written down for the disk image.

- [ ] **A1. Gatekeeper**: after H1 has left 1.12.0 installed, open the candidate's disk image (marked as quarantined, as the brief says) and
  drag Kalamu to Applications, replacing 1.12.0. Opening Kalamu, macOS asks once whether to open an app
  downloaded from the internet, naming the developer; nothing more (no "damaged" or
  "unidentified developer").
- [ ] **A2. The window** opens, now that Kalamu's setup makes it rather than Tauri. The
  sidebar, New job and Settings show without error; Settings → About gives the validation
  build's version; shortcuts read ⌘, not Ctrl, in the glossary's help marks, the review's keys
  and the shortcut overview. **CI, in part**: a test build bundled as the app and as a disk
  image starts, makes and checks its job database, and ends cleanly when asked to quit. What
  the window shows, and the notarised image, are still yours.
- [ ] **A3. The Keychain**: once the keys are pasted, no password prompt; quit and reopen: the
  keys are still there. If macOS asks for the login password to use a key, note the dialog's
  words and choose *Always Allow*.
- [ ] **A4. Whisper with Metal**: Settings → Offline, download Whisper Base and the
  voice-detection model. Transcribe `interview.wav` with *Whisper (on this computer)*. It
  finishes; the review shows the transcript beside the player; `provenance.json` says
  `"device": "metal"` and `"vad": true`. Pause `interview-two-speakers.wav` a moment after it
  starts: it stops within seconds, and resumes.
- [ ] **A5. The player**: play, click a line, the position moves to it, the passage heard is
  marked and kept in view. (VNC usually carries no sound: check that it plays, not what it
  sounds like.)
- [ ] **A6. Tesseract**: download French, read `bulletin-page.jpg`, with ALTO XML, PAGE XML
  and a searchable PDF. Open the PDF in Preview: a word selected highlights over the right
  place.
- [ ] **A7. The OCR vision models with Metal**: download LightOnOCR-3 and GLM-OCR, read
  `bulletin-page.jpg` with each. Both finish; LightOnOCR-3's blocks show under *Show text
  regions*; Settings shows the seconds a page took; `provenance.json` names the device.
- [ ] **A8. An offline analysis**: download Gemma 4 E2B and run *Summary and keywords* on
  `bulletin.txt` with it. It finishes with every field answered.
- [ ] **A9. The window closed for a whole job**: start a Tesseract job on
  `daily-nebraskan-1911-issue.pdf`, close the window at once. Kalamu stays in the Dock, the
  menu bar shows its icon with progress, a notification says the job finished, and a click on
  either opens the window with the job done.
- [ ] **A10. ⌘Q while a job runs**: Kalamu asks first, saying how many pieces are in flight;
  *Quit now* quits. At the next launch the sidebar's foot names the interrupted job with
  **Resume**; resumed, it finishes without reading again the pages already done.
- [ ] **A11. A cloud job and its consent**: an extraction of `dodington-1755.jpg` with Gemini.
  The dialog names the provider, says what is sent and gives the privacy policy's address;
  a second job to the same provider asks nothing.
- [ ] **A12. YouTube**: New job → Read a YouTube video → Transcript with a short public video,
  with Gemini; the review plays it in YouTube's player inside the window, and the links to
  YouTube open Safari.
- [ ] **A13. A folder with accents**: copy `interview.wav` and `bulletin-page.jpg` into
  `~/Documents/Données Frédérick`; transcribe and read them there. Results are written beside
  them, and *Show in Finder* selects one.
- [ ] **A14. WebKit at real sizes**: the window at its narrowest, at 640 × 560, and in full
  screen, on New job, a review, a project and Settings; nothing scrolls sideways or overlaps.
  In a text review, resize slowly through the point where the scan's scrollbar comes and goes
  (#192): the scan settles.
- [ ] **A15. French**: Settings → General → French. Every screen is in French; the macOS
  application menu stays in English (known). Back to English afterwards.

## Part B: what was written since 1.6.0, in WebKit (7 hours)

- [ ] **B1. The Windows list's Part B**, steps B1 to B15 of
  [windows-test-pass.md](windows-test-pass.md), here: with ⌘ for Ctrl, the trackpad's pinch
  if VNC carries it (say if it does not), and Finder for File Explorer.
- [ ] **B2. The Windows list's Part C**, steps C1 to C14, with the Gemini and Mistral keys.
  For C9, the interview's recording as an M4A if you have one.
- [ ] **B3. Text regions**, first tried on Windows on 17 November: on A6's and A7's reviews
  and on a Mistral OCR page, blocks, lines and words at each zoom, chosen with the pointer and
  with the keyboard.
- [ ] **B4. The model menu** follows its button when New job scrolls; its search field narrows
  the list as you type and keeps the focus, and nothing in the list moves under the pointer.
- [ ] **B5. Files dropped**: a folder dragged from Finder onto a project and onto New job; the
  drop target shows; an `.xlsx` is refused at once, with a reason.
- [ ] **B6. A region drawn with the trackpad**, never tried in WKWebView: drag a box, move and
  resize it, pinch to zoom while one is chosen; the box stays under the pointer and on the
  scan. On a page of thousands of words, moving a region stays smooth.
- [ ] **B7. The passage menu**: on a selection in a text review, Ctrl+click and a two-finger
  click each open Kalamu's menu with *Correct with a model…*, not the system's own menu.
- [ ] **B8. A quotation played**: in an interview's review, **Listen** opens the transcript at
  the quotation's turn and plays it there, in each format the Mac's player is given (the
  recording as it was added, and one cut into pieces: a recording of more than half an hour).
  This has run in Chromium only.
- [ ] **B9. EmbeddingGemma 2 with Metal**: Windows' B10 here. Note the first five passages for
  each question and compare them with the Windows pass's for the same project: the model's card
  warns of half precision on a graphics processor. Note how long preparing took.
- [ ] **B10. The Windows list's Part G**, steps G1 to G13, with Finder for File Explorer and ⌘Q
  beside the red button in G3. In G4, the correction editor and a compared text above all: a
  block of several Arabic paragraphs may start on the left in WebKit, its lines in the right
  order. In G2, the native message before the window opens is the Mac's own dialog.
- [ ] **B11. Ollama on this Mac** (#283), the run the roadmap asks for on a Mac: G8 and G10 here,
  with Ollama installed above. Write down the three points the roadmap's *A server of the
  researcher's own* says a first run settles: whether a model without thinking accepts the
  request, whether a text too long is refused rather than cut, and Ollama's exact words when it
  is. G9 needs a second computer on the same network, which a rented Mac does not have: it
  stays with the Windows pass.

## Part C: keyboard and VoiceOver (1 hour)

WebKit skips buttons with Tab unless the system's *Keyboard navigation* is on, so each step is
done twice: with it off, then on (yours to switch).

- [ ] **C1. Tab through New job, a review and Settings**: with keyboard navigation on, every
  control is reached, in an order that follows the screen. With it off, note what can no longer
  be reached and whether the shortcuts still do the work.
- [ ] **C2. The menus**: a job's menu and a name's menu opened from the keyboard, moved with
  the arrows, Home and End, closed with Escape, the focus back on the button.
- [ ] **C3. The two language pickers**: typed into, chosen with the arrows and Return; Escape
  closes the list, keeps the text, and the list stays closed.
- [ ] **C4. The readings** of a comparison reached and taken from the keyboard; an analysis's
  names renamed and removed; a text region chosen with the arrows.
- [ ] **C4b. The newest screens**, D7 of the Windows list: a region drawn, moved and removed;
  the passage menu on a selection; an interview's cards, *Listen* and a quotation's *Remove*
  (with keyboard navigation off, Option+Tab reaches it); *Words* and *Meaning* in Search.
- [ ] **C5. What to check and the sidebar's Resume** from the keyboard, as D4 and D5 of the
  Windows list.
- [ ] **C6. With VoiceOver on**: C2 to C5 again. Each control is named and its state read out
  (the caption panel shows it); a failure that stays is read once; a region is read with its
  text; a proposal (a passage's, a region's) is announced when it arrives; an interview's card
  is read with its quotations, their speaker and time.

## Part D: after a crash or a Force Quit (30 minutes)

- [ ] **D1. A Force Quit**: start a LightOnOCR-3 job on `daily-nebraskan-1911-issue.pdf`, and
  while a page is being read, end Kalamu with Force Quit (⌥⌘Esc). In the terminal,
  `pgrep -fl llama` and `pgrep -fl ffmpeg` name nothing a few seconds later; if a program is
  left, note its name and whether it ends by itself. Open Kalamu: the job is interrupted, and
  resumes.
- [ ] **D2. A crash**: the same, ended with `kill -9` on Kalamu's process.
- [ ] **D3. Whisper**: the same once more during a Whisper transcription.
- [ ] **D4. The logs**: find the logs folder (`find ~/Library -name "kalamu.log*"`). It holds
  the day's log, and D1 to D3 left their last lines in it. Give the size of
  `/Applications/Kalamu.app` (`du -sh`) and of `Contents/MacOS/kalamu` (`ls -l`): since 1.12
  the build keeps its symbol table, and that size decides whether it stays so
  ([decision](decisions/2026-11-28-diagnostics-file.md)).
- [ ] **D5. A crash's names** (#289): `KALAMU_PANIC_TEST=1 /Applications/Kalamu.app/Contents/MacOS/kalamu`
  in Terminal. The app ends at once; `~/Library/Logs/Kalamu/panic.log` holds the crash. Write
  down whether its frames name functions (`kalamu_lib::setup::folders`…) or show only
  addresses.
- [ ] **D6. The diagnostics file** (#289): **Settings › About** → **Save a diagnostics file…**,
  **Save…**, then open the zip: your user name is nowhere in it, each path keeps its last two
  parts, `about.json` names macOS, *disk image*, WebKit's version, FFmpeg's and llama.cpp's,
  and `panic.log` is there from D5. The same in the Mac App Store's build (Part E), where
  `about.json` says *Mac App Store*.

## Part E: the Mac App Store build, through TestFlight (2 hours)

After the other parts, on the same Mac: the store app then finds the disk image's data, as a
researcher switching over would.

- [ ] **E1.** Quit Kalamu. Install TestFlight from the App Store and sign in with the tester's
  Apple ID (yours); accept the invitation and install Kalamu.
- [ ] **E2. Data carried over**: the TestFlight build shows the day's jobs and settings, in the
  sandbox's container
  (`~/Library/Containers/io.github.fmadore.kalamu/Data/Library/Application Support/Kalamu`),
  and the keys. If macOS asks to let the new build use a Keychain item, choose *Always Allow*
  and note it.
- [ ] **E3. The folders out of reach, shown at launch**: the store app was never given the
  folders the disk image's jobs read. At launch it says which folders are out of reach, and
  giving one from there makes its jobs work again (export one again).
- [ ] **E4. Results beside the files**: an extraction with a file from a folder not yet given,
  results beside the sources. Kalamu explains it needs the folder and opens the picker on it;
  chosen, the job runs. Choosing another folder instead: Kalamu says which was needed and
  starts nothing.
- [ ] **E5. Resume from a bookmark**: a long job in a folder already given, ⌘Q, *Quit now*,
  reopen: it resumes from the sidebar and writes its results, with no question.
- [ ] **E6. The programs in the sandbox**: an M4A made with
  `afconvert -f m4af -d aac interview.wav interview.m4a`, transcribed with Whisper (FFmpeg
  converts it); a LightOnOCR-3 page and a Gemma analysis (llama.cpp's programs start).
- [ ] **E7. A disk out of reach**: Disk Utility → File → New Image → Blank Image (100 MB),
  mount it, copy `interview.wav` onto it, and transcribe it there (give the volume when asked).
  Quit, eject the image, open Kalamu, quit again; mount the image, open Kalamu: transcribing
  from it again needs no new question.
- [ ] **E8. Exports that ask**: the review manifest of *What to check*, a project's
  descriptions export and the dictionary's export, each into a new folder: Kalamu asks for the
  folder for the second file, then writes both. PAGE XML's files, one per page, are all
  written beside the source. Then a prompt and a set of questions (**Export…**) and an export
  profile (**Share…**), each into a new folder: Kalamu asks for it, and the file is there.
- [ ] **E9. No support link**: neither the sidebar's foot nor Settings → About shows *Buy me a
  coffee*. *Report a problem* still opens GitHub in Safari.

## Part F: the Mac App Store's screenshots, all ten, in both languages (3 hours)

The set in `docs/store/screenshots/macos/` is 1.5.0's, taken on the first day: scenes 5 and 7
are still the dictionary and the analysis, and every screen has changed since (New job's
set-up cards and its prompt step, the review's regions, the project's page). All ten are taken
again, in English then in French, and the old files removed, `05-dictionary.png` and
`07-analysis.png` among them. The scenes, captions, material, the demo project and the eight
runs to make are in [store-listing.md](store-listing.md#screenshots), with "your Mac" for
"your PC" in the tenth caption.

`npm run screenshots:store` now takes the twenty pictures from a demo data folder made once on a Mac
([store-listing.md](store-listing.md#screenshots-1)); the steps below are for taking them by hand.

- [ ] **From the TestFlight build**, after every other part: the store build shows no *Buy me
  a coffee*, which the disk image's copy does. Its data folder cannot be changed, so first
  delete the day's test jobs and projects in Kalamu (the results are already in `results.md`),
  so that the sidebar and the lists hold only the listing's jobs. If TestFlight gave no build, take none and say so: App Review asks that
  the screenshots show the app it reviews.
- [ ] **The demo project and the runs** of store-listing.md, from `screenshot-material` and
  `samples`, in the order given there. Read each estimate first: the first run (36 pages read,
  then analysed) is the only large one.
- [ ] **Light mode, Do Not Disturb on** (yours), the window maximised, the sidebar open on the
  same short list of jobs throughout.
- [ ] **The ten scenes in English**: `01-comparison.png`, `02-project.png`,
  `03-handwriting.png`, `04-workflow.png`, `05-search.png`, `06-transcript.png`,
  `07-screening.png`, `08-new-job.png`, `09-contents.png`, `10-offline.png`. Scene 8 shows New
  job as 1.13.0 has it: the model's cards, then the prompt's step, the estimate on the right.
- [ ] **The same ten in French**: Settings → General → French, the same jobs. The workflow,
  its steps and a prompt made in English keep their English names, as in the Windows set.
- [ ] **Afterwards, on the PC**: the twenty files replace those of
  `docs/store/screenshots/macos/en/` and `fr/`, and store-listing.md's paragraph on the Mac
  set says what they show (the version, the size, each scene's particulars).
- [ ] **The Windows set's scene 8** was taken on 1.12.0-rc3, before the prompt had a step of
  its own, and it is also the guide's picture of New job: it is retaken in the Windows pass
  (I2), not here.

- [ ] Name jobs as a researcher would; no `/Users/<name>` path, key or personal data visible.
- [ ] **Read every shot word by word** at full size before keeping it. Retake it on another
  page or article if anything on race, religion, violence or politics could be taken out of
  context.
- [ ] **Capture the screen** with the window maximised, which gives the display's exact size,
  and check it: 1440 × 900 (or 2880 × 1800) and `hasAlpha: no`.

  ```bash
  screencapture -x ~/kalamu-test-day/screenshots/01-comparison.png
  ```

  ```bash
  sips -g pixelWidth -g pixelHeight -g hasAlpha ~/kalamu-test-day/screenshots/01-comparison.png
  ```

  If one has alpha, make a JPEG copy, which has none:

  ```bash
  sips -s format jpeg ~/kalamu-test-day/screenshots/01-comparison.png --out ~/kalamu-test-day/screenshots/01-comparison.jpg
  ```

## Part G: what 1.12.0 added, in WebKit and the sandbox (2 hours)

What only a Mac can show of [#319](https://github.com/fmadore/Kalamu/pull/319); the rest is
the Windows pass's Part H, which the same code passes on both systems. The issues these steps
name were closed when 1.12.0 went out: a fault found here gets an issue of its own. The diagnostics file and
a crash's names are D5 and D6. Each step on the disk image's copy, and the one marked so in the
TestFlight build too.

- [ ] **G1. Text size in WKWebView** (#287): ⌘ and + four times, ⌘ and − twice, ⌘ and 0.
  Each change says the size and the layout reflows as on Windows; at 150% in a window 640
  points wide, New job, a review and Settings hold together. Write down whether the scan is
  drawn as sharp at 125% as at 100%, and whether the window jumps from 100% at launch.
- [ ] **G2. Moving the data folder** (#288): **Move the data folder** onto an external disk or
  a second volume, the restart, everything found after it; then quit, eject the disk, start
  Kalamu: write down the question it asks before the window. A folder in iCloud Drive warns. In
  the TestFlight build, Storage says *The Mac App Store’s Kalamu keeps its data in the folder
  macOS gives it, which it cannot move.*
- [ ] **G3. A ceiling, after a restart** (#281): a Gemini job with **Stop at (USD)** `0.02`
  pauses at its ceiling; quit with ⌘Q, open again: still paused with its notice;
  **Export as a spreadsheet…** in Settings › Spending writes the workbook, which Numbers opens.
- [ ] **G4. A lost connection and the Mac kept awake** (#284): during a Gemini job,
  `pmset -g assertions` in Terminal lists Kalamu preventing sleep, and nothing once it ends; the
  same with Kalamu closed and the job run by `kalamu-cli`.
  Wi-Fi off mid-job: the job pauses as *could not be reached*, and resumes by itself once
  Wi-Fi is back.
- [ ] **G5. A library's address in the sandbox** (#286), in the TestFlight build: **Add from a
  digital library (IIIF)** with a Gallica manifest, five pages fetched and read with Tesseract. The
  sandbox lets the requests through, and the pages are in the app's container.

## Part H: what 1.13.0 added, on a Mac (2 hours)

What reached `main` after 1.12.0, none of it ever opened on a Mac. The Windows pass's
[Part I](windows-test-pass.md#part-i-what-1130-added-3-hours) tries each feature in full; here
is what WebKit, the Keychain, Finder's dialogs and the sandbox can change. Each step on the
disk image's copy, and the ones marked so in the TestFlight build too, after Part E.

- [ ] **H1. The update over 1.12.0, before anything else**: download 1.12.0's disk image
  (public, no login) and install it:

  ```bash
  curl -LO https://github.com/fmadore/Kalamu/releases/download/v1.12.0/Kalamu_1.12.0_aarch64.dmg
  ```

  In 1.12.0: paste the keys (yours), download French for Tesseract, read `bulletin-page.jpg`
  with it, make a project with that document, and quit. Then Part A's A1 installs the
  candidate over it. At its first launch the window opens with the job, the project and the
  keys, with no Keychain question; **Settings › General › Safety copies** lists a copy made
  *before the update*; **Settings › About** gives the candidate's version and, under it, *To
  cite Kalamu in a publication, give the version above and its DOI:* with
  `10.5281/zenodo.24730622`, which opens Safari.
- [ ] **H2. New job: the model, then the prompt, in WebKit**: Extract text on
  `bulletin-page.jpg`. *Which model should do the work?* comes before *Which prompt should the
  model follow?*; the prompts are choices with a sentence under each, and with Tesseract the
  step says there is nothing to choose. For Analyse texts the step is one menu when there are
  more than ten: it opens, follows its button when the page scrolls and closes with Esc.
  **Read or change these instructions in Prompts**, a word changed and saved, **Back to New
  job**: the form is as it was left, files included. At 640 points wide and at 150% (⌘ and +),
  the two steps hold together. In French too.
- [ ] **H3. Turn or crop a photograph** (#53): New job, Extract text, the two photographs of
  `mine`. **Turn or crop…** on the sideways one: **Turn right**; **Crop the edges** with the
  box dragged by a corner with the pointer, then moved with the arrow keys and sized with ⇧
  and the arrows; the box stays under the pointer and on the photograph, at 100% and at 150%.
  **Keep**: the row says *1 page turned or cropped*, and ⌘Z while the message shows undoes it.
  On the open book, **Two pages side by side**, the slider of **Where the two pages meet**
  dragged and moved with the arrows. Read both with Tesseract: the review shows the pages
  upright, cropped and split; `provenance.json` lists each prepared page; `ls -l` gives the
  photographs the size and date they had. A second job with the same photographs says they
  are prepared without asking. **In the TestFlight build too**: the photographs in a folder
  the app was given, prepared, the app quit and reopened, then read: no new question, and the
  preparation is there.
- [ ] **H4. Fill descriptions from Zotero** (#217): a project with the PDFs of `mine`. **Fill
  descriptions from Zotero** → **Choose the file…**: Finder's dialog offers the `.bib` and the
  `.json` file. The BibTeX file, exported on Windows with Windows paths, matches each PDF by
  **Same file name**; the CSL JSON one by **Same title**. Accents in authors' names are right
  in the preview and on a document's page. **Fill N descriptions**, then **Undo**. **In the
  TestFlight build too**: the file is read from a folder never given to the app, with no
  question beyond the dialog itself.
- [ ] **H5. Pseudonyms** (#214): run *People, places and organisations* on `bulletin.txt` in
  a project (Gemma 4 E2B or Gemini). In the dictionary, **Pseudonyms**, a name's **Suggest**
  and **Save**. On the document's page, **Show the pseudonymised copy**: the names are marked;
  a click leaves one as written, a second replaces it; with keyboard navigation
  on, each marked name is reached and changed from the keyboard too. **Export the
  pseudonymised copy…** writes `… (pseudonymised).txt`, read with `cat`: no real name that has
  a replacement. **Save the replacement table…** writes the workbook and the CSV. **In the
  TestFlight build too**: both exports, into a new folder; write down whether the table's
  second file asks for the folder, as E8's exports do.
- [ ] **H6. An answer from the passages found** (#323): after B9 has prepared a project (or
  prepare the screenshots' project with EmbeddingGemma 2 here), ask a question in **Meaning**,
  then **Write an answer from these passages**. With Gemma 4 E2B on Metal: the panel says
  nothing is sent; write down how long the answer takes on this Mac, and whether every
  sentence came with a quotation. With Gemini: *About $…*, **Write the answer**, each
  quotation opening the review on its words; **Copy the answer**, then `pbpaste` in Terminal
  shows the sentences and their passages. The same question again: *Asked before: the answer
  kept is shown again, at no cost.*
- [ ] **H7. A copy in a second place** (#304): **Settings › General › Safety copies** → **Also
  keep a copy in another folder…**, a folder in `~/Documents`: Kalamu says what the copy
  holds, **Keep a copy there**, and `Kalamu safety copies` holds one copy; **Show in Finder**
  opens it. Then E7's disk image as the folder (make it now if Part E has not): quit, eject
  it, open Kalamu: no error at launch, and Settings says the folder cannot be reached; mounted
  again, the next launch sends the copy. If iCloud Drive is on (yours), its folder: Kalamu
  names iCloud Drive before anything is written. **In the TestFlight build too**, where the
  folder is kept by a bookmark: choose a folder, quit, reopen the next day or with the newest
  copy deleted from the folder: the copy is sent again with no question. While a project is
  kept on this computer, a second place is refused, naming the project.
- [ ] **H8. A copy opened from another folder** (#304): **Open a copy from another folder…**
  with H7's copy: checked, listed, and opened after asking; Kalamu restarts on it and the
  database as it was is *Set aside*. In the TestFlight build, the same from a folder never
  given to the app.
- [ ] **H9. A server's key and its address** (reliability round): with B11's Ollama server
  given a key of any words, change its address to `http://127.0.0.1:11434` and back to
  `http://localhost:11434`: Kalamu asks for the key again each time, and a job to it then
  runs.
- [ ] **H10. The page before** (#54), only if a register is in `mine`: the Windows pass's I5
  here, with Gemini. The code is the same on both systems; this is one more real register read.

### What the day can close

An issue closes once its steps here pass, and its Windows steps too, or are written in the
release notes' *Known limitations* with a follow-up issue. A fault found gets an issue of its
own, named in [Results](#results).

| Issue | Steps here | What else it waits for |
| --- | --- | --- |
| [#329](https://github.com/fmadore/Kalamu/issues/329) The Mac's share of 1.12.0 | Parts A to E and G | Nothing: it closes with this day, what was not reached moved to a new issue for the next one |
| [#148](https://github.com/fmadore/Kalamu/issues/148) The shell | Part A, D4 | Windows' A1 to A9 |
| [#144](https://github.com/fmadore/Kalamu/issues/144) Offline engines | A4, A6 to A8, D1 to D3, E6 | Windows' offline steps of Parts B and C |
| [#283](https://github.com/fmadore/Kalamu/issues/283) A server of the researcher's own | B11, H9 | Windows' G8 to G10 |
| [#53](https://github.com/fmadore/Kalamu/issues/53) A photograph's preparation | H3 | Windows' I3, I4; what is left of it (PDF pages, straightening) as a new issue |
| [#217](https://github.com/fmadore/Kalamu/issues/217) References from Zotero | H4 | Windows' I6; the citation key kept, as a new issue |
| [#214](https://github.com/fmadore/Kalamu/issues/214) Pseudonyms | H5 | Windows' I7; the copy sent to a model, as a new issue |
| [#323](https://github.com/fmadore/Kalamu/issues/323) An answer from passages | H6 | Windows' I8; answers kept and exported, as a new issue |
| [#54](https://github.com/fmadore/Kalamu/issues/54) The page before | H10 | Windows' I5 |
| The Mac App Store's listing | Part F | The twenty files committed, and uploaded in App Store Connect |

The roadmap's line *Tested on Windows; none yet on a Mac* goes for everything Parts A, G and H
passed, and the 1.13.0 notes' *Known limitations* take what failed or was not reached.

## Before giving the Mac back (30 minutes)

- [ ] **Copy everything off**, from Windows (Git Bash or PowerShell), with the SSH address the
  console gave (type the password yourself): the results and the problems' screenshots.

  ```bash
  scp -r "user@address:~/kalamu-test-day" .
  ```

  Leave out the models if the copy is slow: `results.md`, `problems/` and `screenshots/` are
  what matters.

- [ ] **Sign out**: Claude (Settings → Log out), TestFlight, the App Store and iCloud (Apple
  ID), Safari's saved logins.
- [ ] **Delete what the day left**: the second place's copies (H7), which hold the day's whole
  job database, and `~/kalamu-test-day`.
- [ ] **Keys**: Settings → API keys → remove the test keys in Kalamu, then **revoke them** at
  each provider's console.
- [ ] **Delete the server** in the provider's console: billing runs until it is deleted, not
  until you disconnect.

## The sign-off

The day ends in the same approval as the Windows pass
([windows-test-pass.md](windows-test-pass.md#the-sign-off)): the `release` environment's, on the
run of the final tag `v<version>`, which waits at *Publish the release* until the maintainer
chooses **Review deployments** → `release` → **Approve and deploy**
([development.md](development.md#releases)). It is given once for both systems, by the
maintainer; Claude, running the day, never gives it.

For the Mac, approving asserts that the disk image tried on the rented Mac is the one the release
candidate named in the run's *Release gate* step built (`v<version>-rcN`), that Part A passed
on it (signed, notarised, opened by Gatekeeper without a warning), that no failure in
[Results](#results) should hold the release, and that what was not tried on a Mac is in the
release notes' *Known limitations*. When no Mac day was held for this version, the release notes
say so, and the approval asserts that nothing in it changed what only a Mac can show.

## Results

One line per failure, and an issue for each real problem.

### 6 December 2026, 1.13.0 (disk image, M1 Mac mini 8 GB, macOS 26.7.3)

The full log is in [mac-test-day/2026-12-06/results.md](mac-test-day/2026-12-06/results.md), the
problems' screenshots beside it. Part E (TestFlight) could not be reached: the Apple account's
SMS code never came. What was not tried is in [#389](https://github.com/fmadore/Kalamu/issues/389), which follows #329.

| Part | Step | What happened | Issue |
| --- | --- | --- | --- |
| A | A12 | The review's YouTube player refuses to play (errors 152/153, the `tauri://localhost` origin) | [#377](https://github.com/fmadore/Kalamu/issues/377) |
| C | C2, C4 | Menus built on ContextMenu (a name's, a job's, rename) stretch to the window's full height in WebKit | [#378](https://github.com/fmadore/Kalamu/issues/378) |
| A, D | A4, A8, D3 | Offline model menus offer models not downloaded; the job then fails and is shown as *Interrupted* | [#379](https://github.com/fmadore/Kalamu/issues/379) |
| A | A10 | LightOnOCR-3 runs out of Metal memory on the 8 GB M1; the raw engine line is shown, nothing in `kalamu.log` | [#380](https://github.com/fmadore/Kalamu/issues/380) |
| H | H7 | Second place: the toast says a copy is kept there, the panel refuses it (1 GiB spare) | [#381](https://github.com/fmadore/Kalamu/issues/381) |
| G | G2 | Moved data folder: quitting the start-up question picks this computer's folder, with no way back | [#382](https://github.com/fmadore/Kalamu/issues/382) |
| G | G3 | The spending ceiling overshot by calls sent together ($0.053 against $0.020) | [#383](https://github.com/fmadore/Kalamu/issues/383) |
| F | F (scene 6) | Gemini 3.5 Transcribe gives no speaker labels; Voxtral used for the screenshot | [#384](https://github.com/fmadore/Kalamu/issues/384) |
| F | F (scene 7) | The screening answer squeezed into the Document column at 1280 pt | [#385](https://github.com/fmadore/Kalamu/issues/385) |
| C | C5 | The job page's *Latest result* shows the model's text, not the corrected one | [#386](https://github.com/fmadore/Kalamu/issues/386) |
| A | A15 | French at 1280 × 800: wording slips and cut-off labels | [#387](https://github.com/fmadore/Kalamu/issues/387) |
| All | — | Small notes (⌃⌘F, the Menu key in the glossary, Delete without question, focus, and others) | [#388](https://github.com/fmadore/Kalamu/issues/388) |
| B | B11 | Ollama's `think`, `truncate`/`shift` and its exact context errors measured | [#367](https://github.com/fmadore/Kalamu/issues/367) (comment) |
| B | G10 | A model changed on the server is not noticed; an Ollama panic reads as a network problem | [#372](https://github.com/fmadore/Kalamu/issues/372) (comment) |

Afterwards, in the repository:

- the roadmap's *Next*: the "On a Mac" lines and item 3 (a first run on a real Mac, the rest)
  struck for what was tried, with what was found;
  [#148](https://github.com/fmadore/Kalamu/issues/148) and
  [#144](https://github.com/fmadore/Kalamu/issues/144) closed if their Mac lines passed;
- `docs/decisions/2026-11-02-macos.md` and the release notes' *Known limitations*: what has now
  been tried on a real Mac;
- the stripping of the Mac build ([shell](decisions/2026-11-10-shell.md)), decided from D4's
  size.
