---
layout: guide
title: Costs and privacy
order: 8
lede: What a job costs, how to pay less, and exactly where your files go.
description: Estimated costs, the cheaper batch mode, caching and privacy in Kalamu.
---

[Français](fr/costs.md)

## What a job costs

Kalamu is free. With a cloud model you pay the provider, on your own account, for what you
send and what the model writes. Prices differ a great deal between models: a provider's
smallest model can cost a tenth or less of its largest.

Before a job starts, **Estimated cost** shows what it should come to, from the page counts and
the provider's published prices; for a recording, from its length. When Kalamu cannot read how long
a recording lasts, the estimate reads *length unknown*, and the cost shows in **Jobs** as the job
runs. After it, the job shows what was actually used. The
provider's invoice is the reference; prices change, and Kalamu's price list carries its date.
Kalamu fetches a newer list from its repository at startup (**Check at startup** in **Settings ›
General**, under **Models**), and checks it before using it: a list that fails Kalamu's checks is not
used, Settings says so under the list's date, and Kalamu keeps the list it has.

Providers publish their prices in US dollars. Under **Settings › Spending › Currency**, **Display
currency** lets you show estimates, ceilings and spending in another currency (`USD`, `EUR`,
`GBP`, `CAD`, `CHF` or `AUD`), using approximate exchange rates carried in the model list (no
extra network request). Stored records, ceiling limits and spreadsheet exports stay in US dollars;
your provider's invoice is always the reference.

A [server of your own](other-servers.md) costs nothing unless its owner charges. Unless you gave
its models a price in Settings, its jobs read *nothing to pay, on this computer* when it runs on
this computer, as Kalamu's own engines do, and *not priced* when it is on the network.

A photograph or a scan given as an image costs more on some older models than a PDF's page: the
older GPT-6 Astra (now replaced by GPT-6.3 Astra) reads pictures at their full size, which costs
about four times what OpenAI's other models charge for the same picture.

A rule of thumb: try the smallest model first on a few typical pages. Many collections of
clean print do not need more.

With Claude, two things can make a page cost more or less than its model's listed price. When Claude Fable,
Opus or Sonnet declines a page, Anthropic reads it again with another Claude model in the same
request: the result names the model that answered, and each model's part is counted at its own
price (a refusal before any output is free in most cases; Haiku has no such second reading).
And Claude Haiku 5.5 costs five times as much for a request longer than 100,000 tokens, such as
the analysis of a long text: the estimate and the cost count it.

## Keeping to a budget

- **A ceiling for a job.** **Stop at (USD)**, above **Start** in New job, is the most the job may
  cost, over all its runs. Until then, and while the job is not done, the job's page shows it
  under **Spent**, as *Pauses at $2.00, its ceiling*. Once its cost reaches it, Kalamu sends nothing more and pauses the job:
  what was already sent is saved and paid for, and a batch already sent in the cheaper mode is
  paid when it comes back. Near its ceiling, a job that sends several pages at the same time
  sends them one at a time where together they would pass it, so it passes its ceiling by one
  page at most, or a little more when a page costs more than estimated. In the cheaper mode, a
  batch holds only the pages the ceiling leaves room for, and the others wait until it is back
  and what it cost is known: with a ceiling below the estimate, the job can take several batches,
  one after another, each up to a day. If you close Kalamu in between, press **Resume** to send the
  rest. The job's page says
  *Paused by Kalamu* with what it cost; to go on, type a higher amount under **New ceiling
  (USD)** and press **Resume with this ceiling**, or press **Resume without a ceiling**. The ceiling holds across a restart of Kalamu.
- **A default ceiling.** In **Settings › Spending**, **Stop a job at (USD)** fills that
  field in New job, and is the ceiling of every job started without one of its own: the steps of
  a workflow, the rest of a sample, a reading with an analysis after it.
- **A ceiling for a month.** In **Settings › Spending**, **Stop all work in a month at (USD)**
  is the most all your work may cost in a calendar month, as your computer counts it: every job,
  and what the search by meaning cost, as **What was spent** adds them up. Once the month's
  spending reaches it, each job pauses before its next paid call, with what was already sent
  saved and paid for (a job whose models cost nothing, such as the offline ones, goes on); near it, as near a job's ceiling, pages that would pass it together are
  sent one at a time, and a batch holds only the pages it leaves room for. The batches other jobs
  have sent and not got back count too, at their estimate. The job's page says *Paused by Kalamu* with what the month has cost; type a
  higher amount under **New monthly ceiling (USD)** and press **Resume with this monthly
  ceiling**, or press **Resume without a monthly ceiling**: either changes the setting for every
  job. A job paused this way can also be resumed in the next month. Preparing a project's text
  for the search by meaning stops between two batches once the month reaches it, keeping what
  it prepared: raise the ceiling, then press **Update** to go on from there. Writing an answer
  from a search by meaning's passages, a question of that search, and a passage or a region read
  again from a review are refused before anything is sent once the month's ceiling is reached,
  unless the model costs nothing.
- **A job that costs far more than its estimate pauses.** When a job has cost half as much again
  as its estimate, and at least ten cents more, Kalamu pauses it and says so: look at what the
  finished pages cost before going on. **Resume** lets it go on, and it is not paused for this
  again. Turn this off in **Settings › Spending** with **Pause a job whose cost runs well past
  its estimate**.
- **Cancel stops what is not yet sent.** The pages already sent when you press **Cancel** on a
  job's page finish first, and are paid for: the page says *Cancelling: the pages already sent
  finish first, and are paid for.* until the job ends.
- **A very expensive model is flagged once chosen.** When you pick a model far dearer than the
  task needs in New job, a warning appears under the field suggesting a recommended model or a
  small sample first.

## What you spent, month by month

**Settings › Spending › What was spent** adds up what your work cost, month by month,
for one year or **Every year**; each month opens on what each provider and each project cost.
Kalamu writes a line for every paid call as it is answered, with its date, provider, model, job,
project, the tokens counted and the price applied then, so deleting a job or a project leaves
what it cost in its month, and a later price list changes nothing already spent. An engine on
this computer, or a server of your own there given no price, is counted apart under **On this
computer, nothing to pay**; a server of your own on the network given no price is counted
apart under **Not priced**, never as nothing. A page taken from what Kalamu already read costs nothing and is not counted.

![Settings › Spending: two months, one open on what each provider and each project cost, engines on this computer counted apart as nothing to pay](images/en/spending.png)

**Export as a spreadsheet…** writes every paid call of the year shown as an Excel workbook, with
a CSV file beside it, for your accounts or a grant's report. The figures are Kalamu's, worked out
from the prices it knows, in US dollars: the provider's invoice is the reference.

What you spent before Kalamu 1.12.0 was counted when Kalamu was updated, from the jobs and
projects it held that day; jobs deleted before then are not counted, and Spending says so.
The record stays on your computer: it is never sent, nor written into a project saved to a file.

From a terminal, `kalamu-cli spending` adds up the same record and `spending export` writes the same
spreadsheet: see [Spending](command-line-settings.md#spending-spending). The command line keeps to
the same limits ([What it costs](command-line.md#what-it-costs)).

## Three ways to pay less

- **Never pay twice.** Every page's result is saved as it arrives. A job that fails halfway, or
  that you stop, resumes without sending again what is done. Running a job again with the same
  files, model, prompt and settings costs nothing: Kalamu recognises the work and reuses it.
- **The cheaper mode.** For a large collection that is not urgent, choose **Cheaper** in New
  job: the job goes to the provider's batch service at half price and is answered within a
  day, often sooner. You can close the app in the meantime; the job is collected when you
  open it again. Three kinds of work are still sent immediately, at the usual price, rather than
  as a batch: an analysis that quotes the text (such as screening against a research question, or
  an interview analysis) and a transcript translated line by line with its times, where Kalamu
  checks each answer against the text as it arrives; and a register read with **Read each page
  with the page before**, where each page needs the answer to the one before it. The estimate counts them at the usual price, and under **Speed
  and price** New job says which models this applies to; when nothing in the job can go in a
  batch, **Cheaper** is not offered. Recordings transcribed with Mistral's Voxtral go in a
  batch too, but Mistral states no discount for audio: they cost their usual price, which
  **Speed and price** says, and only the wait changes. Each recording is uploaded to your
  Mistral account's storage for the batch, and deleted with the batch's other files once the
  answers are saved. Note that Mistral keeps batch results for 24 hours after a batch finishes
  (compared with about 30 days on OpenAI and Anthropic), so reopen Kalamu within a day to
  collect a Mistral batch.
- **Offline models** cost nothing at all. See [Working offline](offline.md).

## Where your files go

- **To the provider you chose, and nowhere else.** Files go directly from your computer to
  Google, OpenAI, Anthropic or Mistral, with your own API key. Kalamu has no server: its author
  never sees your files, your keys or your results.
- **Your keys** are kept in Windows Credential Manager, the macOS Keychain or your Linux
  desktop's keyring, and sent only to their provider.
- **Your results** are kept on your computer, in Kalamu's data folder, until you delete them.
- **Offline**, nothing leaves the computer.
- **A server of your own** receives your files at the address you gave: at `localhost` they
  stay on your computer; on the network they go to a machine someone runs, under that person's
  or institution's rules, and Kalamu asks first. See
  [Ollama and other servers](other-servers.md#what-is-sent-and-where).

What each provider does with what it receives (how long it keeps it, whether it may be used to
improve its models) is set by that provider's terms for API use, which are generally stricter
than for its consumer chat app, and by any agreement your institution has. If your sources are
sensitive (interviews with living people, restricted archives), read those terms, ask your
institution, and consider working offline.

Google can keep a log of each request in your Google Cloud project, requests and answers, for
up to 55 days, and does so by default in projects created from 26 October 2026. Kalamu asks it
not to, in every request it sends to Gemini, which takes precedence over the project's setting.
Once a batch sent in the cheaper mode has been collected or cancelled, or has failed, Kalamu also
deletes it at Google, with the files it left there.

The [privacy policy](../privacy.md) says in full what Kalamu sends, to whom, and what it keeps.

## Before you send sources you do not own

Check that you are allowed to: an archive's reading-room rules, a consent form, a publisher's
licence. Kalamu cannot know; it sends what you give it to the provider you choose.
