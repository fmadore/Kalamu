---
title: Costs and privacy
lede: What a job costs, how to pay less, and exactly where your files go.
description: What AI transcription and OCR cost in Kalamu, how to halve the price or set a ceiling, and exactly which files are sent, to whom, and what is kept.
---

[Français](fr/costs.md)

Kalamu is free. With an online model you pay its provider, on your own account, for what you send and for what the model writes. With a model on your own computer you pay nobody.

## What a job costs

Prices differ a great deal: a provider's smallest model can cost a tenth of its largest, or less. The [list of models](https://kalamu.frederickmadore.com/guide/models.html) says what each one charges for a hundred pages or an hour of sound. Try the smallest on a
few typical pages first. Clean print rarely needs more.

- **Before you start**, **Estimated cost** shows what the job should come to, from the number of pages, or the length of a recording, and the provider's published prices.
- **While it runs and after**, the job's page shows what was really used.
- **The provider's invoice has the last word.** Prices change. Kalamu's list carries its date, and Kalamu looks for a newer one when it starts.

Prices are in US dollars. **Settings › Spending › Currency** shows them in euros, pounds, Canadian or Australian dollars or Swiss francs, at an approximate rate.

A few things cost more than you might think:

- **A long text sent to Claude Haiku 5.5.** Past 100,000 tokens, a request costs five times as much. The estimate counts it.
- **A page that Claude Fable, Opus or Sonnet declines.** Anthropic has another Claude read it in the same request. The result names the model that answered, and each one's part is counted at its own price.
- **A photograph read by an older OpenAI model**, GPT-6 Astra, costs about four times what the others charge for the same picture.

## Three ways to pay less

1. **Never pay twice.** Each page is saved as it arrives. A job that stops goes on without sending again what is done, and running the same files with the same model, prompt and settings costs nothing.
2. **Wait a day for half the price.** In New job, choose **Cheaper** instead of **Faster**. The job goes to the provider's batch service, and is answered within a day, often sooner. You can close Kalamu in the meantime.
3. **Work [offline](offline.md)**, for nothing.

> **With the cheaper mode**, some work is still sent at once and at the usual price: an analysis that quotes the text, a transcript translated with its times, and a register read with **Read each page with the page before**. New job says when. Recordings sent to
> Mistral's Voxtral wait like the rest, but Mistral gives no discount for sound. And Mistral keeps the answers of a batch for only 24 hours: open Kalamu within the day to collect them.

## Keeping to a budget

| To limit | Set | Where |
| --- | --- | --- |
| One job | **Stop at (USD)** | New job, above **Start** |
| Every job, unless it has its own limit | **Stop a job at (USD)** | **Settings › Spending** |
| All your work in a month | **Stop all work in a month at (USD)** | **Settings › Spending** |

When a ceiling is reached, Kalamu sends nothing more and pauses. What was already sent is saved, and paid for. The job's page says *Paused by Kalamu*, with what it has cost, and lets you raise the ceiling or go on without one. The month's ceiling counts every job and the search by
meaning. Models that cost nothing go on working.

In the cheaper mode, a batch holds only the pages the ceiling leaves room for. The others wait until it is back and what it really cost is known, and the job's page says so. With a ceiling below the estimate, a job therefore takes several batches, one after another, each up to a day. If you close Kalamu in
between, press **Resume** to send the rest. The batches your other jobs have sent and not got back count towards the month's ceiling, at their estimate.

Two other things protect you:

- **A job that costs far more than its estimate pauses** once it is half as much again, and at least ten cents over. Look at what the finished pages cost, then press **Resume**. A box in **Settings › Spending** turns this off.
- **A model much dearer than the task needs is flagged** when you choose it, with a cheaper one to try.

**Cancel** stops what has not been sent yet. The pages already on their way finish first, and are paid for.

## What you spent, month by month

**Settings › Spending › What was spent** adds up your work by month, and each month opens on what each provider and each project cost.

![Settings › Spending: two months, one open on what each provider and each project cost, engines on this computer counted apart as nothing to pay](images/en/spending.png)
*Two months of work, one open on its providers and projects.*

**Export as a spreadsheet…** writes every paid call of the year as an Excel workbook, with a CSV beside it, for your accounts or a grant's report. Deleting a job does not change what it cost, and a new price list does not either. The record stays on your computer.

From a terminal, `kalamu-cli spending` adds up the same record: see [Spending](command-line-settings.md#spending-spending).

## Where your files go

- **To the provider you chose, and nowhere else.** They go straight from your computer to Google, OpenAI, Anthropic or Mistral, with your own key. Kalamu has no server: its author never sees your files, your keys or your results.
- **With an offline model, nowhere at all.**
- **To a [server of your own](other-servers.md#what-is-sent-and-where)**, they go to the address you gave. On your computer they stay there. On the network they go to a machine that someone runs, under that person's rules, and Kalamu asks first.
- **Your results stay on your computer**, in Kalamu's [data folder](data.md), until you delete them.

What a provider does with what it receives is set by its terms for API use: how long it keeps it, and whether it may train on it. They are generally stricter than those of its chat app, and your institution may have an agreement of its own. If your sources are sensitive (interviews with
living people, restricted archives), read those terms, ask your institution, and consider working offline. You can also have a project [refuse every online model](projects.md#keep-a-project-on-this-computer).

Kalamu asks Google, in every request, not to log what it is sent, whatever your Google Cloud project is set to. It also deletes at Google each batch it has collected, with its files. The [privacy policy](../privacy.md) says in full what is sent, to whom, and what is kept.

## Before you send sources you do not own

Check that you may: an archive's reading-room rules, a consent form, a publisher's licence. Kalamu cannot know. It sends what you give it to the provider you choose.
