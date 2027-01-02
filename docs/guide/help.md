---
title: When something goes wrong
nav: Troubleshooting
lede: The common problems, and what to do about each.
description: "A key that does not work, pages that failed, text cut off, a slow offline model, a full disk: the common problems in Kalamu and what to do about each."
---

[Français](fr/help.md)

## A key does not work

Press **Test** beside it, in **Settings › API keys**.

- **The provider refuses the key.** Check that you copied all of it, that it has not been deleted on the provider's site, and that the account has billing set up. Most providers refuse a key without it, even for cheap models.
- **A proxy or a firewall answered instead of the provider.** Your network stopped the request. Kalamu goes through the proxy your system uses, so ask the people who run the network to let it reach the provider, or try another connection. A proxy that asks for a name and a password cannot be used yet.

## A job stopped, or some pages failed

Open the job. Each failed page says why. Most often the connection dropped, the provider was busy, or it refused the page. **Retry failed pages** sends only those again.

- **The provider asks Kalamu to slow down.** Accounts have a limit of requests a minute, and new ones a low one. Kalamu waits as long as it is asked, then goes on more slowly. If you know your limit, set it in **Settings › API keys**, under **More choices**: **Requests a minute, at most**.
- **The connection dropped.** After three failures in a row, Kalamu pauses and says *Paused by Kalamu*. It goes on by itself once the provider answers again. Nothing is lost or paid twice.
- **An analysis came back empty.** Kalamu tries again with more thinking, if the model has it, and keeps the first full answer. If none comes, choose another model rather than running it again.
- **A translation or a correction came back empty.** The page fails, and Kalamu does not ask again by itself. **Retry failed pages** asks once more. If it is empty again, [name its language](offline.md#texts-in-african-languages) in the prompt, or use another model for that page.
- **The job is gone from the screen.** Look under **To resume**, at the foot of the sidebar.

Kalamu keeps the computer awake while a job runs. A job in the cheaper mode does not need it: the provider does the work, and Kalamu collects the answers later.

## The text is cut off, or lines are missing

- **The page is marked as cut off.** The answer reached the longest text the model can write. Send fewer pages at a time.
- **Lines are missing in the middle.** That is the model's mistake. Read the page with a second model and [compare](review.md#compare-models), or take a stronger one for those pages.
- **Two pages are in one picture.** Let New job split them, so that each page is read by itself.
- **`[tbl-0.html](tbl-0.html)` stands where the page has a table.** Up to version 2.2.0, Kalamu lost the tables that Mistral OCR read. Read the document again in a new job, with the same model and settings: only the pages without their tables are paid for again.
- **What someone says is missing from a transcript made on this computer.** Up to version 2.3.0, a voice recorded very quietly could be taken for silence. Transcribe the recording again in a new job, with the same model and settings: only the parts with ten seconds or more without a word are heard again.
- **A transcript by Gemini Transcribe 1 has one time for several minutes.** Up to version 2.3.0, it did when speakers were not labelled. A new job with the same settings gives a time to every sentence or so, and those parts are paid for again.

## An offline model is slow, or runs out of memory

Slowness is normal on a computer without a usable graphics processor, above all for the OCR and language models. Take a smaller one, Tesseract for clean print, or an online model. See [How fast?](offline.md#how-fast)

If a page fails because *the computer ran short of memory*, close other apps, then press **Retry failed pages**. Kalamu has already tried twice. If it happens again, take a smaller model.

## A server of your own does not answer

Kalamu says why in a sentence. [Ollama and other servers](other-servers.md#when-it-does-not-work) lists each one, with what to check.

## The cost is higher than I expected

Look at what the job really used, on its page. Estimates rest on averages. Long handwritten pages, a newspaper read with another prompt than *Newspaper or magazine*, long answers and a high level of thinking can all cost more. Next time, set [a ceiling](costs.md#keeping-to-a-budget), take a smaller model, or
use the [cheaper mode](costs.md#three-ways-to-pay-less).

## Where are my results?

In Kalamu, on your computer, until you delete the job. [Export](export.md) them to use them elsewhere.

Deleting a job deletes your corrections and takes its results out of your projects. The model's answers are kept, so that you never pay for the same pages again, until **Clear unused results** in **Settings › Storage** removes them. Your own files are never touched. What you delete also stays in the
[safety copies](data.md#safety-copies-of-your-work) for three days of use.

## The disk is full

Kalamu pauses the job and names the disk. The pages already read are kept. Free some space, then press **Resume**. **Settings › Storage** shows what Kalamu itself takes. A job needs at least 1 GB free on the disk of Kalamu's data, and 256 MB where the results are written.

## Kalamu cannot read its job database

A power cut or a failing disk can damage it. Kalamu says so as it starts, and offers **Open the copy**, with its date, or **Start with an empty list** if there is no copy yet. The damaged file is kept, never deleted, in the folder the message names. **Quit** changes nothing.

Some damage only shows a moment after Kalamu opens. It then asks whether to open the newest copy instead.

## A screen stopped working

What you saved is safe, and running jobs carry on. Press **Go back**, or choose another screen. If it keeps failing, press **Reload the window**, and please [report it](#reporting-a-problem).

## Reporting a problem

1. In **Settings › About**, press **Save a diagnostics file…**. It gathers Kalamu's logs, its settings and the versions of what it runs on. The dialog lists every file before you save.
2. Press **Report a problem**, beside it. It opens a form on GitHub. Attach the file, and say what you were doing.

The diagnostics file never holds your documents, any text read from them, your prompts, your keys, your user name or the addresses of your servers. Kalamu sends nothing by itself, and you can open the file to see for yourself.

From a terminal, `kalamu-cli diagnostics save` writes the same file: see [Diagnostics and version](command-line-settings.md#diagnostics-and-version-diagnostics-about).

## Questions

**Is Kalamu really free?** Yes. It is free and open source, with every feature. You pay only the provider you choose, if you choose one.

**Which languages does it work in?** The interface is in English, French and German. Your documents can be in any language the model reads.

**Can I trust the result?** As much as you checked it. Kalamu makes checking quick and keeps a record of it. It cannot make a model reliable.

**Does it train a model on my documents?** Kalamu does not. What a provider may do is in its terms: see [Where your files go](costs.md#where-your-files-go).

**Something else?** Open an [issue](https://github.com/fmadore/Kalamu/issues) on GitHub, or look the word up in the [glossary](https://kalamu.frederickmadore.com/guide/glossary.html).
