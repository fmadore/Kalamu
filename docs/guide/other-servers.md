---
title: Ollama and other servers
lede: Your university may run AI models for its members, or a stronger computer in your office may run Ollama. Kalamu can use their models, once it has tried each one.
description: Use models from Ollama, LM Studio, vLLM or a university server in Kalamu, on this computer or through an SSH tunnel, and know where your files go.
---

[Français](fr/other-servers.md)

## When it is worth it

- **Your institution offers a service** of its own, usually reached at an address that "speaks
  like OpenAI's", and you are allowed, or asked, to send your material there rather than to a
  company.
- **Another computer in your office runs Ollama**, with more memory or a better graphics card
  than yours.
- **You want a larger model than the ones Kalamu runs itself** under
  [Offline models](offline.md), and your computer has the memory for it.

When not to bother: the [offline models](offline.md) already in Kalamu need no set-up at all,
and the four cloud providers read difficult scans and handwriting better than most models a
single machine can run. Try a few of your own pages before you move a whole collection.

Nothing about other servers shows in New job until you add one.

## Before you start

**A university's or computing centre's service** gives you its address, and usually a key. Ask
whoever runs it which models read images, then go to
[Add a server, step by step](#add-a-server-step-by-step).

### LM Studio

[LM Studio](https://lmstudio.ai) runs models on Windows, macOS and Linux with a graphical
interface. Turn on its local server (under the **Developer** tab): by default it answers on
`http://localhost:1234` and asks for no key. Load the model you want to use and set its context
length in LM Studio before pressing **Connect** in Kalamu — or leave just-in-time loading on so
LM Studio loads a model when the first trial request arrives.

Kalamu reads LM Studio's richer model list alongside the OpenAI-style one: it sees which models
are *loaded* or *not loaded*, which read images, and the context length set for each loaded
model, while embedding models appear under **Not offered for work** because Kalamu uses Ollama's
for the search by meaning. Models do not stay on a separate trial timeout: LM Studio applies its
own unloading setting.

### Unsloth Studio

[Unsloth Studio](https://unsloth.ai) starts an OpenAI-style server (`unsloth studio run`) on
`http://localhost:8888` by default. If authentication is enabled, copy the key it prints or shows
in its settings, tick **This server asks for a key** in Kalamu and paste the **Key**.

Kalamu sees which model is *loaded* and which are *not loaded*, reads the loaded model's context
length and whether it accepts images, and records the running context without guessing it from the
model's training maximum. Unloaded models will fail if *Switch model by request* is off in
Unsloth Studio: either tick the loaded model or enable request switching there. If you start
Unsloth Studio with `--secure` (a Cloudflare tunnel), enter its `https://` address rather than
`localhost`: Kalamu treats it as a server on the network and asks before sending files.

### `llama.cpp`'s server (`llama-server`)

`llama-server` answers on `http://localhost:8080` by default. For a vision model that reads
pages, start it with `--mmproj <mmproj-file>` alongside the model; if you protect it with
`--api-key`, tick **This server asks for a key** in Kalamu and paste the key.

Kalamu works with `llama-server` both in single-model mode and in router mode (`--models-preset`),
reading each model's context (when single-slot or reported directly) and whether it is *loaded* or
*not loaded* without asking the server to load idle models while connecting.

Other OpenAI-style servers such as vLLM, Jan, KoboldCpp or LocalAI work in the same way under
[Add a server, step by step](#add-a-server-step-by-step).

**Ollama** is free and runs on Windows 10 or 11, macOS 14 or later, and Linux. It is a program that
runs models on your own computer; Kalamu then talks to it. Install it (step 1), and Kalamu can
do the rest without a terminal: it finds Ollama, adds it, and asks it to download a model (see
[Add Ollama on this computer](#add-ollama-on-this-computer)). Steps 2 to 4 below are the same
by hand, for those who prefer a terminal or want a model Kalamu does not suggest.

### 1. Install Ollama

Download it from [ollama.com](https://ollama.com) and install it like any other program. It
then runs in the background, its icon in the notification area on Windows and in the menu bar
on a Mac; on Linux, Ollama's installer sets it up as a service that starts with the computer. If
you quit it, open it again from the Start menu or Applications before using it in Kalamu.

### 2. Choose a model for your computer

A model must fit in your computer's memory (RAM, or a Mac's unified memory) with room to
spare, or it runs very slowly or not at all. To read pages it must also read images: Ollama's
library marks such models *vision*. Find your memory under **Settings › System › About** on
Windows, **Apple menu › About This Mac** on a Mac, or **Settings › System › About** on Linux
(or `free -h` in a terminal), then pick:

| Your computer's memory | A model to start with | Download |
| --- | --- | --- |
| 8 GB | `gemma4:e2b` | about 4.6 GB |
| 16 GB | `gemma4:12b` | about 8 GB |
| 32 GB | `gemma4:26b` | about 18.7 GB |
| 64 GB or more | `qwen4:35b-a3b` | about 37 GB |

A larger model reads better and more slowly. A graphics card (NVIDIA or AMD) on Windows or Linux,
or any Mac with Apple Silicon, makes it much faster; without one, a page can take minutes. These names
were current in December 2026 and change often: if one is gone, look for a model marked
*vision* in [Ollama's model library](https://ollama.com/search?c=vision), of about the same
download size. A model that reads only text can still do analyses, corrections and
translations, but not read pages.

### 3. Download the model

Open a terminal: on Windows, **Terminal** from the Start menu; on a Mac, **Terminal** in
Applications › Utilities; on Linux, **Terminal** from your desktop's application menu. Type `ollama pull` and the model's name, then press <kbd>Enter</kbd>, for
instance:

```
ollama pull gemma4:12b
```

The download runs once, shows its progress and can take a while: the model is several GB. When
it ends, the model stays on your computer.

### 4. Check that it works

In the same terminal, type:

```
ollama list
```

It lists the models you downloaded. If it says instead that it could not connect to Ollama,
Ollama is not running: open it again (step 1) and retry. You can close the terminal now.

### Ollama on another computer on your network

Ollama answers only its own computer until its owner tells it otherwise. On the computer that
runs Ollama, set `OLLAMA_HOST` to `0.0.0.0:11434`, then quit Ollama and open it again:

- **Windows**: in the Start menu, search for *Edit environment variables for your account*. Under
  the user variables, choose **New…**, name it `OLLAMA_HOST` and give it the value
  `0.0.0.0:11434`.
- **Mac**: in Terminal, type:

  ```sh
  launchctl setenv OLLAMA_HOST "0.0.0.0:11434"
  ```

- **Linux**: open the settings of Ollama's service:

  ```sh
  sudo systemctl edit ollama.service
  ```

  Add these two lines and save:

  ```ini
  [Service]
  Environment="OLLAMA_HOST=0.0.0.0:11434"
  ```

  Then reload and restart Ollama:

  ```sh
  sudo systemctl daemon-reload
  sudo systemctl restart ollama
  ```

[Ollama's documentation](https://docs.ollama.com/faq#how-can-i-expose-ollama-on-my-network)
has the details. If that computer's firewall asks whether Ollama may accept connections, allow
it, on private networks only. In Kalamu, the address is then
`http://<that computer's name or address>:11434`.

### Ollama on another computer, through an SSH tunnel

If you can sign in to the other computer with SSH (a server at your institution, a computer
reached through a VPN), there is a safer way than opening Ollama to the network: leave Ollama
answering only its own computer, and carry its port to yours through SSH. In a terminal on your
computer:

```
ssh -L 11435:127.0.0.1:11434 <server>
```

While that connection stays open, `http://localhost:11435` on your computer reaches Ollama on
the server. To have it each time you connect, add these lines to `~/.ssh/config` (in your user
folder's `.ssh` folder on Windows) and connect with `ssh <server>`:

```
Host <server>
    LocalForward 11435 127.0.0.1:11434
```

Setting `OLLAMA_HOST` to `0.0.0.0` (above) opens Ollama to everyone on that network, with no
login: anyone who reaches the computer can use its models, or download new ones to its disk.
Through the tunnel, only someone who can sign in to the server reaches it, and what you send
travels encrypted. Kalamu never opens the tunnel itself and never runs anything on the server:
the connection is yours.

In Kalamu, choose **Add a server**, give the **Address** `http://localhost:11435`, and tick
**This address leads to another computer (for example an SSH tunnel)**, which shows only for an
address on this computer. Kalamu cannot tell a tunnel from Ollama on your own computer, and does
not guess from the port: untick, it says *on this computer*, as before. Ticked, Kalamu says the
server is *on another computer*, and:

- **it asks before sending** your files there (*Send your files to another server?*), as for any
  server on the network, and asks again whenever the box is ticked or unticked;
- **a project kept on this computer is not sent there**, for its jobs or for the search by
  meaning;
- **Download a model** stays offered: the server's Ollama downloads the model from ollama.com
  and keeps it on the server's own disk, where Kalamu cannot see how much room is left. If the
  server cannot reach ollama.com, Kalamu says so: *The server could not reach ollama.com: its
  name lookup failed. This is on the server's side.*;
- **its memory** is not known: Ollama does not say how much the server has. Give it under **The
  server's memory**, in GB (on a Mac, all of its memory; on a PC with a graphics card, the card's
  memory), and Kalamu marks which suggested models fit it; leave it empty and Kalamu recommends
  none.

## Add Ollama on this computer

![Settings › Ollama and other servers showing Ollama detected on this computer and a connected server on the network](images/en/other-servers.png)
*Settings › Ollama and other servers: add Ollama on this computer in one click, or connect a server on your network.*

Once Ollama is installed and running (step 1 above):

1. Open **Settings**, then **Ollama and other servers**. Kalamu asks Ollama's usual address on this
   computer, `http://localhost:11434`, once, and nothing else: it never searches your network
   or tries other addresses. If Ollama answers, Kalamu says *Ollama is running on this
   computer.* Press **Add it**: Kalamu fills the **Name** (*Ollama on this computer*, which you
   can change) and the **Address**, and connects. If Ollama does not answer, there is only a
   link, *Ollama on this computer: how to install it*, back to this page.
2. Kalamu says what it found, such as *Ollama 0.40.18, on this computer.*, and lists the
   **Models on this server**. Tick the ones to use.
3. No model yet, or not the one you want? Under **Download a model**, Kalamu suggests a few (see
   below). Press **Download** beside one; once Ollama has it, Kalamu ticks it and tries it at
   once.
4. Press **Try and add**. Kalamu tries each model, shows what it can do, and saves the server.
   Its models are now in **New job**.

If Ollama runs under another address, or Kalamu does not find it, choose **Add a server**
instead, give it a **Name** of your own (it is shown wherever a provider's name is) and the
**Address** `http://localhost:11434`, leave **This server asks for a key** unticked, and press
**Connect**: the steps are then the same.

The rest of this page explains each step, what the trial decides, and what to do when it does
not work.

### Download a model from Kalamu

**Download a model** shows only for Ollama at an address on this computer, never for a server on
the network; for a server [reached through an SSH tunnel](#ollama-on-another-computer-through-an-ssh-tunnel),
the model goes to the server's disk.
It lists the models Kalamu suggests, less those Ollama already has, each with what it is
suggested for, its download size and the memory of a computer it suits, said before anything
starts:

| Model | Suggested for | Download | For a computer with |
| --- | --- | --- | --- |
| `gemma4:e2b` | reading pages; analyses, corrections and translations | about 4.6 GB | 8 GB of memory or more |
| `gemma4:12b` | reading pages; analyses, corrections and translations | about 8 GB | 16 GB of memory or more |
| `gemma4:26b` | reading pages; analyses, corrections and translations | about 18.7 GB | 32 GB of memory or more |
| `qwen4:35b-a3b` | reading pages; analyses, corrections and translations | about 37 GB | 64 GB of memory or more |
| `mistral-5-nano:95b-a7b` | analyses, corrections and translations (text only, Ollama 0.40.25+; thinks before it answers, so it is slower) | about 53.0 GB (53.8 GB on Apple Silicon) | 96 GB of memory or more |
| `qwen3:4b` | analyses, corrections and translations (it thinks before it answers, so it is slower) | about 2.5 GB | 8 GB of memory or more |
| `embeddinggemma-2:270m` | the search by meaning | about 304 MB | 8 GB of memory or more |
| `nemotron-3.5-decision:8b` | quick decisions (text only, Ollama 0.35.0+) | about 8.9 GB (7.2 GB on Apple Silicon) | 16 GB of memory or more |

The memory is a suggestion, as in step 2, not a measurement: Kalamu's own tests have not yet
timed a Gemma 4 or Qwen 4 model reading pages. `embeddinggemma-2:270m` is EmbeddingGemma 2, the
model Kalamu also runs [offline](offline.md) for the search by meaning, as Ollama serves it. It is
small enough to run on the processor alone, without a graphics card, though preparing a large
project for the search by meaning is then slower. Earlier versions of Kalamu suggested the first
EmbeddingGemma (`embeddinggemma:latest`): a project already prepared with it keeps it, since
vectors made by two models cannot be compared; only what is suggested for new downloads changed.
`nemotron-3.5-decision:8b` is NVIDIA's 8B text-only decision model (OpenMDW-1.1), answering closed
questions over `/v1/systemone` on Ollama 0.35.0 and later (it does not read pictures, PDF pages or
audio). `mistral-5-nano:95b-a7b` is Mistral's 95B-A7B preview reasoning model (Mistral 5 Ecosystem
Open-Weight License, text-only on Ollama 0.40.25+, with reasoning levels *low*, *high* and *max*). Kalamu does not know how much memory your computer has: find it
under **Settings › System › About** on Windows, **Apple menu › About This Mac** on a Mac, or
**Settings › System › About** on Linux (or `free -h` in a terminal; step 2 above), and choose a model that leaves room to spare. For a model not on the list, use
the terminal (step 3 above).

- **Who downloads it.** Ollama does, from ollama.com, as `ollama pull` would; Kalamu only asks
  Ollama on this computer for the model by its name and shows the progress. The model is
  Ollama's, kept where Ollama keeps its models.
- **Room on the disk.** Before asking, Kalamu checks that the disk where Ollama keeps its
  models has room for the model and a quarter of a gigabyte more: by default the `.ollama\models`
  folder in your user folder on Windows, `~/.ollama/models` on a Mac or Linux, or the folder
  `OLLAMA_MODELS` names if Kalamu can see it. If Ollama was told to keep its models elsewhere,
  Kalamu cannot know: Ollama then stops with its own message when the disk is full.
- **Stop.** **Stop** ends the download. Ollama keeps what came down: **Download** again goes on
  from where it stopped, as Ollama's documentation says.
- **One at a time.** The other **Download** buttons wait until the first download has ended
  or been stopped.
- **Removing a model** is not done from Kalamu: in a terminal, `ollama rm` and the model's name.

From a terminal, `kalamu-cli ollama` and `ollama pull` do the same: see [Ollama on this
computer](command-line-settings.md#ollama-on-this-computer-ollama).

## Add a server, step by step

### 1. Name and address

In **Settings › Ollama and other servers**, choose **Add a server**. The **Name** is yours to
choose. The **Address** is where the server answers: Ollama on this computer answers at
`http://localhost:11434`. Tick **This server asks for a key** only if it does, and paste the
**Key**. Press **Connect**. With the box ticked and the key left empty, nothing is sent: the field
asks for the key. When you change a server saved with a key, an empty **Key** keeps the saved one,
as long as the address stays the same.

Some servers start only when they are asked, such as one that an online service puts to sleep while
nobody uses it. Kalamu waits for such a server for up to three minutes, and says so; **Stop** ends
the wait.

### 2. What Kalamu found

Kalamu asks the server what it is and which models it has; there is no kind of server to
choose. It says so in one line, such as *Ollama 0.40.18, on the network at 192.168.1.20.* or
*An OpenAI-style server, on this computer.* For an address that starts with `http://` on the
network, it warns that your files travel unencrypted (see
[What is sent, and where](#what-is-sent-and-where)).

Under **Models on this server**, each model shows what the server says of it: whether it is
*loaded* or *not loaded* when the server reports it, its size on disk,
its size in parameters and how its weights are stored, as the server gives them (*loaded · 3.4 GB · 3.9B
parameters · Q4_K_M*), then *reads images, the server says*, or *does not read images, the
server says* (or *the server does not say whether it reads images*). Tick the models to use, or
**Select all the models** to tick every one that can be ticked (again to untick them all). A model that *Runs at ollama.com, not on this server, so
it cannot be added.* cannot be ticked: Ollama would pass your pages on to a company's servers,
unseen behind an address on your own computer.

Models that the server says write no answer are listed apart, under **Not offered for work**,
with what each is, such as, on Ollama, *A speech model: it hears recordings and writes no answer.*
or, on an OpenAI-style server, *An embedding model: it turns texts into numbers for searching.*
They can neither read a page nor fill a form, so they have no box to tick and are never tried.

On an OpenAI-style server (`speaches`, `faster-whisper-server`, `whisper.cpp`'s server, vLLM, or a
university gateway that serves `/v1/audio/transcriptions`), speech models are not set apart: they
can be ticked and tried for audio transcription (below). On Ollama, an embedding model (`embeddinggemma-2:270m` or `nomic-embed-text`, for instance) is not set
apart: it can be ticked, for the [search by meaning](#for-the-search-by-meaning) alone. Beside
its name, Kalamu says what the server says of it: *An embedding model: it turns texts into 768
numbers, the server says. Tried for the search by meaning only.*

### 3. More choices, if you need them

You do not need to change any of this to start: Kalamu fills in every value. Each model has its own
**More choices**:

- **Reads up to**: how many tokens (pieces of words) the model reads at once, its answer
  included. Kalamu starts from what the server already runs the model with, where Ollama,
  `llama-server`, LM Studio (for a loaded model) or Unsloth Studio says;
  otherwise from what the model was trained for, up to 16,384. Under the field, *Trained to read
  up to* … *tokens.* says the most it was made for. More lets it read longer pages and texts,
  but takes more of the server's memory: a page is about 1,500 tokens, so 4,096 is enough to
  read pages one at a time, and long texts need more.
- **Longest answer**: the most tokens it may write in one answer, 4,096 to start with (a
  quarter of **Reads up to** if that is less). It must be more than 0, and
  **Reads up to** must be larger than it, since the answer is part of what the model reads.
  Kalamu checks as you type and says what is wrong right under the two fields: *This model must
  read more tokens than its longest answer: raise “Reads up to”, or lower “Longest answer”.* or
  *“Longest answer” must be more than 0 tokens.* Until it is put right, **Try and add** (**Try and save** for a
  server already added, or **Save**) saves nothing: it opens that model's **More choices** and puts you in the field to
  change.
- **Largest side of a picture**: in pixels, from 512 to 7,680, 2,048 to start with. Each page
  is made smaller to fit before it is sent, in its own format: a page drawn at 300 dpi is about
  2,500 by 3,500 pixels, and a smaller picture takes less of the server's memory and time, but
  very small writing may be lost; raise it for such pages. A value outside the bounds is said
  under the field, *From 512 to 7,680 pixels.*, and nothing is saved until it is put right.
  Each result's `provenance.json` records the side as `image_max_side`. A model added before
  this setting takes 2,048.
- **Price per million tokens read** and **Price per million tokens written**: in US dollars,
  if your institution charges. Left empty, a job's cost reads as *nothing to pay, on this
  computer* for a server on this computer, and as *not priced* for one on the network, which may
  cost something. A price typed is always used, on this computer too: with one of the two
  alone, the other counts as nothing.

An embedding model's **More choices** hold **Reads up to** alone, in tokens: *the longest
passage it is sent at once. Kalamu cuts the text to fit, counting two tokens a character.*

Below the models, **More choices for this server** holds **Requests at the same time**, from 1
to 8, one by default. More is faster only if the server answers several at once.

Press **Try and add**.

From a terminal, `kalamu-cli servers add` finds a server, tries its models in the same trial and
saves it: see [Your own servers](command-line-settings.md#your-own-servers-servers).

## The trial, and what it decides

Before a model is offered anywhere, Kalamu tries it with a few small requests of its own: a
one-line question; a small picture, bundled with Kalamu, that holds a number; and a short form
of two fields to fill about one sentence. A model that looks at the picture but does not fill the
form just as asked may be made for pages alone, so Kalamu also shows it a small page, bundled too.
**None of your files is sent.**

Each model then shows two lines, each **Yes** or **No**, and one more between them when it earns it:

| Line | Yes means |
| --- | --- |
| **Reads pages** | it read the number in the picture: offered for text extraction. |
| **Says where its text sits** | it read the small page block by block, each in its place: its pages can also be saved as ALTO XML, PAGE XML and a searchable PDF ([Soma on a server of your own](#soma-on-a-server-of-your-own)). |
| **Fills an analysis's form** | it filled the form correctly: offered for analyses, corrections and translations. |

With both, it is offered for tables of contents too. A model that did neither is not added.

Some models are made only to read pages, and answer nothing to an ordinary question. When the
server says such a model reads images, Kalamu shows it the picture and the page even though it said
nothing to the question: if it reads either, it is offered for text extraction only, and the form,
being text, is not tried.

The trial asks with a small context, 4,096 tokens, whatever **Reads up to** is, so that a
model your machine can run is not refused for want of the memory a larger context takes.
Your work then uses **Reads up to**: if the machine cannot hold that much, the first page says
so, and a smaller **Reads up to** is the remedy.

Some models think before they answer. The trial keeps what Ollama says each one takes, and New
job then offers its levels under **Thinking**, as it does for the companies' models (see
[Thinking](#thinking) below). A model that does not think is sent nothing about it. What was
sent is in each result's `provenance.json`.

You cannot overrule the trial, and that protects you: a model that cannot see a picture would
otherwise answer every page of a forty-page scan with an invented or empty reading, and look
just as confident doing it.

- The first trial can take **a few minutes** while the server loads the model; **Stop** ends it,
  and the model is not added.
- Updated a model on the server? **Try again**, beside it in **Your servers**, repeats its trial.
  Kalamu also notices by itself when the model under a name is no longer the one it tried
  (after `ollama pull` brought a newer version, or another model was copied under that name):
  each time **Your servers** opens, it asks the servers on this computer or its network what they
  hold, and says under such a model *Changed on the server since it was tried on* (the day)*: the
  model under this name is not the one tried. Choose “Try again” before using it.* Its result then
  begins *The model under this name had changed on the server since its last trial: this trial is of
  the model there now.* A server that does not answer at that moment shows nothing new. With Ollama
  this works for every model; a server that does not say which version of a model it holds is never
  said to have changed, and is not asked.
- **A server on the internet is not asked this**, since it may start only when it is asked something,
  and cost money while it runs. **Try again** checks its models, and a job says so before it uses one
  that changed (see [A model changed on the server](#a-model-changed-on-the-server) below).
- A model **Try again** finds doing neither is taken off the list, and Kalamu says so under the
  server: *gemma3:12b was taken off this server’s list after trying it again. What the trial
  found:*, then the trial's lines and why.
- Under the lines, the trial says why a model was not found to do something, in sentences
  such as *Its server says this model reads no pictures.* or *It did not fill the form right; it
  answered:* followed by its answer.
- **A speech model on an OpenAI-style server** is tried with a half-second generated audio clip
  sent to `/audio/transcriptions` once the text question is refused by the speech server. If the
  server returns JSON with a `text` field, its one line reads **Transcribes recordings** **Yes**,
  *offered for audio transcription*.
- **An embedding model** is tried with one short sentence instead, which it must turn into as
  many numbers as the server said, none of them missing and not all zero. Its one line reads
  **For the search by meaning** **Yes**, *turned the trial's text into 768 numbers: offered for
  the search by meaning, the documents' neighbours and their map, and for nothing else*. A
  server whose only models embed can be saved.
- **A decision model** (one that `llama-server` 1.2.0 or later, or Ollama 0.35.0 or later, lists
  as such) is also asked a quick decision's questions about a short invented letter, whose
  answers Kalamu knows, and, when its server says it reads pictures, about the trial's picture.
  None of your files is sent. Its line reads **Answers quick decisions** **Yes**, *offered for
  quick decisions on texts*, or *offered for quick decisions on texts, pictures and PDF pages*.
  The server's word that a model decides only chooses which models get this trial: the answers
  alone decide. A server added before this trial existed is offered nothing for quick decisions
  until you choose **Try again** beside its decision model. See
  [Quick decision](quick-decision.md#on-a-server-of-your-own).
- **"No" for Reads pages** usually means a model that reads only text; choose one that reads
  images. **"No" for the form** usually means a model too small to keep to a form; choose a
  larger one.

## Use it

In **New job**, the server's models sit under their own heading, **Other servers**, each named
with the name you gave the server, and only for the tasks its trial showed. They read one page
at a time. The cheaper mode does not apply to them. Speech models on an OpenAI-style server that
passed their audio trial are offered under **Audio transcription** (supporting language hints,
*Names and words to spell*, segment timestamps, and speaker labels whenever the server includes
`speaker` or `speaker_id` in its `verbose_json` segments, such as a university WhisperX or
`speaches` gateway);
Ollama has no transcription endpoint, so for local transcription without a server use Whisper,
Cohere Transcribe 2, GigaAM or Omnilingual ASR under [Offline models](offline.md). A decision model that passed its trial
is offered under **Quick decision**, beside Google's
([Quick decision](quick-decision.md#on-a-server-of-your-own)).

### Soma on a server of your own

[Soma-1X Lite](offline.md), trained for ten languages of Africa, gives the place of each block of text
on the page. Kalamu runs it on your computer by itself; where yours is too slow for it, run it on a
rented machine or your university's, and add that server like any other. The trial knows Soma by what
it does, not by its name: **Says where its text sits** shows **Yes**. A model trained from Soma to
answer the same way is treated the same.

- Kalamu asks it for each page in the words Soma was trained with. In New job it *takes no prompt*,
  and it is offered for text extraction only.
- **ALTO XML**, **PAGE XML** and **Searchable PDF** can be ticked, as for the Soma that Kalamu
  downloads. The blocks are placed; the lines and words inside them are estimated.
- For full pages of small print, such as a dictionary's, set **Reads up to** to 12,288 tokens or
  more, **Longest answer** to 6,144 and **Largest side of a picture** to 1,792: what Kalamu uses for
  the Soma it downloads.
- A server added before version 2.3.0 has to try its model again: choose **Try again** beside it.
  Jobs already finished keep their text without its place. A new job reads the pages again.

### For the search by meaning

An embedding model that passed its trial is offered in the project's **Search** › **Meaning**,
among the [search by meaning](search.md#search-by-meaning-and-the-map)'s models, under its
name on the server; Kalamu's own and the companies' are still there. Beside it, Kalamu says
where the text goes: *On this computer, through* (the server)*: nothing leaves it*, or *Sent to*
(the server)*, a server at* (its host).

- **On this computer**, nothing is asked and nothing is paid, and the model is offered for a
  project kept on this computer.
- **On the network**, Kalamu asks first, for each project, naming the server and its host
  (*Send this project's text to* … *at* …*?*), then **Agree to send it**. It asks again if the
  server's address changes, or after the server is removed and added again. A project kept on
  this computer is not offered it. The cost reads *The price of this model is not known.*
- Kalamu sends a few passages at a time. A passage longer than **Reads up to** is refused, never
  cut: the preparation stops with *A passage is longer than* (the model) *reads on* (the
  server)*: nothing of it was embedded.* Raise **Reads up to**, or choose another model.
- **A model pulled again** under the same name (after `ollama pull`) is another model: its
  numbers cannot be compared with the old. Kalamu asks the server before each preparation and
  each question; a question then says *The model changed on its server since this project's
  text was prepared…*, and preparing again makes new numbers beside the old, which are kept
  until you remove them.
- **A model unticked, or its server removed**, leaves the project's numbers, map and
  neighbours as they were; the search says *The model chosen for this project is no longer
  offered.* and asks you to choose another. While a preparation runs on a server, its address
  cannot be changed, nor the model unticked, nor the server removed.

### Thinking

A model that thinks before it answers, on Ollama, has a **Thinking** choice in New job, as the
companies' models do. Its levels are those Ollama says the model takes:

- a model that can think or not: **None** and **High**. **High** turns its thinking on; Ollama
  has no finer level for it.
- a model that names its levels: those levels, with **None** where it can stop.
- a model that cannot stop thinking (`qwen3:4b`, for one): only what it takes, so New job offers
  no **None**.

Each starts at its lowest level, for pages as for analyses: thinking off where the model can
stop, which is faster. Raise it for an analysis or a table of contents if the answers are poor;
no run has yet shown which level suits these models best. When an analysis comes back with every
field empty, Kalamu asks again with more thinking, as it does for every model. What the model
thinks is never part of the answer; it takes time and tokens all the same, which count in how
long the page took and in the tokens written. Each result's `provenance.json` records the
`think` sent.

A model added before 10 December 2026 has no levels until you choose **Try again** beside it in
**Your servers**; meanwhile it is sent what it was sent before. A server that speaks like
OpenAI's is not asked to think or not: such servers do not agree on how it is asked.

### While a page is read

Without a graphics card, Ollama can take many minutes over a page. Kalamu waits for as long as
Ollama keeps writing its answer, and gives up on a page only after ten minutes without a word
from it; the page is then tried again. **Pause** on the job lets Ollama finish the page it is
reading, and keeps it: the job says *Pausing* meanwhile. **Stop now** (the same button, pressed
again) or **Cancel** stops Ollama's work at once, rather than leaving your computer busy with a
page no one will read; when you **Resume**, that page is read again from its start. A server
that speaks like OpenAI's is waited for up to 15 minutes a page, and even a stop takes effect
once the page it is reading is answered.

Kalamu reaches Ollama on this computer directly, even when your computer's network settings name
a proxy, as some universities' do; a server on the network is reached through it.

Some models repeat, at the start or the end of a page's text, the tag their picture was handed
to them under, such as `<start_of_image>`. Kalamu leaves it out there. The same tag inside the
text is kept, since it may be the page's own words.

### An answer that repeats itself

On a page it cannot make out, a model sometimes writes a few words, then the same short stretch
again and again until its longest answer: minutes of your computer's work for nothing. With
Ollama, Kalamu watches the answer as it comes, and stops it once the same stretch has ended it a
hundred times in a row over some 4,000 characters, far more than any page repeats (a column of
ditto marks, empty rows, dotted leaders, ruled lines all stay well short). Ollama stops at once.
The page fails, and nothing of the answer is kept; its message, shown with the file on the
job's page, begins *The model wrote the same words over and over*. Try another model on it, or turn
or crop the page first so that it is easier to read, then press **Retry failed pages**. Kalamu
does not try such a page again by itself. A server that speaks like OpenAI's is not watched yet:
there, such an answer runs to its end and is marked cut off.

### How fast, and why

A model is quickest when all of it fits in the graphics card's memory. After a model's trial,
and on a job's page once its first page has been read, Kalamu asks Ollama where the model is
and says it in one sentence, with how much it reads and when Ollama will unload it:

- *… is wholly in the graphics memory*: the fastest way this server can run it.
- *Only 62% of … fits in the graphics memory; the rest runs on the processor, which slows every
  page.* Choose a smaller model, or lower its **Reads up to** in **More choices**: a smaller
  context takes less memory, and the model may then fit.
- *… runs on the processor, with no graphics memory*: what a computer without a graphics card
  does, as many laptops and Windows ARM64 PCs are. Nothing is wrong; pages take longer,
  and a smaller model reads faster.

Once a model has read pages on a server, **New job** says under its line in the estimate
*about N s a page on this server*, from the last pages it read for the same kind of work, and
apart the seconds Ollama took to load the model for the first one. It is a measure of what
happened, not a promise: a page with more text takes longer.

On a server on this computer, Kalamu asks Ollama to keep the model loaded for fifteen minutes
after each page, so a pause in a job does not make it load the model again; a server on the
network, or one said to lead to another computer, keeps its own setting, since others may share
it. Kalamu never unloads a model: Ollama
does when that time runs out. A job that compares two models on one server reads every page
with the first, then every page with the second, rather than changing model at every page,
which would make Ollama load each again and again.

## What is sent, and where

- **On this computer** (`localhost`), nothing leaves it, and Kalamu asks nothing, unless you
  ticked **This address leads to another computer (for example an SSH tunnel)**: the server is
  then on the network, as below.
- **For the search by meaning**, a project's corrected text and each question go to the server
  only once you choose one of its embedding models for that project, and, on the network,
  agree for that project ([above](#for-the-search-by-meaning)).
- **On the network**, your files go to a machine someone runs, under that person's or
  institution's rules, not to a company under your account. Before the first job, Kalamu asks
  once, naming the server and its host (*Send your files to another server?*), and asks again
  if the address changes, before a job made earlier is resumed there.
- **An address that starts with `http://`** sends your files, and the key if there is one,
  unencrypted over the network. That is usual inside an institution's network, and a reason
  not to use such an address across the internet; ask whoever runs the server for an
  `https://` address.
- **Kalamu knows only the address.** What the program there keeps, and who can read it, is up
  to whoever runs it: ask them.
- **The key** is kept in Windows Credential Manager, the macOS Keychain or your Linux desktop's
  keyring, and sent only to
  that server. Change the server's address and the saved key is not sent to the new one:
  Settings says *The saved key was given for the address as it was: type it again for this
  address.* If the keychain is locked, the new address may be saved without its key.
  Check the saved address before entering the key again.

An export's `provenance.json` names the server and its address. The
[privacy policy](../privacy.md) says the same in full.

At the start of each job, and each time it is resumed or its failed pages retried, Kalamu asks
the server which model it holds under the name (on Ollama, its version and its list of models,
and the model's settings), to record it with each page (see
[The exact model, page by page](#the-exact-model-page-by-page)). Before the job starts, the
interface asks an Ollama server what it holds, to say whether a model changed. On Ollama,
Kalamu also asks which models it holds in memory after a trial and once in each job (see
[How fast, and why](#how-fast-and-why)). None of your files is in these requests.

## What it costs

Nothing, unless your institution charges. Without prices under **More choices**:

- **a server on this computer** costs nothing. New job's **Estimated cost** says *nothing to pay,
  on this computer*, as it does for Kalamu's own engines, and the job's cost reads $0.000.
- **a server on the network** may charge, and Kalamu cannot know: the cost reads *not priced*.

Type a price under **More choices** and it is used instead, on this computer too, for instance
to count a shared machine's cost. In Settings › **Spending**, calls with nothing to pay are
counted under **On this computer, nothing to pay**, those not priced under **Not priced**; neither is added to
what was spent, so neither reaches a spending ceiling. The column is read from where the server
is now: a server removed, or moved to another computer, counts its earlier calls as *not
priced*.

## Never a reading in part

A page or text longer than the model reads on that server is refused, never cut short in
silence. The page fails with a message that begins *The page or text is longer than* the model
*reads on* the server. Two remedies: raise **Reads up to** for that model, if the machine has
the memory; or choose a model that reads more.

New job usually says so before you start. A text too long for the model chosen turns
**Start** off, with a sentence such as *daily-nebraskan-1911.txt is too long for gemma3:270m:
about 2,000 words, where it reads about 130 at once.* For a model of your own server it goes
on: *To let gemma3:270m read more, raise its “Reads up to” in Settings › Ollama and other servers:
Edit “Ollama on this PC”, Connect, then More choices.* The analysis of an interview and *Which of
these speak of my question?* say the same of a model of your server.

### A page cut off, read again with a longer answer

A page whose answer reached **Longest answer** before its end is kept, marked *Cut off*. To read
it whole, raise that model's **Longest answer** in Settings › Ollama and other servers and start a
new job on the page: an answer cut off at a smaller limit is not taken from the cache, the page is
sent again, and New job's estimate counts it. The new answer is kept beside the first, which the
earlier job keeps. A page that was answered whole is still taken from the cache, as is any page when
only **Reads up to** changed: a text too long is refused, never cut, so that limit changes no answer
given. The same holds for the companies' models when Kalamu's model list raises a limit.

With Ollama, Kalamu tells the server to refuse rather than cut. `llama-server`, LM Studio and
Unsloth Studio refuse requests longer than their loaded context with an error as well. For any
other OpenAI-style server that cannot be told to refuse, Kalamu compares the number of tokens the
server says it read with the text sent, and refuses an answer that read only part of it. A server
that does not say how much it read is trusted on its word.

## A model changed on the server

A name on a server can come to hold another model: `ollama pull` brings a newer version, or
another model is copied under the name. Kalamu treats it as another model.

- **Before a job starts**, is resumed or its failed pages retried, Kalamu asks each server the
  job uses what it holds now. If a model is no longer the one tried, it says so: *“gemma3:12b”
  on “Lab Ollama” changed on the server since its trial: the model under this name is not the
  one tried, and may not read pages or fill forms as the trial found. Try it again in Settings ›
  Ollama and other servers first, or start anyway.* **Try again first** opens Settings › **Ollama
  and other servers**, where **Try again** is beside the model; **Start anyway** goes on. The job is
  never refused for it, and a server that does not answer at that moment is not asked about.
- **Pages already read by the earlier model are read again**, not taken from the cache: the new
  answers are kept beside the first, which the earlier jobs keep, and a job on the earlier model
  again is served its own answers. A page read before 10 December 2026 records no model, and is
  still taken from the cache.
- **Above a job whose pages failed**, when the model changed since its trial on a server on this
  computer or its network, the job's page says that this may be why (*… changed on the server since
  its trial: the model under this name is not the one tried, which may be why pages failed.*), with
  **Open Ollama and other servers**.
  Kalamu does not diagnose the server's own failures: the server's log says what happened there.

## The exact model, page by page

A document's `provenance.json` lists under `read_on`, page by page, the server as it stood when
the page was read (its name and address) and the model that read it, as the server described it at the start
of that job's run: on Ollama, its `digest` (which changes when the model does), quantisation,
size in parameters, Ollama's version, and the temperature the model's own settings give, where
they give one. A server that speaks like OpenAI's is described by what its list of models says
of the model, and no more. `server`, at the top of the file, is the server as it is when the
file is written: a server renamed between two runs of a job shows both.

Kalamu sends no temperature unless a set-up gives one, and none does yet: the server's own
default for the model applies, and each page's record says so. No seed is sent either, and the
record says why: a fixed seed gives the same answer again on one machine, not on another.

## Change or remove a server

In **Your servers**, **Edit** opens the same three steps; a model already tried at the same
address keeps its trial, unless the server now holds another model under its name: that one
says *Changed on the server since its trial on* (the day)*, so “Try and save” tries it again.* The
form's last button says **Try and save** there, as the server is already added. **Remove** asks first, and says what goes with it: its jobs and
results stay, but a job paused or interrupted on it cannot be finished, and saved pipelines and
workflows that use it will fail. A server added again is a new server, whose models are chosen
again. A server's address cannot be changed, nor the server removed, while a job is running on
it: pause the job, or let it finish. After an address has changed, **Resume** on a job made
before asks again whether your files may go there.

## When it does not work

| Kalamu says | What to check |
| --- | --- |
| *Nothing answers at* … | The address, and that Ollama (or the server's program) is running on that computer: `ollama list` in a terminal says so. For another computer, that its owner set `OLLAMA_HOST` and allowed Ollama through the firewall. Both are in [Before you start](#before-you-start). |
| *The server at* … *is there, but not ready* | It is starting, or has too much to do: try again in a few minutes. |
| *Something answers at* …*, but it is not a server Kalamu knows* | The address: check it with whoever runs the server. |
| *The server at* … *asks for a key.* | Tick **This server asks for a key** and paste it. |
| *The server at* … *refused the key.* | The key, with whoever runs the server. |
| *Type the key this server asks for, or untick “This server asks for a key”.* | Paste the **Key**, or untick the box if the server asks for none. |
| *The page or text is longer than* … | Raise **Reads up to**, or choose a model that reads more (above). |
| … *is no longer on* … | The model was removed or renamed on the server: connect again with **Edit** and tick its new name. |

Anything else: [When something goes wrong](help.md).

## Still new

Other servers are new in Kalamu. They have been tried by hand against Ollama (0.40.21),
`llama-server` (`b13171`), LM Studio (`0.4.30+2`) and Unsloth Studio (`0.1.934-beta`) on
Windows 11 ARM64, as well as against recorded answers, not yet against every OpenAI-style server.
If something does not work as this page says, please [tell us](help.md#questions).
