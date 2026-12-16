---
layout: guide
title: When something goes wrong
nav: Troubleshooting
order: 10
lede: The common problems, and what to do about each.
description: Troubleshooting Kalamu, with answers to common questions.
---

[Français](fr/help.md)

## A key does not work

In **Settings › API keys**, press **Test**. If the provider refuses the key: check that you
copied all of it, that the key has not been deleted on the provider's site, and that the
account has billing set up (most providers refuse API calls without it, even for cheap
models).

If Kalamu says that a proxy or a firewall answered in the provider's place, the key was not
checked: the network you are on stops the request before it reaches the provider. Kalamu goes
through the proxy your system is set to use; ask the network's administrators to let Kalamu
reach the provider, or connect through another network. A proxy that asks for a name and
password cannot be used yet.

## A job stopped or some pages failed

Open the job: each failed page explains why in plain language. The usual causes are a dropped
connection, a busy provider (Kalamu waits and retries automatically), or a page the provider
refused. Click **Retry failed pages** on the job's page and only the failed pages are retried.

An analysis that returns an empty answer for a long text is not saved: Kalamu retries with
higher reasoning effort where supported (*Medium*, then *High*) and keeps the first complete
answer, recording the level used. If every attempt still comes back empty, the page lists the
levels tried: choose another model rather than running it again.

A job that was paused, or cut short because the app was closed, is at the foot of the sidebar
under *To resume*.

## A provider asks Kalamu to slow down

Providers limit how many requests an account may send a minute, and their lower tiers allow
few. When a provider refuses for that reason, Kalamu waits as long as it asks, and every job
sending to that provider waits with it, then sends more slowly and speeds up again as answers
come back. Such a refusal is not counted among a page's tries, so a burst of them no longer
fails pages that a minute's wait would have read.

If you know your account's limit, set it in **Settings › API keys**: under the provider, open
**More choices** and fill in **Requests a minute, at most**. It applies at once, to jobs already
running too, and leaving it empty removes it. It costs nothing and sends nothing.

## The connection dropped during a job

When three requests in a row to a provider cannot connect (the network dropped, the laptop
slept), Kalamu pauses the job and says so: *Paused by Kalamu*. Nothing is lost: the pages
being read go back in the queue and nothing is paid twice. The job resumes on its own once the
provider answers again; to know, Kalamu asks the provider for its list of models, after 15
seconds and then less often, which is free and carries none of your files. Press **Resume** to
try at once, or **Pause** to keep it paused until you resume it.

While a job runs, Kalamu keeps the computer from going to sleep (the screen may still turn
off). A job waiting for a batch in the cheaper mode does not keep it awake: the provider does
the work, and Kalamu collects the answers when the computer is back.

## The text is cut off, or lines are missing

- A page marked as cut off reached the model's output limit: read fewer pages per call.
- Lines missing in the middle of a page are a model's mistake. Read the page with a second
  model and [compare](review.md#compare-models), or use a stronger model for those pages.
- For a spread photographed as one image, accept the fix New job proposes, so each page is
  read on its own.

## A server of your own does not answer

When adding Ollama or a university's server fails, or one of its models stops working, Kalamu
says why in a sentence; [Ollama and other servers](other-servers.md#when-it-does-not-work) lists
each one with what to check.

## An offline model is very slow

That is expected on a computer without a usable graphics processor, above all for the vision
and language models. Use a smaller Whisper size, Tesseract for clean print, or a cloud model.
See [Working offline](offline.md#how-fast).

## An offline model ran short of memory

A page that fails with "The computer ran short of memory, or of graphics memory, for the
offline model" asked for more memory than was free at that moment, as can happen on an 8 GB Mac
when other apps are open. Kalamu has already read it once more by itself, a few seconds later,
and it ran short again. Close other apps, then click **Retry failed pages**: the pages already
read are kept. If it happens again, choose a smaller model. The engine's own words are in the
log, and in the diagnostics file you save for a report.

## The cost is higher than I expected

Look at the job's actual usage, and at the model's price in the list. The estimate counts what
a model writes and the thinking it is billed for before writing, at the level chosen under
*Thinking* (some models, such as Gemini 4, think far more than others), and treats pages read
with the *Newspaper or magazine* prompt, as well as PDFs whose text layer is small print, as pages
full of small print. A region read again is priced as the part of the page sent.
Long handwritten pages, a newspaper scanned as images and read with another prompt, and
analyses with long answers can still cost more than the estimate's averages. For the next batch:
a smaller model, or the [cheaper mode](costs.md#three-ways-to-pay-less).

## Where are my results?

On your computer, in Kalamu's data folder, until you delete the job. Deleting a job deletes
its corrections and its place in your projects; the answers the models gave stay in Kalamu's
store, so the same pages are never paid for twice, until **Clear unused results** (**Settings ›
Storage**) removes them. Your original files are never touched. To keep or share results,
export them.

What is deleted is overwritten in Kalamu's files as it goes, not left in their free space. It
stays in the [safety copies](#safety-copies-of-your-work) until they are replaced, after three
days on which you open Kalamu.

## What Kalamu keeps, and how much room it takes

**Settings › Storage** shows Kalamu's data folder, with **Show in File Explorer**
(**Show in Finder** on a Mac, **Show in File Manager** on Linux), and what each part takes: offline
models, original files from
project files, jobs, answers and corrections, frozen texts, the search's index and vectors,
safety copies, logs and working copies. Under each, a line says what clearing it costs and
where it is done: removing an offline model is free to undo by downloading it again, while
the search by meaning's vectors can only be made again by paying for the embedding again.
**Clear the copies for listening** frees the copies of recordings converted for the review's
player; they are made again, on your computer, when played. Measuring sends nothing.

## Moving Kalamu's data to another disk

When the system's disk is small, or you want your data on an encrypted disk, use **Move…**
under **Settings › Storage**. Choose a folder: Kalamu says how much it will copy and
how much room the disk has, then copies everything and reads each file back to check it. You
can keep working meanwhile, or press **Stop**. Once the copy is checked, **Restart now** (or
whenever you next open Kalamu) switches to the new folder: Kalamu brings in what changed since
the copy, copies the job database whole and checks it, and only then uses the new folder. If
anything fails on the way, Kalamu keeps using the old folder and says so. **Cancel the move**
forgets a copy waiting for the restart and removes it.

The old folder is left as it was, with a short `MOVED.txt` inside, until you delete it. Your
logs and the copies for listening are not copied. Moving waits until no job is running.

To come back to the folder the data was moved from, rename that old folder or move it elsewhere
first, keeping it until you are sure you no longer need it, then use **Move…** and choose the
folder that held it: Kalamu copies the data folder in use there, as for any move. Kalamu refuses
to copy over the old folder while it is there, since work done in it when the moved folder could
not be found is only there.

Kalamu refuses a folder that OneDrive, Dropbox, Google Drive, iCloud Drive or another service
syncs, as far as it can tell: a service copying the job database while Kalamu writes to it can
damage it. On a Mac it warns about the Desktop and Documents, which iCloud may sync. If the
moved folder is on a disk that is not connected when Kalamu opens, Kalamu asks whether to
**Use the folder on this computer** for now or **Quit**, so you can connect the disk first.
Quitting Kalamu while it asks, or closing the question, quits.
The Mac App Store's Kalamu cannot move its data folder, which macOS keeps for it; the copy from
the disk image can.

## The disk is full

Before a job starts, Kalamu checks that the disk holding its data has at least 1 GB free, and
the disk the results are written to at least 256 MB. If not, or if the disk fills while the
job runs, Kalamu pauses the job and says so: *Paused by Kalamu*, with the disk that is full.
The pages already read are kept. Free some space (**Settings › Storage** shows what
Kalamu keeps), then press **Resume**. A page whose answer arrived just as the disk filled is
asked for again, and paid for again. A project saved to a file is checked first too: the disk
you save it to must have room for the file and 256 MB more, and opening a project file needs
room for it on the disk of Kalamu's data with 1 GB left after. Short of that, Kalamu writes
nothing and says how much is free and how much is needed. Elsewhere (an export, a table) a full
disk gets the same message as a job: free some space and try again.

## Safety copies of your work

Kalamu keeps everything (your jobs, corrections, projects and the answers you paid for) in one
file, its job database. It copies that file by itself: once each day you open Kalamu, the last
three kept, and once before an update changes it. The copies stay on your computer. **Settings
› Storage › Safety copies** lists them with their date and size, shows the folder with **Show
in File Explorer** (**Show in Finder** on a Mac, **Show in File Manager** on Linux), and **Open this
copy…** opens one in place of
the database, after asking: Kalamu restarts, and the database as it was is kept in the same
folder, *Set aside*, so nothing is deleted. Work done after the copy's date does not show.
Opening a copy waits until no job is running.

A copy is not made when it would leave the disk with less than 1 GB free; Settings then says
so. Free some space and the next day's copy is made.

### A copy in a second place

These copies are on your computer, so a lost, stolen or broken computer takes them with it.
Under the list, **Also keep a copy in another folder…** asks for a folder: the folder that
OneDrive, Google Drive, iCloud Drive, Dropbox or Proton Drive keeps in sync, or a USB drive.
Before anything is written, Kalamu says which service syncs that folder, when the folder's
name tells it, and that the copy holds everything: the text of your sources, your transcripts
and corrections, your projects and your dictionary. Kept in a synced folder, the copy is sent
to that service's servers, as any file you put there is; Kalamu itself sends nothing and asks
for no account. Click **Keep a copy there** to agree.

From then on, each day you open Kalamu, the newest daily copy goes into a folder named
`Kalamu safety copies` inside the folder you chose, and the copy Kalamu put there before is
removed once the new one is whole. Only one copy is kept there, to spare your service's
space; Kalamu never touches the other files in that folder. Settings shows the folder, with
**Show in File Explorer** (**Show in Finder** on a Mac, **Show in File Manager** on Linux), and the
date and size of the copy
there. When the folder cannot be reached (a drive not plugged in, a service signed out),
Settings says so and Kalamu tries again the next time it opens; so too when the copy put
there before cannot be removed yet, as while its sync service still holds it. No copy goes there either
when its disk would keep less than 1 GB free beyond the copy, as on a small USB drive: the
folder is still kept, and Settings says how much is free. If you delete the copy from that
folder yourself, Settings no longer shows it, and Kalamu puts the newest copy there again the
next time it opens. **Stop keeping a copy there** turns it off; the copy already there stays
until you delete it.

If you have a project kept on this computer, Kalamu will not use a second place, because each
copy holds every project: it refuses to set one up and writes no copy while any project is kept
on this computer, naming which one. Settings says so as soon as you keep a project on this
computer, and once no project is kept, the newest copy goes there again at once.

### Opening a copy from another folder

On a new computer, after a loss, install Kalamu and let your service bring back its folder.
Then, in **Settings › Storage › Safety copies**, click **Open a copy from another folder…** and
choose the copy (a file named like `jobs-daily-2026-11-25-091204.sqlite`). Kalamu copies it
next to its own copies and checks it first: a file that is not a copy of Kalamu's job
database, one made by a newer version, or one not fully downloaded yet is refused, and nothing
changes. Once checked, the copy is listed as *From another folder* and Kalamu asks whether to
open it, as **Open this copy…** does: Kalamu restarts, and the database it replaces is kept.

From a terminal, `kalamu-cli copies` lists the copies, sets the second place and brings a copy in:
see [Safety copies](command-line-settings.md#safety-copies-copies).

## Kalamu says its job database cannot be read

If the file was damaged (a power cut, a failing disk), Kalamu says so as it starts, before its
window opens, and offers **Open the copy**, naming the copy's date, or, when there is no copy
yet, **Start with an empty list**. Either way the damaged file is kept, never deleted, in the
copies folder the message names; **Quit** changes nothing. The message also names the folder
of Kalamu's logs, to send with a [report](https://github.com/fmadore/Kalamu/issues).

Some damage shows only when Kalamu checks the whole file, a moment after it opens: it then
asks whether to open the newest copy in its place, and **Settings › Storage › Safety copies**
says so until you do.

If a job made by a newer version of Kalamu cannot be read, it is left out of the list and
named once when Kalamu starts; it is kept as it is.

## A screen stopped working

Kalamu then says *This screen stopped working* in its place. Everything you saved is kept, and
running jobs carry on. Click **Go back**, or choose another screen in the sidebar; if a screen
keeps failing, click **Reload the window**. Kalamu writes what went wrong to its log, without
any of your documents' text: the `logs` folder inside the data folder Settings shows on
Windows, `~/Library/Logs/Kalamu` on a Mac, and `~/.local/state/kalamu` on Linux. Attach the diagnostics file when you report the
problem.

## Reporting a problem

**Settings › About** has **Report a problem**, which opens GitHub's forms in your browser, and
beside it **Save a diagnostics file…**. That button gathers into one zip file what helps find a
bug: the logs of the last seven days, what Kalamu wrote if it crashed (`panic.log`), the
versions of Kalamu, your system, the webview, FFmpeg, llama.cpp and Tesseract, the offline
models installed, the graphics processors found and the one chosen, your settings, and, for each Ollama server
you added that answers, its version and the models it holds in memory with their sizes. Before
you save it, the
dialog lists each file it holds and its size, and says what is never in it: your documents or
any text read from them, your prompts and the answers, your API keys, your user name, and the
names and addresses of your own servers. Every path keeps only its last two parts, so a folder
named after you does not show.

Click **Save…**, choose where the file goes, then attach it to your report on GitHub: the bug
form asks for it, with your system (Windows x64, Windows ARM64, macOS or Linux) and where your copy
came from. Kalamu sends nothing itself, and saving the file costs nothing. You can open the zip
to see what it holds before you attach it.

From a terminal, `kalamu-cli diagnostics save` writes the same file: see [Diagnostics and
version](command-line-settings.md#diagnostics-and-version-diagnostics-about).

## Questions

**Is Kalamu really free?** Yes: free and open source, with every feature. You pay only the AI
provider you choose, if you choose one.

**Does it work in French?** The interface is in English and French. Documents can be in any language the model reads.

**Can I trust the result?** As much as you checked it. Kalamu makes checking quick and keeps a
record of it; it cannot make a model reliable.

**Something else?** Open an [issue](https://github.com/fmadore/Kalamu/issues) on GitHub, or
look up a word in the app's **Glossary**.
