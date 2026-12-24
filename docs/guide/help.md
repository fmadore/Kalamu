---
title: When something goes wrong
nav: Troubleshooting
lede: The common problems, and what to do about each.
description: "A key that does not work, pages that failed, text cut off, a slow offline model, a full disk: the common problems in Kalamu and what to do about each."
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
stays in the [safety copies](data.md#safety-copies-of-your-work) until they are replaced, after three
days on which you open Kalamu.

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
