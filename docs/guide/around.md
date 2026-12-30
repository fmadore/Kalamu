---
title: Find your way around
lede: What each screen is for, how to follow your jobs while you do something else, and where each setting is.
description: "The screens of Kalamu and what each is for: jobs that run in the background, how to take one up again, the keyboard, text sizes and settings."
---

[Français](fr/around.md)

Everything is reached from the sidebar, on the left.

| Where | What it is for |
| --- | --- |
| **New job** | Choose files, a model and a prompt, see the estimated cost, and start |
| **Projects** | Your documents by research project, with every reading made of them, a search, a dictionary of names and a list of what still needs checking |
| **Workflows** | Several steps run one after another: read the text, check it, then analyse it |
| **All jobs** | Every job you ran, to search, sort, rename or delete |
| **Prompts** | The instructions given to models, those Kalamu ships and your own, and the questions of a [quick decision](quick-decision.md) |
| **Settings** | Keys, offline models, other servers, spending, storage, language and text size |
| **Glossary** | Plain explanations of the words these tools use, from OCR to hallucination |

## Follow your jobs

The sidebar lists your jobs by what they need from you. **For you to check** comes first: a step of a [workflow](workflows.md) waits for you to read its text. Then come those **Running**, those **Unfinished**, and the last ones
**Finished**. **All jobs** has the rest.

### Let a long job run

Two hundred pages can take a while, and you do not have to watch.

- **Close the window.** If a job is running, a project is being prepared for the search by meaning, or an answer you asked for has not come yet, Kalamu asks. **Keep running in the background** leaves it at work behind an icon: in the notification area on Windows, in the menu bar on a Mac, in the tray on Linux if your desktop shows one.
  The icon says how far the work is, and opens the window again or pauses every job.
- **Or stop there.** **Pause and quit** keeps every finished page, and waits a moment for the pages and answers already asked for, because they are paid for.
- **Wait for the notification.** One tells you when a job is done, when some pages failed, or when a workflow has a text for you to check. The taskbar button, or the Dock icon, shows the progress.

Kalamu keeps the computer from falling asleep while a job runs. On a Mac, closing the window never quits: <kbd>⌘</kbd> <kbd>Q</kbd> does, after asking.

### Take up a job again

A job that was paused or cut short is listed under **To resume**. Choose its name to see where it stopped, which sends nothing. Choose **Resume** to go on: only the pages that are left go to the same provider, and are paid as usual.

### Several jobs at once

In **All jobs**, tick the jobs you want and choose **Add to a project…** to put their documents in a project. The **⋯** menu of a job, here and at the top of its own page, renames it, adds it to a project or deletes it.

## From the keyboard

The [list of shortcuts](https://kalamu.frederickmadore.com/guide/shortcuts.html) has them all, for each system. Kalamu shows them too, under **Keyboard** in its **Glossary**. These four are worth knowing from the first day:

| | Windows and Linux | Mac |
| --- | --- | --- |
| Open New job | <kbd>Ctrl</kbd> <kbd>N</kbd> | <kbd>⌘</kbd> <kbd>N</kbd> |
| Search in the screen you are on | <kbd>Ctrl</kbd> <kbd>F</kbd> | <kbd>⌘</kbd> <kbd>F</kbd> |
| In a review, mark the page reviewed or save your correction | <kbd>Ctrl</kbd> <kbd>Enter</kbd> | <kbd>⌘</kbd> <kbd>Return</kbd> |
| In a review, go to the next place where two models differ | <kbd>F</kbd> | <kbd>F</kbd> |

Everything can be reached with <kbd>Tab</kbd>. Its first press shows **Skip to main content**, which goes past the sidebar. On a Mac, <kbd>Tab</kbd> stops only at text fields unless *Keyboard navigation* is on in System Settings › Keyboard; <kbd>Option</kbd> <kbd>Tab</kbd>
stops at every control.

## The size of the text

**Settings › General** begins with **Appearance and language**: the theme (light, dark, or the same as the system), the language of the interface, and two sizes.

- **Size of the interface** changes everything in the window. <kbd>Ctrl</kbd> <kbd>+</kbd> and <kbd>Ctrl</kbd> <kbd>−</kbd> do it from any screen (<kbd>⌘</kbd> on a Mac). In the review of a scan, the same keys zoom the scan.
- **Size of the text being read** changes only the text you check and correct in a review.

## Find a setting

Type in **Find a setting**, at the top of **Settings**: *backup* finds your safety copies, *monthly budget* your spending limit. Or go to the section you need:

| Section | What it holds |
| --- | --- |
| **API keys** | The key of each provider, and how many requests a minute it allows ([Add an API key](install.md#add-an-api-key)) |
| **Offline models** | The models to download and use on this computer ([Working offline](offline.md)) |
| **Ollama and other servers** | Models that run on a server of yours, or of your institution ([Ollama and other servers](other-servers.md)) |
| **General** | Theme, language, text sizes, how many pages are read at once, the list of models and prices, the command line |
| **Storage** | Where your work is kept, how much room it takes, and your safety copies ([Your data](data.md)) |
| **Spending** | What each month cost, and a ceiling for it ([Costs](costs.md)) |
| **About** | Your version, this guide, and a file to send when something goes wrong ([Troubleshooting](help.md)) |
