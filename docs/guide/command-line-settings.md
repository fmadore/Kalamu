---
title: Settings, servers and storage
nav: Settings and storage
lede: Change Kalamu's settings, save and test keys, add your own servers, download offline models, see what your work cost and look after the data folder, from a terminal.
description: Set keys, add servers, download offline models, follow spending and look after the data folder from a terminal, with kalamu-cli.
---

[Français](fr/command-line-settings.md)

These do what the app's **Settings** does, with the same code: a change made here shows in the app.
What [the command line](command-line.md) says once holds here: how things are named, asking first
and `--yes`, and <kbd>Ctrl</kbd>+<kbd>C</kbd>.

## Settings (`settings`)

`settings` lists every setting the app keeps, with its value, its label in the app and what it
takes. `settings set <NAME> <VALUE>` changes one, checked as the app's control would check it.

```bash
kalamu-cli settings
kalamu-cli settings set concurrency 4                    # Pages sent at the same time
kalamu-cli settings set requests_per_minute.gemini 15    # Requests a minute, at most
kalamu-cli settings set default_ceiling_usd 2.50         # Stop a job at (USD)
kalamu-cli settings set month_ceiling_usd none           # Stop all work in a month at (USD)
kalamu-cli settings set pause_past_estimate on
```

A value is a number, `on` or `off`, one of the choices `settings` lists, or `none` for one that may
be empty. Values are kept as the app keeps them: pages at once between 1 and 8, a limit a minute of
at most 10,000 (`0` or `none` for no limit), an amount in whole cents (`none`, `0` or less for no
ceiling). `requests_per_minute.<provider>` sets one provider's limit.

- `theme`, `language` and `currency` (**Theme** and **Language of the interface** in **Settings ›
  General**, and **Display currency** in **Settings › Spending**) can be changed, but they are the
  window's: messages from `kalamu-cli` stay in English and amounts in US dollars. `language` also
  chooses the language a synthesis or a next interview's brief is written in when `--language` is
  not given ([Themes across interviews](command-line-projects.md#themes-across-interviews-projects-themes)).
- Whether the offline engines use the graphics processor is a setting:

  ```bash
  kalamu-cli settings set ocr_graphics_processor on
  ```

- Consent to send your files to a provider is given in the app only; `--allow-send` agrees for one
  run ([Sending your files](command-line.md#sending-your-files-consent-and-keys)).
- A few listed settings have no control in the app (the formats and folder New job starts from, the
  export choices) and are not changed here either.

## Keys (`keys`)

`keys` lists each provider with where its key comes from: an environment variable, the system
keychain, none, or none needed (an offline engine). The other actions do what **Save**, **Test** and
**Remove** do in **Settings › API keys**.

```bash
kalamu-cli keys save gemini      # asks for the key without showing it
kalamu-cli keys test gemini      # asks Gemini which models the key opens
kalamu-cli keys remove gemini
```

- `keys save <PROVIDER>` reads the key typed at the prompt, which is not shown, or from the standard
  input in a script (`kalamu-cli keys save gemini < key.txt`), never as an argument, which your
  shell's history would keep. The key is checked as the app checks it (a space or an invisible
  character pasted with it is refused) and saved where the app reads it: Credential Manager on
  Windows, the Keychain on macOS, your desktop's keyring on Linux.
- `keys test <PROVIDER>` sends the key to that provider only, which answers with the models it
  opens. Nothing else is sent, and nothing is paid.
- `keys remove <PROVIDER>` removes the key from the keychain.

`--no-keychain` refuses `keys save` and `keys remove`. The key of a server of your own is saved with
the server ([below](#your-own-servers-servers)).

## Your own servers (`servers`)

`servers` lists the servers you added, in the app or here, with each model and what its trial
showed it can do. The other actions do what **Settings › Ollama and other servers** does
([Ollama and other servers](other-servers.md)).

```bash
kalamu-cli servers find http://192.168.1.20:11434              # what answers there, and its models
kalamu-cli servers add http://192.168.1.20:11434 --name "Lab"  # find, try every model, save
kalamu-cli servers add http://localhost:11434 --name Ollama --model glm-ocr
kalamu-cli servers try Lab                                     # try its models again
kalamu-cli servers try Lab --address http://192.168.1.30:11434 # a new address, tried again
kalamu-cli servers add http://localhost:11435 --name "Mac mini" --another-computer --memory 64
kalamu-cli servers remove Lab
```

- `servers find <ADDRESS>` asks the server what it is and which models it has, and tries nothing.
  Like `add` and `try`, it waits up to three minutes for a server that starts only when it is asked.
- `servers add <ADDRESS> --name <NAME>` finds the server, tries each model (or those named with
  `--model`, repeated or separated by commas), and saves the server with the models that earned a
  task. As in the app, a model is offered only for what its trial showed, never for what you
  declare ([The trial, and what it decides](other-servers.md#the-trial-and-what-it-decides)).
  `--at-once` is how many requests it is sent at the same time, from 1 to 8 (1 by default).
- `servers try <SERVER>` tries a saved server's models again (`--model` for some, or a new one,
  `--drop` to take one off), and changes its name (`--name`), its address (`--address`) or how many
  requests it is sent at once (`--at-once`). A decision model that `servers find` says *says it is
  a decision model* is given a quick decision's trial too, and once it passes, the server's line
  says *answers quick decisions on texts* (or *on texts, pictures and pages*); a server added
  before that trial existed earns it with `servers try`
  ([Quick decision](quick-decision.md#on-a-server-of-your-own)). A model that places the text of the
  trial's page *reads pages and says where their text sits*: its jobs can be given `--format alto`,
  `page-xml` and `searchable-pdf`
  ([Soma on a server of your own](other-servers.md#soma-on-a-server-of-your-own)).
- `--another-computer` (to `add` or `try`) says that an address on this computer leads to
  another computer, such as an SSH tunnel's end, as the box **This address leads to another
  computer (for example an SSH tunnel)** does in the app
  ([Ollama on another computer, through an SSH tunnel](other-servers.md#ollama-on-another-computer-through-an-ssh-tunnel)):
  the server then counts as on the network, its consent is asked, and a project kept on this
  computer is refused it. `--memory <GB>` gives that server's memory, which Ollama does not say;
  `try --no-memory` forgets it, and `try --this-computer` unticks the box. `servers` lists where
  each server is (*on this computer*, *on another computer*, *on the network*) and its memory.
- `servers remove <SERVER>` removes the server and its key; its jobs and results stay. It asks
  first, or takes `--yes`.

**What a trial sends.** Each model is sent Kalamu's own short texts, bundled picture and bundled
page, nothing of yours. A model that earns nothing is not saved, and a server with no such model is not saved at all.
A trial lasts only while the command runs, so finding, trying and saving are one command;
<kbd>Ctrl</kbd>+<kbd>C</kbd> stops it, and nothing is saved.

**A new address, the box ticked or unticked, or a server removed,** withdraws the consent you gave a project's search by meaning
to send its text to that server, as in the app. A model's limits and prices, under **More
choices**, are set in the app.

**A server that asks for a key.** Add `--asks-key` (to `find`, `add` or `try`), and `kalamu-cli`
reads the key as `keys save` does, typed unseen or from the standard input, never as an argument.
It goes with that server only, saved in the system keychain. `servers try --new-key` replaces it,
and `--no-key` removes it. If saving fails while changing the address, check the address with
`kalamu-cli servers` before entering the key again. A new address can be saved without its
key if the keychain is locked.

## Ollama on this computer (`ollama`)

`ollama` says whether Ollama answers at its usual address on this computer
(`http://localhost:11434`) and whether it is among your servers, then lists the models Kalamu
suggests for it that it does not have yet, with what each is for and its download size, as
**Settings › Ollama and other servers** does
([Add Ollama on this computer](other-servers.md#add-ollama-on-this-computer)).

```bash
kalamu-cli ollama
kalamu-cli ollama pull gemma4:e2b
kalamu-cli servers add http://localhost:11434 --name Ollama
```

`ollama pull <MODEL>` asks Ollama to download one of them, after checking that the disk where Ollama
keeps its models has room, and shows its progress. The download is Ollama's, from ollama.com: Kalamu
sends Ollama only the model's name. <kbd>Ctrl</kbd>+<kbd>C</kbd> stops it; Ollama keeps what came
down, and pulling again goes on from there. Then add the model with `servers add`, or with
`servers try` if Ollama is already added.

`--server <SERVER>` asks a saved Ollama server instead, by its name or id, one whose address is on
this computer, such as an SSH tunnel's end (a server on the network is refused, as in the app):

```bash
kalamu-cli ollama --server "Mac mini"
kalamu-cli ollama pull gemma4:26b --server "Mac mini"
```

For a server said to lead to another computer, the suggestions are marked as fitting its memory
or not when you gave it (`servers add --memory`), and none is recommended otherwise; the model is
downloaded by the server's Ollama and kept on the server's own disk, whose room Kalamu does not
check. When the server cannot reach ollama.com, `kalamu-cli` says so, with Ollama's own words.

## Offline models (`offline`)

`offline` prints the detected system memory and graphics processor first (`offline_hardware` with
`--json`), then lists the files of each offline engine as **Settings › Offline models** does —
including each model's green / yellow / red usability estimate (`comfortable`, `slow or tight`, or
`too large for this computer`) and recommended memory ([Working offline](offline.md)).

```bash
kalamu-cli offline
kalamu-cli offline download gemma-4-12b
kalamu-cli offline download whisper-large-v3-turbo
kalamu-cli offline remove whisper-large-v3-turbo
```

`offline download <MODEL>` downloads a model from the same pinned source as the app (Hugging Face
or GitHub), checks its size and SHA-256 before it is used, and shows its progress. If the model
exceeds this computer's memory (red estimate), it asks for confirmation first, or takes `--yes`.
<kbd>Ctrl</kbd>+<kbd>C</kbd> stops it; what came down is kept, and the next `offline download` goes
on from there. `offline remove <MODEL>` removes a downloaded model, and what an unfinished download
of it kept; it asks first, or takes `--yes`.

The quick decisions' model, Liquid AI's `d1-2b`, is not under a free licence. `offline` names its
licence, the *LFM Open License v1.0*, with its address, and says its limit in plain words (anyone
for non-commercial work; commercial use only under 10 million US dollars of annual revenue, a
registered non-profit's non-commercial or research use excepted), and `offline download d1-2b`
says it again before it starts; with `--json`, an `offline_licence` line carries the same.

## Spending (`spending`)

`spending` adds up what your work cost, as **Settings › Spending** does, by month, provider, model
and project, from the record Kalamu keeps on this computer of every paid call
([What you spent, month by month](costs.md#what-you-spent-month-by-month)).

```bash
kalamu-cli spending --year 2026
kalamu-cli spending export --year 2026
```

- `--year <YEAR>` keeps one year.
- `spending export [FILE]` is **Export as a spreadsheet…**: each line of that record as a workbook,
  with a CSV beside it. The workbook is `Kalamu spending.xlsx` in the current folder, or
  `Kalamu spending 2026.xlsx` with `--year 2026`, unless you name the file. A workbook already there
  is replaced only with `--replace`, and a file of yours beside it is never replaced: the CSV then
  takes the next free name.

## The data folder (`storage`, `copies`)

`storage` shows what **Settings › Storage** shows: the data folder, what each part of it takes and
what its disk has free ([What Kalamu keeps](data.md#what-kalamu-keeps-and-how-much-room-it-takes)).

```bash
kalamu-cli storage
kalamu-cli storage unused
kalamu-cli storage clear-unused --yes
kalamu-cli storage clear-listening
```

- `storage unused` counts the stored answers no job holds (those of deleted jobs, and those your
  projects asked for outside a job: syntheses, interview preparations, answers from the passages
  found), and the room they take; `storage clear-unused` removes them, as **Clear unused results**
  does, after asking (or with `--yes`). Asking for the same thing again would be paid for again.
- `storage clear-listening` removes the copies of recordings converted for listening, as **Clear
  the copies for listening** does; they are made again, for nothing, when one is played.

Moving the data folder stays in the app.

### Safety copies (`copies`)

`copies` lists the **Safety copies** of the job database, and the second place the newest also goes
to ([Safety copies of your work](data.md#safety-copies-of-your-work)).

```bash
kalamu-cli copies
kalamu-cli copies second-place E:/kalamu-copies --check
kalamu-cli copies second-place E:/kalamu-copies
kalamu-cli copies bring-in D:/rescued/jobs-daily-2026-12-01-093000.sqlite
```

- `copies second-place <FOLDER>` is **Also keep a copy in another folder…**: it checks the folder
  (refusing one inside the data folder, or one the system removes with the app), says who syncs it
  as its path tells, asks you (or takes `--yes`), then keeps the newest copy there from now on and
  sends it at once. Kalamu keeps its copy in a folder of its own inside it. `--check` only checks,
  writing nothing; `--none` gives the second place up (the copy there stays). While a project is
  kept on this computer, no copy leaves it: the command is refused.
- `copies bring-in <FILE>` is **Open a copy from another folder…**: the copy (a `jobs-….sqlite`
  file) is copied into the copies folder and checked first, and a file that is not a job database,
  was made by a newer Kalamu or is damaged is refused. Opening it in place of your job database is
  done in the app, which offers it and restarts on it.

## Diagnostics and version (`diagnostics`, `about`)

`diagnostics` lists what a diagnostics file would hold, and `diagnostics save [FILE]` writes it, as
**Save a diagnostics file…** does in **Settings › About**
([Reporting a problem](help.md#reporting-a-problem)).

```bash
kalamu-cli diagnostics
kalamu-cli diagnostics save
kalamu-cli about
```

The file is `kalamu-diagnostics.zip` in the current folder unless you name another, and one already
there is replaced only with `--replace`. It holds the app's recent logs, every line cut down the same
way as in the app, the versions and your settings. It never holds your documents, prompts, answers,
keys, user name, or your servers' names and addresses, and Kalamu sends nothing: attach the file to
your report yourself. It lacks what only the window knows (its webview, the offline engines it
found).

`about` shows this version, the data folder and the logs folder, and names a newer release when the
model list in use names one (run `models --refresh` first to have the newest list).
