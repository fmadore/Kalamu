---
title: Privacy policy
lede: What the app sends, to whom, and what it keeps on your computer.
description: What Kalamu sends, to whom and when, and what it keeps on your computer. It has no account, no server of its own, no telemetry and no advertising.
---

**Effective date:** 30 December 2026. For earlier versions and what changed in each, see
[Changes to this policy](#changes-to-this-policy) below.

## What this app is

Kalamu is a desktop application for Windows, macOS and Linux built for researchers. It extracts text from
scanned or handwritten documents, corrects existing text, builds detailed tables of contents for
long documents, reads the works a publication cites, transcribes audio and video, and analyses texts,
using whichever mode you choose for each job:

- **Cloud AI providers** configured with your own API key: Google Gemini, OpenAI, Anthropic
  Claude, or Mistral;
- **A server of your own** that you add in Settings by its address: Ollama, or a server that
  speaks like OpenAI's (a university's or computing centre's service, `llama-server`, LM Studio,
  Unsloth Studio, vLLM, OpenRouter), on your computer or elsewhere on a network; or
- **Offline on your computer**: Whisper, Cohere Transcribe 2, GigaAM Multilingual and Omnilingual ASR for transcription (with optional
  local speaker labelling via `pyannote-segmentation-3.0` and `WeSpeaker ResNet34-LM`), Tesseract
  and small OCR vision models
  (LightOnOCR-3 1B and 4B, GLM-OCR, Soma-1X Lite, Historic German Handwriting 1B, Nuqta OCR 0.8B, Urdu
  Nastaliq OCR 2B) for reading page images, language models (Gemma 4 E4B,
  E2B, 12B, 26B A4B, 31B, Sunflower 9B, AfriqueQwen 8B, Qwen 4 35B A3B, and Mistral 5 Nano) for analyses, tables of
  contents, corrections and translations, decision models (d1-2B, d1-Omni-2B, and Nemotron 3.5 Decision 8B) for quick
  decisions, and EmbeddingGemma 2 for search by meaning.

The developer operates no server for Kalamu and receives no data from it. A server of your own
is not the developer's: it is run by you, your institution, or whoever runs the address you
give.

## Files you choose

Kalamu reads only the files and folders you add to a job or a project, any bibliography file (BibTeX, RIS
or CSL JSON) you pick with *Fill descriptions from Zotero* (read locally only; Zotero is never
contacted; each matched reference is kept whole with its document, without the paths in the file), and the YouTube links you paste.

**A project's folders.** When you open a project, or choose *Add what is new…*, Kalamu looks again, on your
computer, in the folders you added to it and in those it was given two files or more from, to say which files
are new there. It lists their names, sizes and dates, and reads a file only to tell whether the project holds
it already, or whether Kalamu wrote it. It sends nothing, adds nothing by itself, and stops when you leave
the project's page. *Stop looking here* ends it for a folder.

**Transcripts you import.** With *Import a transcript…*, Kalamu reads the subtitle files you choose (SRT,
WebVTT) and looks in the same folder for a recording of the same name. No model reads them and nothing is
sent. A recording you pair with one stays where it is: Kalamu reads its length, plays it in the review, and
never sends it, whatever you do later with the transcript.

**First-use confirmation for cloud providers.** Before sending your first job, workflow run, or
dictionary merge request to any cloud provider, Kalamu asks once for confirmation. The prompt
names the provider, explains what will be sent (pages, recordings, or text, including any
personal information they contain), notes that requests run under your own account and the
provider's terms, and links to this policy. Nothing is sent to a provider until you confirm;
your choice is saved in your settings. A server of your own at an address elsewhere on a network
is asked about the same way: the prompt names the server by the name you gave it and its host,
and says that the files go to a machine someone runs, under that person's rules rather than a
company's terms under your account. Changing that server's address, or removing the server,
withdraws your confirmation, so Kalamu asks again before sending to the new address, a job
made before the change included when it is resumed or retried; while a job that uses the server
is running, its address cannot be changed and the server cannot be removed. Offline
engines, and a server of your own at an address of this computer (`localhost`, `127.0.0.1` to
`127.255.255.255`, or `::1`), never ask because nothing leaves the computer, unless you tick
*This address leads to another computer (for example an SSH tunnel)* for that server: Kalamu
cannot see where a tunnel leads, so such a server counts as one on a network, its confirmation is
asked as above, and asked again whenever the box is ticked or unticked.

**A project kept on this computer.** When you choose *Keep on this computer* for a project,
Kalamu sends none of its documents, nor any text read from them (including pseudonymised copies),
to a cloud provider or to a server of your own on a network, whether or not you confirmed that
provider before: it refuses every such job, workflow, dictionary proposal, passage or region asked
again, cross-interview synthesis, next-interview preparation brief, and search by meaning, and
offers only the engines on this computer. A server at an address of this computer that you said
leads to another computer counts as on a network here too. It recognises the project's documents by their links to
the project and by their files' content, whichever project asks: a document that is also in another
of your projects is not sent from there either, nor what was read from it, in a synthesis, a brief,
an answer from the passages found, a dictionary proposal or a search by meaning. A job that is sending its documents when you keep it, or a
preparation of its search by meaning, stops: what had already gone is not recalled
from the provider, and its answers are kept. Keeping or lifting it sends nothing. The setting and the day it was set are
kept in the job database, written into each result's `provenance.json`, and carried in a project
saved to a file.

**With a cloud provider**, each page, audio segment, or text passage is sent directly from your
computer to that provider together with the task instructions (the prompt and, for analyses,
your field definitions), processed under your own account and the provider's terms. Before
sending, Kalamu may convert an input into a format the provider accepts (for example, splitting a
PDF into pages or cutting a recording into segments) without modifying your original files. Each
piece goes with a name made from your file's name (for example `interview-03.mp3` or
`letters-p12.png`), which a provider needs to tell an uploaded file's format and which a model
reads as the document's name; choose file names you are content to send. For text correction or translation, Kalamu normally sends only the extracted text (from a PDF text layer, text file, or frozen snapshot) rather than the original file. When you tick *Send each page’s image alongside its text* in *Correct existing text* (or run the *Read and correct, keeping positions* workflow), Kalamu also sends each page’s rendered image alongside its text so a vision model can check misread words against the scan; this is disclosed above **Start** and in the workflow run summary, and the cost estimate includes the image tokens. For a detailed table of contents, each page goes to
the page-reading provider, and the resulting page entries go as text to the merging provider
(which may be a different provider). For a YouTube link, Gemini fetches the public video
directly from YouTube; Kalamu does not download it. The *Names and words to spell* you write
for a transcription (or add from a project's dictionary) go to the model with each segment when
it takes them: to Whisper on your computer, with Gemini Transcribe 1 to Google as custom
vocabulary (up to 1,000 terms), with GPT Transcribe to OpenAI, as keywords sent
with the recording, and with Voxtral to Mistral, as context sent with the recording (up to about
6,000 characters); they are not sent to a model that does not use them. When you give a
translation a *Glossary* (typed, or added from a project's dictionary), each page goes to the
model with the terms of it found on that page and the translations you wrote for them, and no
other; what was sent with each page is kept with its result and written into `provenance.json`,
with the whole glossary. Gemini Transcribe 1 is sent a recording about 12 minutes at a time. An
audio segment longer than 15 minutes or larger than 15 MB, which is rare, is uploaded through the
Gemini API Files service rather than sent inline, so that the request does not time out; Kalamu
deletes the uploaded file immediately after the transcription answer returns (and Google expires any
file that could not be deleted after 48 hours). When a register or a list is read with
*Read each page with the page before*, each page after the first also carries, as text, the
last entry the model read on the page before in the same document (its cells as read, and any
value an earlier page's reading inferred, marked as such); your corrections are never sent, and
nothing crosses from one document to another. *Extract bibliographic references* always reads so,
the pages of a PDF or the passages of a text, since a page break cuts a reference in two. *Find
their pages*, which looks for the pages a bibliography is on, reads the text of your files on your
computer and sends nothing; only the pages chosen are sent when the job starts. What the page was
read with, the values inferred and the words they rest on are kept with the page's result and written
into its exports and `provenance.json`. When you use *Ask a model to propose merges* in a project
dictionary, Kalamu sends only the extracted names and terms for the chosen field, the titles of up
to three documents mentioning each name, and any pairs you marked to keep apart, never the documents
themselves. This runs as its own job with a cost estimate upfront, only when you request it.
Analyses sent to Mistral also carry a cache key, a hash of the model, the instructions and the field
definitions from which none of their words can be read, so that requests sharing the same
instructions can reuse Mistral's prompt cache.

**With a server of your own**, the same pages, text passages, recordings (for speech models on an
OpenAI-style server that passed their audio trial, sent to `/audio/transcriptions` with your
optional language hint and *Names and words to spell* up to 600 characters), and instructions are
sent directly from your computer to the address you gave, pages one per request, with the key you
gave if the server asks for one; Ollama servers do not receive recordings. Kalamu knows only that
address. What
the program or machine there does with your files, whether it keeps them, and who else can read
them depend on whoever runs it, under their rules: neither the developer nor a provider's terms
under your account govern it. At an address of this computer, nothing leaves the computer;
whatever runs there is its owner's affair, and the models Ollama would pass on to ollama.com
cannot be chosen. An address beginning `http://` rather than `https://`
is accepted, as Ollama speaks nothing else; on a network, files and any key then travel
unencrypted, readable by anyone who can watch that network, and Settings says so. When you add a
server, Kalamu asks it what it is and which models it has (a few requests that send nothing of
yours beyond your key, if you gave one: Ollama is also asked about each model it lists, by name;
OpenAI-style servers are also asked their optional metadata endpoints, `/api/v1/models` on
LM Studio and `/props` on `llama-server`, to learn model context windows, vision support and
loaded-model identity), and then tries each model
you choose with a few small requests: a one-line question about the word "Kalamu", a small
picture bundled with Kalamu that holds a number, a two-field form about one sentence bundled
with Kalamu and, for a model that may be made for reading pages alone, a small invented page bundled
with Kalamu. These carry none of your material. A speech model on an OpenAI-style server is tried
with a half-second synthetic WAV clip generated in memory and sent to `/audio/transcriptions`
after the speech server refuses `/chat/completions`, carrying none of your material. An embedding
model on an Ollama server is tried instead with one short sentence bundled with Kalamu, which it
turns into numbers. Before a job on an Ollama server starts, is resumed or its failed pages
retried, and on the page of a job whose pages failed when the server is on this computer or its
network, Kalamu asks it again which models it has; and as a job on any server starts or resumes,
which exact model it holds under the name the job uses (Ollama is asked its version, its list of
models and that model's settings; another server, its list of models and, where served,
`/api/v1/models` or `/props`), to record it with each result. These carry none of your material either. A server of your own is never sent batches
(economy mode); it is sent text for the search by meaning only when you choose one of its
embedding models for a project (see *Search by meaning and the project map* below).

**In cheaper mode (economy)**, pieces are submitted to your provider's batch service rather than
sent one by one. The provider retains the batch, its inputs, and its answers in your account for
a period set by its own rules (from roughly a day to several weeks), and Kalamu collects the
results when you next open the app. At OpenAI and Mistral, batches also create files in your
account storage (requests, answers, and errors); for a transcription in Mistral's cheaper
mode, each audio segment is also uploaded there as a file of its own, which the batch's
requests name. Each file is recorded on your computer as soon as it is uploaded, so one left
by a batch that was refused, or by an upload that a crash cut short, is deleted too. Once the
answers are saved on your computer, or
the batch is cancelled or fails, Kalamu deletes only the files belonging to that batch (for a Mistral
transcription, its audio segments too, named from the batch's own request file); it never
lists or modifies anything else in your account. If the provider cannot be reached, Kalamu
retries on subsequent launches a few times, after which the files remain until removed by the
provider's retention policy or deleted manually. Deleting a job whose batch the provider still
holds has the batch stopped there. Until that is done and its files are deleted, Kalamu keeps the
batch's record apart: its number and its files' at the provider, which pages or segments it held,
and none of their text. At OpenAI, Kalamu sets each file to expire in
any case: the uploaded requests seven days after they are uploaded, the answers and errors 30
days after OpenAI writes them (OpenAI keeps batch files 30 days by default); Mistral states no
expiry.
Batches created by earlier versions are not cleaned up automatically. A Claude batch creates no
separate files, though Anthropic retains the batch itself (requests and answers) for up to 29
days; Kalamu deletes finished, cancelled, or failed Claude batches in the same way, retrying on
later launches if needed (batches from earlier versions are not deleted). A Gemini batch under
20 MB is sent in a single request and leaves no file; Google keeps the batch, with its answers,
in your account. Larger Gemini batches are uploaded as a request file to your Gemini API file
storage, and Google writes the answers to a second file there. Google deletes uploaded files
after 48 hours and does not publish a retention period for answer files or for batches; Kalamu
deletes both files, then the batch itself, once the answers are saved locally or the batch is
cancelled, fails, or expires (and deletes any orphaned upload immediately or at next launch),
retrying on later launches if needed; batches collected by earlier versions of Kalamu are
not deleted.

**Google's logs.** Google can keep a log of Gemini API calls (the request with its files, the
answer and their details) in the user's Google Cloud project, for 55 days by default (7, 14 or
28 days if the project's owner chooses, longer for logs saved into a dataset), separate from
what it keeps for abuse monitoring. For text and page requests (`generateContent`, one by one
or in a batch), this logging is on by default in projects created from 26 October 2026, and off
in older ones unless turned on in Google AI Studio. Every such request Kalamu sends, including
each request of a batch and every transcription, sets `store` to `false`, which Google says
takes precedence over the project's setting, so that it is not logged; Google says it does not
log calls to its embedding models (the search by meaning), which take no such setting. A quick
decision's requests (see *Quick decisions* below) take no such setting either, and Google's logs
policy does not say whether it logs them: Kalamu cannot promise that they are not. Logs
Google kept from requests sent by earlier versions of Kalamu stay until their retention period
ends or the project's owner deletes them in AI Studio. See Google's
[logs policy](https://aistudio.google.com/docs/logs-policy).

**Offline**, Whisper, Cohere Transcribe 2, GigaAM and Omnilingual ASR convert and transcribe recordings locally; Tesseract and local OCR models
render and read PDF pages and images locally; and local language models read and analyse texts
and page images locally. Nothing is uploaded. The local OCR (except GLM-OCR on Snapdragon Adreno
OpenCL, which uses `llama-mtmd-cli` with no network connections), language, decision and embedding
models run inside the bundled `llama-server` executable bound strictly to this
computer's loopback address (`127.0.0.1`, ephemeral port) with a per-start random bearer key, so
nothing leaves the computer. To estimate whether a downloaded or offered offline model will fit in
memory (green, yellow, or red usability guidance in Settings and `kalamu-cli`), Kalamu reads total
physical RAM and detected graphics-processor memory locally; those figures are never sent anywhere.
On Windows and Linux, Whisper may run in
`whisper-vulkan`, a bundled helper for your graphics processor that receives audio through local
memory and likewise opens no network connection. Cohere Transcribe 2 and GigaAM run on the processor on
Windows, macOS and Linux inside `transcribe-helper`, a bundled helper that likewise receives
audio locally over standard input/output and opens no network connection. Omnilingual ASR runs on the
processor inside Kalamu itself.

Source files and results may contain personal information about the people named or recorded in
them. Choose a provider whose terms suit your material, a server whose owner and rules you
know, or work offline.

### Search by meaning and the project map

A project's search by meaning and document map rely on numerical representations (embeddings)
computed from the text. Nothing is computed until you choose a model and start preparation.

- **With a local model** (EmbeddingGemma 2, downloaded on request from Hugging Face), nothing is
  sent off your computer. Passages are written briefly to a scratch folder inside the app's data
  folder, read by the bundled program, and deleted.
- **With a cloud model** (Google Gemini, OpenAI, or Mistral), Kalamu asks for confirmation for
  that project and model, naming the provider and explaining what will be sent. Once you confirm
  and start preparation, the corrected text of the project's documents (extractions,
  transcriptions, corrections, and translations; not analyses) is sent to that provider in chunks
  of roughly 1,200 characters, along with the model name and your API key. Later updates send
  only text that changed, and only when you ask. Afterwards, each query you type into search by
  meaning is sent to the same provider. No filenames, project names, or source descriptions are
  sent. The 2D map and nearest-document rankings are computed locally and send nothing.
- **Stored on your computer**: the embedding vectors in `vectors.sqlite` inside the app's data
  folder (which you can clear model by model, and which are removed with the job or the document
  they were made from), and in the job database the chosen model, when
  you gave consent, query counts and costs, and preparation counts and costs (deleted when the
  project is deleted). Your search queries themselves are not stored.
- **Provider retention (as published on 2 December 2026)**: OpenAI states that it retains API
  inputs for up to 30 days for abuse detection and does not train on them unless the account opts
  in; Google states that paid Gemini API content is not used to improve its products, whereas
  free-tier content may be used and reviewed by humans, and that it does not log calls to its
  embedding models in the project's logs (see *Google's logs* above); for Mistral, see its
  privacy policy below. Provider terms can change, so verify them directly.
- **With an embedding model of a server of your own** (Ollama), the same text and later each
  query are sent to the address you gave for that server, in calls of a few passages, with the
  model's name and your key if the server asks for one; before each preparation and each query,
  Kalamu also asks the server for its list of models (sending nothing of yours) to tell whether
  the model was replaced under its name. At an address of this computer nothing leaves the
  computer and no confirmation is asked; such a model is also allowed for a project kept on this
  computer. On a network, Kalamu asks for confirmation for that project, naming the server and its
  host, and a project kept on this computer cannot use it. Changing the server's address, or
  removing the server, withdraws that confirmation for every project. What the server keeps is
  up to whoever runs it, as for its other work.

### Correcting a selected passage with a model

When you select text in the review screen and ask a model to correct it, Kalamu sends the
selected passage (up to 4,000 characters) plus up to 300 characters of surrounding context on
each side from the same page or segment, along with the correction prompt, after the same
provider confirmation used for jobs. With a local model, nothing is sent. The request, the
model's suggestion, and whether you accepted it are stored in the job database alongside the job.

### Re-reading a region of a page

When you select or draw a region on a scan and ask a model to re-read it, only that cropped
portion of the page is sent, as a PNG (or JPEG where required), to your chosen provider with the
text-extraction prompt and the job's language settings, after the same provider confirmation.
Nothing else from the document is sent, and with a local model nothing is sent at all. Drawing,
moving, or deleting regions sends nothing. The region coordinates, model, prompt, returned
reading, cost, and whether you used it are stored in the job database with the job.

### Analysing an interview transcript

When you choose *Analyse this interview*, Kalamu sends your reviewed transcript (including
corrections and speaker names), split into numbered turns with speaker labels and timestamps,
together with your research-context sentence and the analysis prompt, after the same provider
confirmation. The audio or video recording itself is never sent. With a local model, nothing is
sent. Quotations returned by the model are verified locally against the transcript and any
unmatched quotes are discarded. Your context sentence, answers, and verified quotations are
saved in the job database. If you choose to save the context sentence for future interviews, it
is stored locally with your prompts and sent with each analysis using that prompt.

Any themes or interview guide entered under *More choices* are sent alongside that sentence (and
saved with it if you choose to keep it). If a transcript is too long to fit in a single request,
it is sent in overlapping sections of whole turns, followed by one synthesis request to the same
provider containing the section answers and verified quotations. Speaker roles attached to a
transcript (such as *Interviewer* or *Interlocutor*) are included in analysis requests when set.
Quotations you add manually from the transcript, fieldwork description fields, and analytic memos
stay on your computer and send nothing unless you explicitly include them in an analysis prompt or
export them (to Markdown or `.qdpx`).

### Cross-interview synthesis and next-interview preparation

- **Synthesise across interviews…** sends the selected theme's verified quotations across your
  project's analysed interviews — together with each quotation's document name, speaker label,
  turn number and optional description — to the model you choose, after the same provider
  confirmation and spending checks used for jobs (and refused for cloud or network models when
  *Keep on this computer* is enabled). Quotations returned in the synthesis are verified locally
  word for word against those passages; the cached answer is stored in `jobs.sqlite` (removable
  with *Clear unused results*) and its cost is logged in the spending record. With a local model,
  nothing is sent.
- **Prepare next interview…** sends your project's covered theme counts, absent guide themes, and
  any optional research question, interview guide or unexplored leads you type to the model you
  choose under the same confirmation, spending, caching and *Keep on this computer* rules. With a
  local model, nothing is sent.

### Analysing a pseudonymised copy and checking for indirect identifiers

When you choose *Analyse this pseudonymised copy…* or *Check for indirect identifiers…* from a
document's pseudonymised copy, Kalamu freezes only the pseudonymised text copy (with your
dictionary replacements applied and any speaker roles pseudonymised) in `snapshots` and sends only
that pseudonymised text to the model you choose, under the document's title with the same
replacements applied (never the original's file name), after the same provider confirmation used for
jobs. With a local model, nothing is sent. A project kept on this computer still refuses cloud and
network models for pseudonymised copies too.

### Screening project documents against a research question

When you choose *Which of these speak of my question?*, Kalamu sends the reviewed text of each
selected document (your preferred result with corrections, or the file's own text), divided into
numbered passages, together with your research question and the prompt, after the same provider
confirmation. Scans and photographs are not sent. With a local model, nothing is sent. Cited
passages are verified locally against the document text, and any unmatched passages are
discarded. Your question, the model's answers, and the verified passages are saved in the job
database; the *Kept* and *Set aside* tags stay on your computer with the project.

### Quick decisions

A quick decision asks a set of closed questions of each file (yes or no, one choice among
several, a level on a scale) and keeps the probabilities a decision model answers with. With
Google's Gemini Decision 2, after the same provider confirmation used for jobs, Kalamu sends one
request per picture, per PDF page, per text file, per audio piece (up to 20 minutes), per video
file (whole, up to 50 MB) or per public YouTube link to Google's Decisions API, under your Gemini
API key. Each request holds:

- the picture, the page as a PDF of that one page, the file's whole text (without the file's
  name), the audio piece, the video file, or the public YouTube link. For a PDF page Kalamu asks
  Google to read the page's picture only, not its text layer;
- the level of detail chosen (*Low*, *Medium* or *High*) for pictures, PDF pages, videos and
  YouTube links;
- your questions: each question's text, what you wrote that yes and no mean, each choice's name
  and meaning, each level's description. The name a question has in exports is used as its
  label in the request; Google says the model is not shown it.

Nothing is uploaded to your Gemini file storage and no batch is made. Google's answer (a
probability for each question, and how much it read) is saved in the job database; Kalamu keeps
the probabilities and works out the answer shown from them. A piece Google's filters refuse is
marked as refused and is not sent again.

Two points differ from Kalamu's other Gemini requests. These requests cannot ask Google not to
log them (see *Google's logs* above). And, as for every Gemini request, Google states that
content sent under a free-tier key may be used to improve its products, whereas content sent
under a paid key is not.

**With a decision model of a server of your own** (llama.cpp's server from 1.2.0, or Ollama
from 0.35.0), Kalamu sends one request per picture, per PDF page or per text file to that
server's address and to no one else. Each request holds the model's name, your questions as
above, and the file's whole text, or the picture; a PDF page is drawn as a picture first, so its
text layer is never sent. Nothing is asked of Google. A server on this computer keeps all of it
on this computer; a server elsewhere on a network is sent it after the confirmation Kalamu asks
once for that server. When you add such a server or try a model again, the trial that decides
whether the model is offered for quick decisions sends it only a short invented letter and a
small picture of a number that ship with Kalamu, never anything of yours. What the server
keeps or logs is for whoever runs it to say. Recordings and videos are not sent.

**With the decision models on your computer** (Liquid AI's d1-2B for texts, pictures and PDF
pages, d1-Omni-2B adding audio recordings, and NVIDIA's Nemotron 3.5 Decision 8B for text-only
corpora on 16 GB+ computers, downloaded on request in Settings › Offline models), nothing is sent:
each piece is read on your computer. To run them, Kalamu starts a program of its own (llama.cpp's
server) that answers only on this computer's own address (`127.0.0.1`), on a port chosen for that
run and with a key made for that run, so no other computer can reach it; it is stopped when the job
ends or Kalamu closes, and it is told not to use the network. Downloading each Liquid AI model asks
Hugging Face (`huggingface.co`) for two files (`LiquidAI/d1-2B-GGUF` or `LiquidAI/d1-Omni-2B-GGUF`,
under the non-free LFM Open License v1.0, whose terms Settings states before you download);
downloading Nemotron 3.5 Decision 8B asks Hugging Face (`ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF`,
upstream OpenMDW-1.1 permissive licence) for one GGUF file, verified by size and SHA-256 as for the
other offline models.

**Sorting the answers.** *Sort and decide* on a quick decision's job, `kalamu-cli decide`, and
*Keep* or *Set aside* given by hand send nothing and cost nothing. They keep on your computer
the *Kept* and *Set aside* tags on the project's documents and, when you apply a sort, a memo in
the job database that records it: the job, the question and the choice measured, the two
thresholds, how many files fell in each group, the date, the model the answers came from, and
the name of each document decided. A project kept on this computer can be sorted this way.

Question sets themselves are made and kept on your computer (in the data folder, and in the
files you export them to); making, changing or sharing one sends nothing. A project kept on
this computer refuses a quick decision with a cloud model or with a server on another computer,
and allows it with the decision model on your computer or a server of your own on this
computer.

### Asking a project a question

When you choose *Write an answer from these passages* under the results of a search by meaning
and then *Write the answer*, Kalamu sends your question and the passages closest to it (up to
twelve, at most 16,000 characters in all), numbered, with Kalamu's instructions, to the model
you choose. This is new work for that provider, which need not be the one that prepared the
search by meaning: it is sent only after the same provider confirmation used for jobs, and the
consent given for the search by meaning is not taken for it. No document title, file name,
project name or page is sent. With a model on your computer, nothing is sent. A project kept on
this computer is refused any model that would send its passages elsewhere. Nothing is sent by
searching alone.

The quotations in the answer are verified locally against the passages. The answer, with its
verified quotations and what is kept of the model that wrote any answer (below), is stored in
the job database among the stored answers, under a fingerprint of the question, the passages and
the model, so the same question asked again shows it at no cost; it is not tied to the project,
stays when the project is deleted, and is removed by *Clear unused results*. Your question and
the passages are not stored apart from that fingerprint. What the answer cost is written to the
record of spending with the project's name, as any paid call is.

## What the app keeps on the computer

In the app's local data folder, which Settings shows: on Windows `%LOCALAPPDATA%\Kalamu Data`
for the installer, and the same folder inside the package's own for the Store app
(`%LOCALAPPDATA%\Packages\49346FMadore.Kalamu_…\LocalCache\Local\Kalamu Data`); on macOS
`~/Library/Application Support/Kalamu`, with the logs in `~/Library/Logs/Kalamu`, and for the
Mac App Store app the same folders inside its container
(`~/Library/Containers/io.github.fmadore.kalamu/Data/Library/…`); on Linux
`~/.local/share/kalamu` (or `$XDG_DATA_HOME/kalamu`), with the logs in `~/.local/state/kalamu`
(or `$XDG_STATE_HOME/kalamu`). Versions 1.0
to 1.1.2 named the folder after the app's bundle identifier, `io.github.fmadore.kalamu`, and
the Windows test releases up to 0.2, named Scriptorium, kept it in
`%LOCALAPPDATA%\io.github.fmadore.scriptorium`; the first start of a newer version moves that
folder to the new name, and the keys stored under Scriptorium's name in Credential Manager to
Kalamu's, on the same computer only. When the user has moved the data folder (below), it is
the folder they chose instead. Settings › *Storage* shows the folder and what each
part of it takes; measuring reads the folders' listings on the computer and sends nothing.
Deleted text (a job's corrections, a project, a dictionary entry, a passage of the search
index) is overwritten in `jobs.sqlite`, `search.sqlite` and `vectors.sqlite` as it is deleted,
rather than left in the files' free space; it stays in the safety copies (`backups`) until they
are replaced, the daily ones after three days on which the app is opened. The folder holds:

- **The job database** (`jobs.sqlite`): each job's name, the paths, sizes, modification times
  and fingerprints of its files, its settings and progress, the text and answers returned for each piece (for a
  server of the user's own, with its name and address when the piece was read and what it said
  of the model: its digest, size, version and default temperature, and how long the server took
  to load the model, read the request and write the answer), for a transcript imported from a subtitle
  file, its words, times and speakers, and the path, name, size, fingerprint and length of the recording
  the user paired with it, the user's
  corrections and review marks, the passages of a translation the user found right (each known by a
  fingerprint of the passage and its translation, and when), the names and roles given to speakers, the
  regions the user draws over a scan or whose box they change (with the text they give them, never
  sent), for each
  photograph whose pages the user turned or cropped, its fingerprint (SHA-256), the page of the
  file and that preparation (the photograph itself is never changed, and nothing more is sent
  than the page as prepared), the labels the user types for the pages of a document of
  photographs (written in its result files, never sent), and what each call cost.
  Results are kept by a fingerprint of the file and settings, so the same work is never paid
  for twice; deleting a job removes the job, its progress and corrections, while the stored
  results stay until the user clears those no job uses (Settings › *Storage*, *Clear unused
  results*) or the app is uninstalled. The same database keeps the user's **projects**:
  their names and descriptions, the source description their documents share, their
  collections, the titles, tags, the references kept from a bibliography file, source descriptions (archival fields such as repository,
  shelfmark and citation, and fieldwork fields such as interlocutor, role, site, setting,
  interview languages, interpreter, consent and interview number, as the user types them), analytic
  memos attached to documents, themes or quotations, paths, sizes and fingerprints of their documents, which jobs read each document, and the results the user marked as
  preferred, the folders it looks in for new files, with the paths, sizes, dates and, for some, fingerprints
  of the files met there that it does not hold (never carried in a project file, and deleted with the
  project), the documents the user kept and gave to a saved pipeline, as they were then (titles, file names,
  fingerprints, decisions, the model's answers, what was read of each and the job made of them), what the
  user said of the passages its documents share (the decision, the note, and the words of both documents
  as they read then), what the
  user decided in its list of what to check (the items kept aside with
  their notes, the results set aside from the list and when, and the seed and size of each
  sample drawn at random), and its **dictionary**: the entries the user made of the names its analyses
  listed (labels, the forms they gather, the translations the user gives them, review status), the pairs kept apart, each request for
proposed merges (the job that asked and the forms each of its texts held), the proposals
turned down, the **replacements** the user gives entries for a pseudonymised copy (the text
typed, such as *Person 1*, and when), and the **names left as written** in a document's copy
(the name as the text writes it, its entry, where it stands in the text, the text's SHA-256 and
when). Viewing a document's **pseudonymised copy** builds it on the computer from its text and
these replacements each time it is shown without storing or sending it, and exporting writes only
the copy's text where the user chooses. Choosing *Analyse this pseudonymised copy…* or *Check for
indirect identifiers…* freezes that pseudonymised copy in `snapshots` and sends only that
pseudonymised text to the chosen model (see *Analysing a pseudonymised copy and checking for
indirect identifiers* above). The replacements and the
names left as written are never in an export of the dictionary, a `provenance.json` or a
project saved to a file, and are deleted with the project (the names left as written also with
their document);
*Save the replacement table…* writes them, with the names they replace, where the user chooses,
and only when asked. The texts sent for proposals are kept with the frozen text below. A project only
  refers to files where they lie on the computer: it never copies, moves or sends them, except the
  original files a project file carried, copied in when it is opened (below). Deleting a project, a collection or a document removes how it was organised; the
  files, the jobs and their results stay, but deleting a project also removes the original
  files copied in for it. It also keeps each **workflow run**: the workflow's
  steps and prompts as they were when it started, the paths, sizes and fingerprints of the
  files it was started on, the job that ran each step, and when the user chose to continue
  after a step. Forgetting a run removes this record; its jobs and their results stay.
  And it keeps a **record of spending**, which Settings › Spending shows and exports: for each
  paid call or batch answer (and each call to an engine on this computer, counted apart), the
  date, the provider and model, the job's and the project's names as they were then, the tokens
  or minutes counted and the price applied. A line outlives its job and its project, so deleting
  either leaves what it cost in its month; it is never written into a project saved to a file,
  and nothing of it is sent anywhere. With it, each job's ceiling (*Stop at (USD)*), its estimate,
  and why Kalamu paused it when its cost reached either.
- **Copies of the job database** (`backups`): a copy of `jobs.sqlite` made each day the app is
  opened, once its check has found the file whole (the three newest kept), and one made before
  an update changes its tables (kept until three later daily copies exist, two at most). They
  hold everything the job database holds and never leave the computer, unless the user chooses
  a second place for them (see [A copy in a second place](#a-copy-in-a-second-place)). A copy
  is skipped,
  and Settings says so, when it would leave less than 1 GB free on the disk. A job database
  that cannot be read, or that a copy replaced when the user chose one in Settings › *Storage* ›
  *Safety copies*, is moved into the same folder (`jobs-set-aside-…`) and never deleted by the
  app; the user may delete it. The folder goes when the data folder does.
- **The search index** (`search.sqlite`): a copy of the text of the results a project search
  has looked through (the corrected text, the speakers' names, and analyses' answers when they
  were searched), folded for matching, with where each passage stands. It is made from the job
  database and never sent; deleting a job removes its text from the index, and *Prepare the
  text again* in a project's search empties it, to be made again at the next search. Searches
  themselves are not kept.
- **Frozen text** (`snapshots`): when the user chooses *Use this text in a new job*, or a
  workflow step reads an earlier step's text, a copy of the corrected text it reads, so that
  later corrections do not change what it read. It is sent only to the provider of the job or
  step that reads it, as the text of any document would be, and kept until the app is
  uninstalled.
- **Items' pages** (`snapshots`): when the user sends items of a table of contents (an
  article, a letter) to a new job, a PDF of each item's pages, cut from the user's file, so
  that a later change to the item does not change what the job read. It is sent only to the
  provider of that job, as the file itself would be, and kept until the app is uninstalled.
- **A comparison's frozen reference** (`frozen_references` in `jobs.sqlite`): when you compare a
  finished job with another model, a copy of the earlier job's corrected and reviewed pages on the
  documents chosen, kept in the job database so the comparison's error rates stay reproducible even
  if the earlier job is edited or deleted afterwards. It is never sent to any provider, and is
  deleted when the comparison job (and any comparison made from it) is deleted.
  The items themselves (their titles, pages and fields) are kept in the job database with the
  table of contents, and deleted with it.
- **Requests for proposed merges** (`dictionary`): the `provenance.json` of each, naming the
  model, the prompt and what the request cost, in a folder per project. Nothing else is written
  for them: the answers are kept in the job database.
- **Settings** (`settings.json`): preferences such as formats, destination, theme, favourite
  languages, the last folder chosen, the cloud providers and servers on a network the user
  agreed to send files to, any limit of requests a minute set for a provider, the default
  ceiling for a job, the monthly spending ceiling, and whether a job past its estimate pauses.
  A settings file the app cannot read is moved aside as `settings.json.bad` (with a number
  when an earlier one is there), never overwritten, and the app says where; it stays until
  the user deletes it.
- **Servers of the user's own** (`servers.json`): each server the user added, with the name they
  gave it, its address, how Kalamu speaks to it, whether it asks for a key (never the key
  itself), and its models as the user kept them: what each did in its trial and when, the digest
  the server gave for it, its limits and any price the user typed. Removing a server in Settings
  removes it from the file. A file the app cannot read is moved aside as `servers.json.bad` and
  never overwritten; the app then starts without servers.
- **Prompts, pipelines and workflows** the user saves (`presets`, `pipelines`, `workflows`),
  and a copy of the model catalogue. An exported workflow, like an exported pipeline, holds its
  steps, models, settings and prompts, never keys, files, folders or results.
- **Export profiles** the user saves (`export-profiles`): the columns of a descriptions export,
  their headings and any fixed text typed for every row. A shared profile holds its columns,
  and its fixed texts only when the user asks; never a project's descriptions.
- **Whisper models**, downloaded only when the user asks (`whisper-models`). A download that
  stops (the connection lost, cancelled, the app closed) keeps what arrived beside the model,
  under its name ending in `.part`, so the next download continues it; removing the model
  removes it too. This holds for every model and language file below.
- **Cohere Transcribe 2 models**, downloaded only when the user asks (`cohere-models`), paired
  with the Silero voice-activity model so silent passages are skipped locally.
- **GigaAM Multilingual's model**, downloaded only when the user asks (`gigaam-models`), with the
  same voice-activity model.
- **Omnilingual ASR's model**, downloaded only when the user asks (`omnilingual-models`), with the
  same voice-activity model.
- **Speaker labelling models** (`pyannote-segmentation-3.0` and `wespeaker-voxceleb-resnet34-LM`,
  33 MB together), downloaded only when the user asks (`diarisation-models`) and shared by the
  offline speech models to label speakers locally on the processor.
- **Tesseract language data**, one file per language, downloaded only when the user asks
  (`tesseract-data`).
- **Offline OCR models**, each with its image encoder, downloaded only when the user asks, and
  the seconds a page took with each on this computer, on the processor and, on Windows and Linux,
  on the graphics processor, named as its driver names it, and on a Snapdragon the graphics
  processor's compiled programs, so later pages need not compile them again (`ocr-models`).
- **Offline language models**, each with its image and audio encoder if it has one, downloaded only
  when the user asks (`language-models`).
- **Offline embedding model**, downloaded only when the user asks (`embedding-models`), for local
  search by meaning and the project map.
- **The offline models' working files** (`offline-scratch`): while an offline OCR, language or
  embedding model runs, the page image it reads, or the text, its instructions and the fields
  asked for, are written there, and removed once it has answered. What a crash or a forced quit
  left is removed when the app next starts.
- **Pages fetched from a library** (`libraries`): the page images of a volume the user fetched
  through *Add from a digital library (IIIF)*, one folder per manifest, with `volume.json`
  recording each page's canvas, the address it was fetched from and its fingerprint, so a
  fetch stopped goes on where it was. A page that the library has changed since is kept beside
  the new one. They stay until the user removes them, and are never sent anywhere by this step.
- **Original files from a project file** (`originals`): when a `.kalamu` file that holds its
  original files is opened, its scans and recordings are copied here, in a folder of the new
  project's own, and its documents and jobs read them there. They are never sent anywhere by
  this step. Deleting the project removes that folder, keeping only a file another project's
  document refers to; the jobs it brought stay, with their results, and show those files as
  missing. Files the user keeps elsewhere are never touched. A folder whose project no longer
  exists (left by a crash, or by a version before 25 November 2026) is removed when the app
  next starts.
- **Working copies of older project files** (`project-file-scratch`): opening or checking a
  `.kalamu` file saved by an earlier version of Kalamu brings a copy of it up to date here,
  original files included, never changing the user's file; the copy is removed when done, and
  what a crash or a forced quit left is removed when the app next starts. Versions before
  25 November 2026 made this copy in the system's temporary folder.
- **Recording pieces converted for listening** (`listening`): the review's player plays most
  recordings straight from the original file; for a format it cannot play, the piece is
  converted on the computer and the copy kept, so it plays at once next time. The folder is
  kept under 256 MB by removing the copies heard longest ago.
- **Table files exported** (`exports.json`): the path of each spreadsheet, CSV and JSON file a
  table export (descriptions, an analysis's table, the review list, the dictionary) wrote, with
  a SHA-256 fingerprint of its bytes, never its contents. A file whose bytes still match is
  replaced by the next export to the same name; any other file of that name is left as it is.
  The last 500 files are remembered, the oldest forgotten first.
- **Folders and files the user granted** to the Mac App Store app (`grants.json`): each path
  with the bookmark macOS gives for it, so the app can reach the folder again at the next launch
  without asking. A folder out of reach at launch (a disk not connected) is kept for the next.
  The other builds keep nothing of the kind.
- **Logs**, for troubleshooting: what the app did and the errors it met, with job identifiers,
  the identifier a provider gave a request it failed (which its support asks for), and the
  paths of the files and folders concerned, and, when an offline engine fails, the last
  lines of its diagnostics, only those that read as a program's own messages; and failures
  in the interface itself, as the error's name, its message with anything it quotes removed,
  and where in Kalamu's code it happened; when a server the user added fails, its name and host.
  They contain no API keys and no document text. One file is written a day, and those older than thirty days
  are deleted. When the app crashes, it also writes what it was doing to `panic.log` in the same
  folder: the error and the list of Kalamu's functions it was in. Past 512 KB, that file is
  renamed `panic.log.old`, replacing the one before.

### A diagnostics file

*Save a diagnostics file…*, in Settings › About, writes one zip file where the user chooses, to
attach to a bug report if they wish. The app lists what it holds before it is saved, and sends
it nowhere. It holds:

- the last seven daily logs and `panic.log` (with `panic.log.old` when there is one), each line
  cut down before it is written: a path keeps only its last two parts, and the folder after
  `Users` or `home` is replaced by `(user)`; a web address keeps its host and path, and loses
  what follows `?`; the address of a server on the computer or the local network, or of one the
  user added, is replaced; anything shaped like a key or token, and what follows `Bearer`,
  `key=` and the like, is replaced; a field that could hold text and any quoted passage longer
  than forty characters or five words are replaced; the user name and the names of the user's
  own servers are replaced wherever they are left;
- the versions of Kalamu, the system, the webview, FFmpeg, llama.cpp and Tesseract, where the
  copy came from (Microsoft Store, installer, Mac App Store, disk image, Debian package or
  AppImage), the offline models
  installed, where each runs, the graphics processors found, by the names their drivers give
  them, and the one chosen in Settings;
- the settings, with the folders the user chose replaced by whether one is chosen;
- for each server the user added, only its kind, whether it is on this computer, whether a key
  is saved, and how many models it has: never its name or address; and, for each on this computer
  or its network that answers when the file is saved, Ollama's version and the models it holds in memory with their sizes,
  the part in the graphics memory and the context, matched to the servers by their place in the
  list.

It holds no document, no text read from one, no prompt or answer, and no API key. The file is
the user's to keep, share or delete.

Results are also written as files where the user chooses: next to the original files or in a
chosen folder, each with a `provenance.json` that records the model, prompt and settings used, the
name and fingerprint of each file written with it, for a server of the user's own its name and
address, and, for a source that is a document of a project, the project's name, the document's title
and the description of its source the user typed, and whether, and since when, that project
was kept on this computer (for a pseudonymised copy, none of its project's name, its title, its
description or its original file's name and place); for pages fetched from a library, the manifest's address and, for
each page, its canvas and the image address it was fetched from.

### A project saved to a file

*Save to a file…* writes one `.kalamu` file where the user chooses. It holds the names and
descriptions (archival and fieldwork) of the project's documents, the text the models read from
them, the models' answers, the user's corrections, review marks, the passages of a translation they
found right, speaker names and roles, analytic memos, tags, what they kept or set aside, the record of
the documents given to a saved pipeline, what they said of the passages documents share, with both wordings, the
project dictionary (without the replacements of its pseudonymised copies or the names left as written
in them), what each request cost, and how its photographed pages were turned, cropped or split
(each page's preparation, kept by the SHA-256 fingerprint of the photograph and its page number).
When the user ticks *Include the original files (scans, recordings)*, it
also holds their scans and recordings. It never holds API keys, settings or anything from the
user's other projects. Kalamu sends the file nowhere: it leaves the computer only when the
user moves, copies or sends it. Whoever receives it can read everything in it, so it deserves
the care the documents themselves do. Opening a project file sends nothing either; the
original files it holds are copied into the app's data folder on that computer (`originals`),
and removed from it when the project is deleted. The photographs' preparations it holds are kept
in that computer's job database for the next jobs on those photographs, except a page that
computer had already prepared, whose own preparation is kept.

*Find the files…*, on a project's page when documents' files are missing, reads the files of a
folder the user chooses and of its sub-folders on the computer, to compute the fingerprints of
those of a missing file's size or name. It sends nothing, and moves, copies or changes no file.
Only when the user confirms are the paths of the files found written into the job database, in
place of the paths the project kept.

### Moving the data folder

*Move…*, in Settings › *Storage*, copies the data folder to a folder the user
chooses on the computer or a disk attached to it, checks each file, and uses the new folder
from the next start. Nothing is sent anywhere. The old folder is left as it was, with a short
`MOVED.txt` saying where the data went, until the user deletes it: until then the data is in
both places. The logs, the copies for listening and the window's own data (WebView2's, on
Windows, WebKitGTK's on Linux) are not copied. A small file beside the usual data folder
(`Kalamu Data location.json` in `%LOCALAPPDATA%`, `Kalamu location.json` in
`~/Library/Application Support`, `kalamu location.json` in `~/.local/share`) holds the new
folder's path and the old one's, so the app finds it at each start; while a copy waits for the
restart, the old folder holds `move-at-next-launch.json`, with the path, size, time and SHA-256
fingerprint of each file copied, and after a move that could not be finished,
`move-failed.json` says why. At the restart, the paths the job database keeps of files inside
the old folder (originals written when a project file was opened, texts kept for a workflow's
next step, a library's pages) are pointed at the same files in the new one; the models'
answers, the corrections and paths outside the data folder are left as they are. An empty `kalamu.lock` in the data folder tells a second start
of the app that one is already running. Kalamu refuses a folder that a cloud service syncs as far as it can
tell, and the Mac App Store app does not move its data folder.

Uninstalling the Microsoft Store app removes its local data folder, and the file that points
to a moved folder, but not the moved folder itself. On macOS, moving the app
to the Bin leaves its data folder, and the Mac App Store app's container, until the user
deletes them. On Linux, uninstalling the `.deb` package or deleting the AppImage leaves
`~/.local/share/kalamu` and `~/.local/state/kalamu` until the user deletes them. Exported files
stay where they were written.

### A copy in a second place

Off unless the user turns it on: *Also keep a copy in another folder…*, in Settings › *Storage* ›
*Safety copies*, asks for a folder (often one that OneDrive, Google Drive, iCloud Drive, Dropbox
or Proton Drive keeps in sync, or a USB drive), says what a copy holds and, when the folder's
path names one, which service syncs it, and asks before anything is written. From then on, the
newest daily copy of the job database is also written into a folder named
`Kalamu safety copies` inside the chosen folder, each day the app is opened, and the copy it put
there before is removed; one copy is kept there. An earlier copy that cannot yet be removed (for
example, a file held open by a sync service) is retried at each launch, and Settings reports the
copy as failed until it is removed. A copy holds everything the job database holds:
the text of the sources, transcripts, corrections, projects, the dictionary and the record of
spending. **The app sends nothing to any service itself**: it writes a file into a folder, and a
service that syncs that folder sends it to its own servers under the user's account and that
service's own terms, as it does any file put there. The app removes only the copy it wrote itself,
and never reads files from that folder. While a project is kept on this computer, the
app refuses a second place and writes no copy there. `second-place.json`, in `backups`, holds
the chosen folder and the name, date and size of the copy last written there; in the Mac App
Store app the folder is also kept as a bookmark in `grants.json`. Turning it off forgets the
folder; the copy already there stays until the user deletes it.

*Open a copy from another folder…* copies the chosen file into `backups`
(`jobs-brought-in-…`), folding in any accompanying `-wal` log if the source database was still
open, checks that it is intact, and offers to open it in place of the job database; a file
that is not a copy of the job database, or cannot be read whole, is removed from `backups` and
nothing else changes. The newest such copy is kept; the file picked stays where it was.

## API keys

No key is needed for offline transcription, text extraction or analysis. Provider keys are stored in the system's keychain
(Windows Credential Manager, the login Keychain on macOS, or on Linux the desktop's keyring
through the Secret Service, such as GNOME Keyring or KWallet) and read only by the app's native
core. On Linux, when no keyring is open, the key is not saved, and never written to a file
instead. A key is sent only to the provider that issued
it, to authenticate requests. A key for a server of your own, given only when the server asks
for one, is kept the same way under that server's entry and sent only to the address you gave
for it: changing the server's address forgets the key, and Kalamu asks for it again rather than
send it to the new address, and *Find* sends a saved key only to the address it was saved for.
Before connecting, Settings says when a key would travel unencrypted (`http` to an address
elsewhere on a network). Removing the server removes its key. It is never written to the job database, the logs or
`provenance.json`, and the developer does not receive, copy or store it.

### Command-line interface (`kalamu-cli`)

When you run `kalamu-cli` beside the desktop app, it shares the same local data folder: when
the desktop app is closed it locks the folder and runs standalone; when the desktop app is open,
it hands its command, with what is piped to it (a key you save, a note), to the running app's
engine over a loopback-only channel (`127.0.0.1`, authenticated by a per-launch random token stored
in `kalamu-ipc.json` with user-only permissions and deleted on exit, never leaving the computer).
It honours the same provider consent, *Keep on this computer* locks and spending ceilings, and
sends the same requests for the jobs you run. For cloud providers, `kalamu-cli` checks the `KALAMU_<PROVIDER>_API_KEY`
environment variable first and falls back to the system keychain (while the desktop app is open,
the running app's own keychain is used); it never writes environment keys
to disk or logs.

The command line can also do what Settings does, with the same effects and nothing more:
`keys save` and `keys remove` write and delete a provider's key in the system keychain
(Credential Manager on Windows, the Keychain on macOS, the desktop's keyring on Linux), the key
typed unseen or read from the standard input, never shown or logged; `keys test` sends that key
to that provider only, which answers with the list of its models; `models --refresh` downloads
the model list from Kalamu's repository on GitHub and sends nothing of yours; `diagnostics save`
writes the diagnostics file on your computer, cut down as the app cuts it, and sends it nowhere;
`about` makes no connection. The `settings`, `spending`, `storage` and `copies` commands, and
`projects` when it organises, read and change only what is on your computer.

Some commands send what the app's own pages send, to the same recipients and under the same
rules. `projects … meaning` sends a project's text, and then your questions, to the provider of
the embedding model you chose, and `projects … themes synthesise`, `next-interview` and
`meaning ask --answer-with` send the quotations or passages concerned to the provider of the
model you name: only with your consent, given in the app or for that one run with
`--allow-send` and never recorded from the command line, and never from a project marked *Keep
on this computer*. `servers find`, `add` and `try` contact the server whose address you give,
with its key if it has one, and send it Kalamu's own short trial texts, bundled picture and
bundled page, never your documents. `offline download` downloads a model from the same pinned sources as the
app (Hugging Face, GitHub), checked by size and SHA-256. `ollama pull` asks Ollama on this
computer, or with `--server` a saved Ollama server at an address of this computer, to download a
model from ollama.com, sending only the model's name. `copies
second-place` copies the job database, which holds every project, into the folder you name; a
cloud service that syncs that folder will upload it, and the command is refused while a project
is marked *Keep on this computer*. Workflow runs (`runs`) send what the same workflow sends
from the app. So do the commands that make a job as one of the app's dialogs does: `run`
without a saved pipeline or on a project's documents, `compare with` and `sample`, `interview`,
`projects screen`, `projects pseudonyms … analyse` (which sends the pseudonymised text, never
the names it replaced) and `projects dictionary … propose` (which sends the names listed, as
the app's request does). `library` and `run --library` contact the library whose address you
give, over `https` only and never an address on this computer or your network: the library sees
your internet address and which pages you fetch, as it does from the app. The files these
commands write (a pseudonymised copy, the replacement table, a `.qdpx` file, an undo record of
filled descriptions) go only where you say.

## Other connections

Besides the provider the user chooses, the app connects to:

- **The provider of a job paused after losing its connection**, and only that provider: when
  requests to it failed in a row because no connection could be made, Kalamu pauses the job and
  asks the provider for its list of models, with the user's key, now and then until it answers (after
  15 seconds, then less often, at most every two minutes), to resume the job on its own. The
  request carries no file and no text of the user's, and providers do not charge for it. It
  stops when the job resumes, or when the user pauses, cancels or deletes it.

- **A server of the user's own**, at the address the user gave and nowhere else, when the user
  adds or changes it in Settings (to learn what it is, list its models and try those chosen, as
  described above), and when work is sent to it. A server that says which version of a model it
  holds, as Ollama does, is also asked again which models it has, with the key saved for it if
  there is one, to tell whether the model under a name is still the one tried: before a job that
  uses the server starts, is resumed or its failed pages retried and, only when its address is one
  of this computer or of its network, each time Settings › Ollama and other servers opens and on the
  page of such a job whose pages failed. A server on the internet is not asked then, since it may
  start only when it is asked, and be paid for while it runs. As a job starts or resumes, Kalamu
  asks which exact model the server holds under the job's model name (Ollama's version, list of
  models and that model's settings; another server's list of models), recorded with each result and
  in its `provenance.json`. On Ollama, Kalamu also asks which models the server holds in memory
  (`/api/ps`: their sizes, the part in the graphics memory, the context, when each will be unloaded)
  after a model is tried, once in each run of a job after its first page and, on this computer or its
  network, when a diagnostics file is prepared and saved; what it says is shown, and kept only in the
  diagnostics file the user saves. A job's requests to a server on this
  computer ask it to keep the model loaded fifteen minutes after each (`keep_alive`); a server on a
  network, or one the user said leads to another computer, is never asked, and Kalamu never unloads a model. These requests carry none of the user's
  material.

- **Ollama on this computer** (`http://localhost:11434`), once each time Settings › Ollama and
  other servers opens, asked only its version, to say whether Ollama runs there and offer to add it.
  The request is made directly, never through a proxy, and does not leave the computer; no
  other address, port or computer is ever asked or searched for. When the user presses
  *Download* beside a model Kalamu suggests, Kalamu asks that Ollama, and only an Ollama at an
  address of this computer, to download the model by its name. **Ollama makes the download,
  from ollama.com, not Kalamu**: what Ollama sends to ollama.com and what ollama.com records is
  governed by Ollama's own terms and privacy policy. Kalamu sends Ollama only the model's name,
  receives the download's progress, and keeps nothing of it but what the logs say (the model's
  name and how the download ended). The model is kept by Ollama, in Ollama's own folder. For a
  server at an address of this computer that the user said leads to another computer (an SSH
  tunnel's end), *Download* asks that server's Ollama in the same way: the download is the
  server's, from ollama.com, and the model is kept on the server's disk; Kalamu checks no room
  there and learns nothing of the server but the download's progress. The memory the user may type
  for such a server is kept in `servers.json` on this computer, and sent nowhere.

- **GitHub** (`raw.githubusercontent.com`), at startup, to check for a newer catalogue of
  models and prices. It downloads a public file and sends nothing about the user. The same
  file names the latest version of Kalamu: a copy installed from the releases page says when
  a newer one is out, with a link to its page on GitHub that opens in the browser only if the
  user follows it. Nothing more is fetched or sent for it, and the Microsoft Store and Mac App
  Store apps, which their stores keep up to date, never say it.
- **Hugging Face** (`huggingface.co`), only when the user downloads a Whisper model, a Cohere
  Transcribe 2 model (`handy-computer/cohere-transcribe-2.0-nano-gguf` and
  `handy-computer/cohere-transcribe-2.0-gguf`), GigaAM Multilingual's model
  (`handy-computer/gigaam-multilingual-v2-e2e-rnnt-gguf`), Omnilingual ASR's model
  (`csukuangfj2/sherpa-onnx-omnilingual-asr-1600-languages-1B-ctc-v2-int8-2026-02-05`), the offline
  speaker-labelling models
  (`csukuangfj/sherpa-onnx-pyannote-segmentation-3-0` and
  `Wespeaker/wespeaker-voxceleb-resnet34-LM`), an offline OCR model, an offline language model
  or the offline embedding model, from a fixed version of the model's repository there (for the
  OCR models, `prithivMLmods/LightOnOCR-3-1B-GGUF`, `prithivMLmods/LightOnOCR-3-4B-GGUF`,
  `ggml-org/GLM-OCR-GGUF`, `AminiTech/Soma-1X-lite-GGUF`,
  `b-straub/LightOnOCR-3-1B-Historic-German-Handwriting`, `SalahALHaismawi/Nuqta-Arabic-OCR-0.8B-GGUF` and
  `OmgItsAmmer/urdu-nastaliq-ocr-qwen3vl-2b-GGUF`; for Tesseract's older Hebrew print,
  `HeOCR/heocr-tess-oldprint-r8b`; for the language
  models, Google's `google/gemma-4-E4B-it-qat-q4_0-gguf`, `google/gemma-4-E2B-it-qat-q4_0-gguf`,
  `google/gemma-4-12B-it-qat-q4_0-gguf`, `google/gemma-4-26B-A4B-it-qat-q4_0-gguf` and
  `google/gemma-4-31B-it-qat-q4_0-gguf`, `Sunbird/Sunflower-Qwen3.5-9B-GGUF`, `mradermacher/AfriqueQwen-8B-GGUF`,
  `bartowski/Qwen4-35B-A3B-GGUF`, and `ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF` (Mistral 5
  Nano, under the non-free Mistral 5 Ecosystem Open-Weight License, whose terms Settings states
  before you download);
  for search by meaning, `ggml-org/embeddinggemma-2-GGUF`, including its optional multimodal
  vision and audio projector `mmproj-embeddinggemma-2-Q8_0.gguf`). The download is checked against its
  size and SHA-256 before use, and nothing about the user is sent.
- **GitHub** (`raw.githubusercontent.com`), only when the user downloads Tesseract's data for a
  language, from the Tesseract project's own repository at a fixed version (older Hebrew print
  comes from Hugging Face, above). The download is
  checked against its size and SHA-256 before use, and nothing about the user is sent.
- **YouTube**, when a link is added: the app asks YouTube's public oEmbed service for the
  video's title. When the user plays a video in the review, YouTube's privacy-enhanced player
  (`youtube-nocookie.com`) loads inside the app; until then, opening a review contacts no one.
  On macOS and Linux, where YouTube's player does not play inside the app, it never loads: the review
  offers to open the video on YouTube in the browser instead.
- **A library's server**, only when the user pastes the address of a IIIF manifest in *Add
  from a digital library (IIIF)* (New job, or a project) and presses *Read the address*: the app
  asks that address for the manifest, then, from the addresses the manifest gives, the
  thumbnails of the pages shown, the image service's description (`info.json`) of the first
  page, and the pages the user chooses to fetch. Nothing of the user's is sent: no file, no
  text, no key. The library sees, as when its site is visited, the computer's IP address and
  which volume and pages are read; the requests name the app (`Kalamu/<version>`) and nothing
  else. The app asks only `https` addresses on the internet (an `http://` address is asked in
  `https` instead), never an address on the computer or the local network, whatever the
  manifest names (through a proxy too: a library's name is looked up on the computer before
  it is asked, and refused when it leads there), and at most three requests at a time. This is allowed in a project kept on
  this computer, since it sends none of the project's documents. The images are sent to no one,
  and are kept locally as described above under *What the app keeps on the computer*, and the
  image fetched, not its address, is what a model is later sent when the user starts a job on it.

These services receive ordinary request information, such as the computer's IP address. When a
proxy is set in the system's network settings, connections go through it, except those to a
server of the user's own at an address of this computer, which are made directly; Kalamu has no
proxy setting of its own, and keeps no proxy name or password.

## Running in the background

Kalamu does not start with the computer. When the user closes the window or quits during a
job, the app asks whether to keep the job running; if so, it stays in the notification area
(the menu bar on macOS, the tray on Linux where the desktop shows one) until the job ends or the
user quits. On macOS, closing the window
leaves the app open in the Dock, as Mac apps do, until the user quits it. Jobs waiting for a provider's batch resume when the app is next opened.

While a job runs, Kalamu, or `kalamu-cli` when it runs alone, asks the system to keep the computer
from going to sleep (a power request on Windows, a power assertion on macOS, a systemd inhibitor
lock on Linux, each naming Kalamu); the screen may still turn off. It asks nothing while a job only waits for a provider's batch, and lets the computer sleep
again once no job runs.

## Support link

Kalamu includes an optional *Buy me a coffee* link to the developer's page on Buy Me a Coffee
(`https://buymeacoffee.com/fmadore`); the Mac App Store build omits this link. Kalamu passes
that fixed URL to your default browser and nothing else: it sends no information about you or
your device and contacts no payment service itself. Anything entered on that page is between you
and Buy Me a Coffee under the
[Buy Me a Coffee privacy policy](https://buymeacoffee.com/privacy-policy). Supporting
development is optional and does not unlock additional features.

## Report a problem

The flag icon in each review header and *Report a problem* in Settings › About open GitHub's
public issue forms (`https://github.com/fmadore/Kalamu/issues/new/choose`) in your default
browser (for bugs, feedback, or offensive or harmful output). Kalamu passes only that address to
the browser: it sends no document, result, key, version, or other information itself. Anything
you write in the form, along with your GitHub account, is published on GitHub under the
[GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement);
the form reminds you not to paste confidential material.

## What the developer collects

Nothing. The developer operates no server, relay, account system, telemetry, advertising,
analytics, or crash-reporting service for Kalamu, and receives no files, results, keys, device
identifiers, or usage data from it. A problem reported through GitHub reaches the developer only
as you wrote it there.

## Third-party processing

Content sent to a provider is processed under the user's relationship with that provider:

- [Google Privacy Policy](https://policies.google.com/privacy), the
  [Gemini API terms](https://aistudio.google.com/docs/terms) and Google's
  [logs policy](https://aistudio.google.com/docs/logs-policy)
- [OpenAI Privacy Policy](https://openai.com/policies/privacy-policy/)
- [Anthropic Privacy Policy](https://www.anthropic.com/legal/privacy)
- [Mistral AI Privacy Policy](https://mistral.ai/terms/#privacy-policy)

Providers' rules on keeping inputs, and on using them for training, differ between free and
paid plans; check them before sending sensitive material.

A server of your own is not a provider Kalamu chose or has terms with. Content sent to it is
processed under the rules of whoever runs it: you, your institution or computing centre, a
colleague, or the service behind the address (OpenRouter's address, for one, reaches
OpenRouter under its own terms and your account there). Ask its owner how long it keeps
requests and who can read them. Model downloads are covered by the
[Hugging Face privacy policy](https://huggingface.co/privacy), models Ollama downloads from
ollama.com at your request by the [Ollama privacy policy](https://ollama.com/privacy), the
catalogue and Tesseract's
language data by the
[GitHub privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement),
and YouTube by the
[Google Privacy Policy](https://policies.google.com/privacy).

## Children

Kalamu is not directed at children, and the developer knowingly collects no personal information
from anyone.

## Changes to this policy

Material changes are published here with a new effective date. The policy that applies to a
given release is the one dated for it in the repository.

<details>
<summary>Previous versions of this policy</summary>

- **30 December 2026 (projects kept on this computer)**: a document of a project kept on this computer that
  is also in another project is no longer sent from there in a cross-interview synthesis, a preparation brief,
  an answer from the passages found, a dictionary proposal or the search by meaning, which versions up to
  2.3.0 could send, as the policy already said it would not be. What is kept of an answer asked for outside a
  job now says which model wrote it, and its version. A dictionary's list of names can be asked of a language
  model on this computer whatever its length.
- **30 December 2026 (reused passages)**: the passages a project's documents share are looked for on the
  computer. What the user says of one, with their note and the words of both documents, is kept in the job
  database and in project files. Nothing of this is sent.
- **30 December 2026**: adds Sunflower 9B, an offline language model that translates from
  and into African languages, downloaded when the user asks from a pinned repository on Hugging Face
  (`Sunbird/Sunflower-Qwen3.5-9B-GGUF`) and verified by size and SHA-256. It reads texts on the computer,
  and nothing is sent off it.
- **29 December 2026 (Gemini Transcribe 1)**: a recording without speaker labels is sent about 12 minutes at
  a time, as one with them is, rather than an hour, so few segments still go through the Gemini API Files
  service.
- **29 December 2026 (Omnilingual ASR)**: adds Omnilingual ASR 1B, a fourth offline transcription model,
  for the languages of West Africa and most others, downloaded when the user asks from a pinned
  repository on Hugging Face into `omnilingual-models` and verified by size and SHA-256. It runs inside
  Kalamu, and nothing is sent off the computer during transcription.
- **29 December 2026**: a translation is compared on the computer with the text it was made from, read
  again from its file; the passages the user finds right are kept in the job database and in project files.
  A subtitle file can be imported as a transcript, read on the computer and kept in the job database, with
  the path, name, size, fingerprint and length of the recording the user pairs with it. Nothing of this is
  sent.
- **28 December 2026**: when a project opens, Kalamu looks on the computer in the folders its documents came
  from, to say which files are new there, and keeps the paths, sizes, dates and some fingerprints of the files
  it met; a project keeps a record of the documents the user gave to a saved pipeline and of those left out;
  nothing of this is sent. *Extract bibliographic references* sends each page of a bibliography with the last
  reference the model read on the page before, and the pages the user chose in a file are kept with the job.
- **26 December 2026 (AfriqueQwen 8B)**: adds AfriqueQwen 8B, an offline language model for African
  languages, downloaded when the user asks from a pinned repository on Hugging Face
  (`mradermacher/AfriqueQwen-8B-GGUF`) and verified by size and SHA-256. It reads texts on the
  computer, and nothing is sent off it.
- **26 December 2026**: what `--allow-send` agrees to for the search by meaning ends with the command,
  also when the open app does its work, where it lasted until the app closed; `provenance.json` lists
  the files written with it, each with its fingerprint; a page fetched from a library is kept when the
  library changes the volume.
- **25 December 2026**: a server of the user's own on the internet is no longer asked anything when
  Settings › Ollama and other servers opens, on the page of a job whose pages failed, or for a
  diagnostics file; a server that does not say which version of a model it holds is no longer asked
  for its models to tell whether one changed; the trial of a model on such a server may send it a
  small invented page bundled with Kalamu, beside the picture and the texts it sent already.
- **24 December 2026**: a document's pseudonymised copy is sent under its title with the same
  replacements applied, and the `provenance.json` of its results names neither the original file,
  the document nor the project; a Word file's notes and text boxes are sent with its text; the logs
  and the diagnostics file can no longer hold a document's title or a stretch of an answer, which
  earlier versions could write there; a job deleted with `kalamu-cli` leaves the search index at
  once, and the vectors made of a picture or a recording are removed with its document; keeping a
  project on this computer also stops a job, or a preparation of the search by meaning, that is
  sending its documents, which earlier versions let finish; a job deleted while its batch was on
  its way to the provider has that batch stopped there, its record kept apart until then;
  `kalamu-cli` running alone also asks the system to keep the computer awake during a job, and
  what is piped to it while the app is open, a server's key included, is handed to the app over the
  same local channel as the command.
- **23 December 2026 (OCR models for one script)**: adds three offline OCR models, for handwritten
  German, printed Arabic and printed Urdu, and Tesseract data for older Hebrew print, each
  downloaded when the user asks from a pinned repository on Hugging Face and verified by size and
  SHA-256. They read pages on the computer, and nothing is sent off it.
- **23 December 2026 (GigaAM)**: adds GigaAM Multilingual v2, a third offline transcription model,
  downloaded from a pinned `handy-computer` repository on Hugging Face into `gigaam-models` and
  verified by size and SHA-256. It runs in the bundled `transcribe-helper`, and nothing is sent off
  the computer during transcription.
- **23 December 2026**: a translation can be given a glossary, whose terms found on a page are
  sent with that page; the translations written for a dictionary's entries, and the references
  matched by *Fill descriptions from Zotero*, are kept in the job database and in project files.
- **22 December 2026 (Mistral 5 Nano offline and Ollama suggestion)**: adds Mistral's
  `Mistral 5 Nano` (`ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF`, `MXFP4` + `mmproj-Q8_0`,
  ~55.2 GB, pinned by commit and verified by size and SHA-256, under the non-free Mistral 5
  Ecosystem Open-Weight License, stated before download) for offline multimodal analyses,
  tables of contents, corrections and translations on 96 GB+ workstations through Kalamu's
  loopback `llama-server` on `127.0.0.1` only; and adds `mistral-5-nano:95b-a7b` (text-only,
  Ollama 0.40.25+) to the suggested Ollama downloads list (`Download a model` /
  `kalamu-cli ollama pull`, downloaded by Ollama from `ollama.com`). Nothing is sent off the
  computer during inference.
- **22 December 2026 (search by meaning's texts in the warm `llama-server`)**: the offline
  embedding model reads a project's texts and the questions asked of them in the bundled
  `llama-server` on `127.0.0.1` only, kept loaded for a few minutes between two questions, where a
  separate bundled program read them from a temporary file on this computer before. That file is
  no longer written. Nothing is sent off the computer.
- **21 December 2026 (Nemotron 3.5 Decision 8B offline and Ollama suggestion)**:
  adds NVIDIA's `Nemotron 3.5 Decision 8B` (`ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF`,
  `Q4_K_M`, ~5.8 GB, single GGUF file, pinned by commit and verified by size and SHA-256, upstream
  permissive `OpenMDW-1.1` licence) for text-only offline quick decisions on 16 GB+ computers
  through Kalamu's loopback `llama-server` on `127.0.0.1` only; and adds `nemotron-3.5-decision:8b`
  to the suggested Ollama downloads list (`Download a model` / `kalamu-cli ollama pull`, downloaded
  by Ollama from `ollama.com`). Nothing is sent off the computer during inference.
- **19 December 2026 (LightOnOCR-3 4B, warm OCR `llama-server`, and Gemma 4 31B)**:
  adds `LightOnOCR-3 4B` (`prithivMLmods/LightOnOCR-3-4B-GGUF`, Apache 2.0, ~4.8 GB) for offline
  OCR and `Gemma 4 31B` (`google/gemma-4-31B-it-qat-q4_0-gguf`, Apache 2.0, ~18.9 GB) for offline
  analyses (both pinned by commit and verified by size and SHA-256), and runs offline OCR models
  inside Kalamu's warm loopback `llama-server` on `127.0.0.1` only (falling back to
  `llama-mtmd-cli` on Snapdragon Adreno OpenCL). Nothing is sent off the computer.
- **19 December 2026 (RAM-tiered offline language models, warm `llama-server`, and hardware usability guidance)**:
  adds three larger Apache 2.0 offline language models (`Gemma 4 12B` from `google/gemma-4-12B-it-qat-q4_0-gguf`,
  `Gemma 4 26B A4B` from `google/gemma-4-26B-A4B-it-qat-q4_0-gguf`, and `Qwen 4 35B A3B` from
  `bartowski/Qwen4-35B-A3B-GGUF`, all pinned by commit and verified by size and SHA-256) beside
  Gemma 4 E4B and E2B; runs all offline language models inside the bundled `llama-server` on
  loopback `127.0.0.1` only (per-start random bearer key, warm across pieces of a job); and reads
  local physical RAM and graphics-processor memory purely on this computer to show green, yellow,
  or red usability guidance in Settings and `kalamu-cli`. Nothing is sent off the computer during
  inference or hardware detection.
- **19 December 2026 (quick decisions on recordings, videos and YouTube links, plus d1-Omni-2B)**:
  quick decisions on Google's Gemini Decision 2 now also accept audio recordings (split at pauses
  into pieces of up to 20 minutes), video files (sent whole inline, up to 50 MB) and public
  YouTube links. Offline, Liquid AI's `d1-Omni-2B` (~2.2 GB, LFM Open License v1.0, pinned from
  `LiquidAI/d1-Omni-2B-GGUF` on Hugging Face) is offered beside `d1-2B` to answer quick decisions
  on audio recordings locally through `llama-server` on `127.0.0.1` only.
- **19 December 2026 (app and `kalamu-cli` together)**: while the desktop app is open, it listens
  strictly on this computer's loopback address (`127.0.0.1`, ephemeral port) and writes a
  per-launch random session token to `kalamu-ipc.json` inside the data folder (`0600` permissions
  on macOS and Linux; deleted on exit) so `kalamu-cli` can hand commands to the running app's
  engine. Nothing leaves the computer.
- **19 December 2026 (Gemini Transcribe 1 Files API for long segments)**: audio segments longer
  than 15 minutes (or larger than 15 MB) sent to Gemini Transcribe 1 are uploaded through the
  Gemini API Files service rather than sent inline, and deleted immediately once the answer
  returns (otherwise expiring after 48 hours on Google's side).
- **19 December 2026 (EmbeddingGemma 2 multimodal projector)**: adds the optional 555 MB vision
  and audio projector (`mmproj-embeddinggemma-2-Q8_0.gguf`) from the same pinned
  `ggml-org/embeddinggemma-2-GGUF` repository on Hugging Face, run locally through Kalamu's bundled
  `llama-server` on `127.0.0.1` only. Nothing is sent off the computer.
- **19 December 2026 (Soma-1X Lite offline OCR)**: adds Amini's Soma-1X Lite (2B, Apache 2.0,
  about 2.7 GB, downloaded on request from `AminiTech/Soma-1X-lite-GGUF` on Hugging Face at a
  pinned revision and verified by size and SHA-256) beside LightOnOCR-3 and GLM-OCR. Nothing is
  sent off the computer during OCR.
- **17 December 2026 (a decision model on your computer)**: a quick decision can run on Liquid
  AI's d1-2B, downloaded on request from Hugging Face: nothing is sent; Kalamu runs it through a
  program of its own that answers on this computer's own address only.
- **17 December 2026 (quick decisions on a server of your own)**: a quick decision can run on a
  decision model of a server you added (llama.cpp's server or Ollama): each text, picture or PDF
  page drawn as a picture goes to that server with your questions, and to no one else; the trial
  of such a model sends only an invented letter and a picture that ship with Kalamu.
- **17 December 2026 (sorting a quick decision's answers)**: keeping and setting aside a quick
  decision's files at a threshold, or by hand, sends nothing; the *Kept* and *Set aside* tags and
  a memo recording each sort applied (question, thresholds, counts, date, model, the documents
  decided) are kept in the job database on your computer.
- **17 December 2026**: adds quick decisions: with Gemini Decision 2, each picture, PDF page
  (as its picture, not its text layer) or text file is sent to Google's Decisions API with your
  closed questions, one request each, after the usual confirmation; the probabilities Google
  answers are kept in the job database. These requests cannot carry the setting that asks Google
  not to log them, and Google does not document whether it logs them. Question sets are kept on
  your computer.
- **16 December 2026 (a server reached through a tunnel)**: a server of your own at an address of
  this computer can be marked *This address leads to another computer (for example an SSH
  tunnel)*, in Settings or with `kalamu-cli servers add --another-computer`. Kalamu then treats it
  as a server on a network: it asks before sending your files there, asks again when the mark
  changes, and refuses it a project kept on this computer, for jobs and the search by meaning
  alike. *Download a model* stays offered for it, the download being made by the server's Ollama
  onto the server's disk. An optional memory figure for such a server is kept in `servers.json`
  and sent nowhere.
- **15 December 2026 (choice of graphics processor)**: on Windows and Linux, when the computer has
  more than one graphics processor the offline models can use, Settings › Offline models lets the
  user choose which one; the choice is kept in the settings by the name its driver gives it. The
  diagnostics file now lists every such graphics processor and the one chosen, where it named one.
  Nothing new is sent.
- **14 December 2026 (offline speaker diarisation)**: adds optional pure-Rust local speaker
  labelling (`pyannote-segmentation-3.0` + `wespeaker-voxceleb-resnet34-LM`, 33 MB total,
  downloaded on demand from pinned Hugging Face repositories into `diarisation-models` and
  verified by size and SHA-256) shared by Whisper and Cohere Transcribe 2. Nothing is sent off the
  computer during transcription or speaker labelling.
- **14 December 2026 (own-server audio transcription)**: adds OpenAI-style `/audio/transcriptions`
  support for servers of the user's own (`speaches`, `faster-whisper-server`, `whisper.cpp` server,
  `vLLM`, university gateways): speech models are tried with a half-second synthetic WAV clip
  generated in memory, and transcription jobs send audio segments (with optional language hint and
  up to 600 characters of *Names and words to spell*) directly to the server's address, subject to
  the same network confirmation and *Keep on this computer* refusal rules as other server tasks.
- **16 December 2026 (more of the app from the command line)**: `kalamu-cli` can now save, test
  and remove a provider's key in the system keychain, check for an updated model list, write the
  diagnostics file, and organise projects, settings, spending and storage on your computer, each
  as the app's Settings and Projects pages already did; and it can run a project's search by
  meaning, its theme synthesis and next-interview brief, workflow runs, add a server of your
  own, download offline models and Ollama's suggested models, and choose a second place for
  safety copies; and it can make the jobs the app's dialogs make (comparisons, an interview's
  analysis, a screening, a dictionary's proposals), fetch a volume from a library's IIIF address,
  and write QDA files and pseudonymised copies. No new recipient and nothing sent that the app's
  own pages do not send.
- **14 December 2026 (Cohere Transcribe 2)**: adds Cohere Transcribe 2 (Nano and 2B, downloaded
  from pinned `handy-computer` repositories on Hugging Face into `cohere-models` alongside
  Silero VAD, verified by size and SHA-256) as a second offline transcription engine running
  locally on the processor inside the bundled `transcribe-helper` executable. Nothing is sent
  off the computer during transcription.
- **14 December 2026 (corrected OCR with page images)**: *Correct existing text* can optionally send each page's rendered image alongside its OCR text when you tick *Send each page's image alongside its text* (or run the *Read and correct, keeping positions* workflow); this is disclosed before **Start** and in the workflow run summary, and frozen extraction snapshots keep per-page text positions (`page_regions`) and original source references locally in `jobs.sqlite` (and `.kalamu` project files) so corrected extractions can export ALTO XML, PAGE XML and searchable PDF.
- **13 December 2026 (second revision)**: reconciles the body of this policy with the
  13 December features — adds dedicated sections for cross-interview synthesis, next-interview
  preparation, pseudonymised-copy analyses and indirect-identifier checks (removing the earlier
  statement that pseudonymised copies are never kept or sent), speaker roles, fieldwork
  description fields and analytic memos; adds `kalamu-cli` (shared data folder lock and
  `KALAMU_<PROVIDER>_API_KEY` environment variable lookup); notes OpenAI-style `/api/v1/models`
  and `/props` discovery/identity requests (`llama-server`, LM Studio, Unsloth Studio); and adds
  Linux `whisper-vulkan`, GPU timing, packaging and uninstall details.
- **13 December 2026 (anthropological interview analysis, cross-case synthesis, memos, and pseudonymised snapshots)**:
  adds *Synthesise across interviews…* (sends selected theme quotations, speaker names, turn
  numbers and optional descriptions to the chosen model after consent and spending checks, or
  locally for an offline/local-server model; refused for cloud providers when *Keep on this
  computer* is enabled) and *Prepare next interview…* (sends covered theme counts, absent guide
  themes, and optional research question, guide text and leads typed by the user to the chosen
  model under the same rules); adds *Analyse this pseudonymised copy…* and *Check for indirect
  identifiers…* (freezes only the pseudonymised text copy with replacement tokens and pseudonymous
  speaker roles, omitted original path, still subject to *Keep on this computer*); adds speaker
  roles attached to transcriptions (sent inside analysis requests when set); and stores fieldwork
  description fields and analytic memos locally in SQLite and `.kalamu` project files (never sent
  unless explicitly included in an analysis prompt or exported to Markdown / `.qdpx`).
- **12 December 2026 (a project's photographs and files found again)**: a project file also
  holds the preparations of its photographed pages (turned, cropped, split), by the photograph's
  fingerprint, kept on the computer that opens it unless that computer has its own for the same
  page; *Find the files…* reads the files of a folder the user chooses, on the computer, to find
  a project's missing files by their fingerprints, and writes the paths of those found into the
  job database once confirmed. Nothing new is sent.
- **12 December 2026 (names left as written)**: the names the user leaves as written in a document's pseudonymised copy are now kept in the job database (and so in its safety copies), with the text they were chosen on, instead of only while the copy is open; never in a project file, a `provenance.json` or the dictionary's export, and deleted with the document or the project. Nothing new is sent.
- **12 December 2026**: says that on Linux too, as on macOS, YouTube's player never loads in the review; the video is opened on YouTube in the browser instead.
- **11 December 2026 (Linux)**: adds Linux: the data folder in `~/.local/share/kalamu` and the
  logs in `~/.local/state/kalamu`, keys in the desktop's keyring through the Secret Service and
  never in a file when none is open, the file that points to a moved data folder
  (`kalamu location.json`), the tray where the desktop shows one, and the computer kept awake
  through a systemd inhibitor lock. Nothing new is sent.
- **11 December 2026**: notes that Gemini Transcribe 1 receives *Names and words to spell* as custom vocabulary (up to 1,000 terms); documents that a comparison's frozen reference (`frozen_references` in `jobs.sqlite`) stays in the job database after the earlier job is deleted until the comparison (and any comparison made from it) is deleted; and links the Ollama privacy policy for models pulled from ollama.com.
- **10 December 2026 (Ollama without a terminal)**: Settings › Other servers asks Ollama's usual address on this computer for its version once when it opens, directly and never beyond the computer; a model Kalamu suggests can be downloaded by Ollama on this computer, from ollama.com, with Kalamu sending Ollama only the model's name.
- **10 December 2026**: a server of the user's own is also asked which models it has before a job on it starts, resumes or retries its failed pages, and on the page of such a job whose pages failed; and, as the job starts or resumes, which exact model it holds under the job's model name (Ollama's version, list of models and the model's settings), kept with each result in the job database and written into `provenance.json`. None of the user's material is in these requests. Ollama is also asked which models it holds in memory (`/api/ps`) after a model's trial, once in each run of a job and when a diagnostics file is saved, which then holds its version and those models (sizes, context), never the server's name or address; each answer's durations are kept with its result and summed in `provenance.json`; and a job's requests to a server on this computer ask it to keep the model loaded fifteen minutes (`keep_alive`), never a server on a network. And an embedding model of an Ollama server of the user's own can be chosen for a project's search by meaning: the project's corrected text and each query are sent to that server's address, with the confirmation asked per project for a server on a network (withdrawn when its address changes or it is removed) and none for one on this computer; the server's list of models is asked before each preparation and query; its trial sends one sentence bundled with Kalamu.
- **9 December 2026 (streamed answers)**: a server of the user's own at an address of this computer is asked directly, never through the proxy the system's network settings name.
- **9 December 2026**: adds the request each saved server of the user's own is sent when Settings › Other servers opens (its list of models, with its saved key if any, none of the user's material), to tell a model changed on the server since its trial.
- **8 December 2026**: lists `embedding-models` (`EmbeddingGemma 2`, `ggml-org/embeddinggemma-2-GGUF`) among the offline models and Hugging Face downloads, notes the monthly spending ceiling in `settings.json` and local-only Zotero bibliography import, and corrects two internal cross-references.
- **7 December 2026**: on macOS, YouTube's player no longer loads in the review, where YouTube refuses to play; the video is opened on YouTube in the browser instead.
- **4 December 2026 (before the release)**: a server's key is sent only to the address it was saved for, forgotten when the address changes, and Settings says before connecting when it would travel unencrypted; each file a Mistral batch uploads is recorded as it is uploaded, so one left by a refused batch or a crash is deleted too; an earlier copy at the second place that could not be removed is tried again; through a proxy, a library's name is looked up on the computer first and refused when it leads to the computer or the local network; a copy brought in from another folder takes the log of a database left open; moving the data folder points the paths the job database keeps at the new folder; says that each piece sent to a cloud provider goes with a name made from the file's name, as it always has.
- **2 December 2026 (Mistral's Voxtral)**: adds the names and words to spell sent to Mistral with each audio segment when transcribing with Voxtral, audio segments uploaded to the Mistral account's storage for a transcription in cheaper mode and deleted with the batch's other files, and the cache key (a hash) sent with analyses to Mistral.
- **2 December 2026 (OpenAI)**: adds the names and words to spell sent to OpenAI as keywords with a recording transcribed by GPT Transcribe, and the expiry Kalamu sets on OpenAI batch files (requests after seven days, answers and errors after 30), should they not be deleted.
- **2 December 2026 (Gemini's logs and batches)**: every Gemini text, page and transcription request, one by one or in a batch, now asks Google not to log it in the user's Google Cloud project (`store: false`), where logging is on by default for projects created from 26 October 2026 and kept up to 55 days; says that Google does not log embedding calls; and a Gemini batch, inline or not, is now deleted at Google once its answers are saved or it ends otherwise, after its files.
- **2 December 2026 (provider errors)**: the logs, and so the diagnostics file, keep the identifier a provider gives a request it failed, as the error's message ends; it names the request to the provider's support and holds nothing of the document.
- **2 December 2026 (asking a project a question)**: adds an answer written from the passages a search by meaning found: the question and up to twelve numbered passages (16,000 characters at most) sent to the model the user chooses, after the provider's confirmation, and nothing with a model on the computer or for a project kept on it; the answer and its verified quotations kept among the stored answers until *Clear unused results*; its cost in the record of spending.
- **2 December 2026 (the page before)**: adds records read with the page before: each page sent with, as text, the last entry the model read on the page before in the same document, and what the result, the export and `provenance.json` keep of it.
- **2 December 2026 (a second place for the copies)**: adds a second place for the job database's safety copies, off unless the user turns it on: the newest daily copy written into a folder the user chooses (`Kalamu safety copies` inside it), which a service that syncs that folder sends to its servers, one copy kept there, none while a project is kept on this computer, and `second-place.json`; and a copy opened from another folder, copied into `backups` and checked first (`jobs-brought-in-…`).
- **2 December 2026**: adds pseudonymised copies of a project's documents: the replacements the user gives the dictionary's entries, kept in the job database and in its safety copies, never in a project file, a `provenance.json` or the dictionary's export; the copy made on the computer each time and sent nowhere; its export as a text file and the replacement table's export, both where the user chooses.
- **2 December 2026 (photographs turned or cropped)**: adds the preparation of a photograph's pages (turned, cropped, split where two pages meet), kept in the job database for each photograph prepared by its SHA-256 and the page of the file, with the preparation; the photograph itself is never changed, and nothing new is sent: the page is sent as prepared instead of as photographed.
- **28 November 2026 (a library's address)**: adds reading a volume from a library's IIIF manifest address: what is asked of the library's server and what it learns (the computer's IP address and what is read, nothing of the user's), the addresses the app refuses, the images kept in the data folder (`libraries`) with `volume.json`, and the manifest's address and each page's canvas in `provenance.json`.
- **28 November 2026 (storage)**: adds Settings › General › *Storage* (what each part of the data folder takes, measured on the computer), moving the data folder (the copy, the old folder left, the file beside the usual folder that points to the new one, `move-at-next-launch.json` and `move-failed.json`), and deleted text overwritten in the job database, the search index and the vectors as it is deleted, while the safety copies keep it until replaced.
- **28 November 2026 (spending)**: adds the record of spending kept in the job database (each paid call's date, provider, model, job and project names, tokens and price, kept after the job or project is deleted, never in a project file and never sent), each job's ceiling and estimate, and the default ceiling kept in the settings.
- **28 November 2026 (limits and a lost connection)**: adds the request for a provider's list of models that a job paused for want of a connection sends now and then until the provider answers again (no file or text of the user's), the limit of requests a minute per provider kept in the settings, and the computer kept from sleeping while a job runs.
- **28 November 2026 (projects kept on this computer)**: adds projects kept on this computer: nothing of such a project is sent to a cloud provider or a server on a network, whatever was confirmed before; the setting and its date are kept in the job database, in `provenance.json` and in a project saved to a file.
- **28 November 2026**: adds the diagnostics file saved from Settings › About (what it holds, how each log line is cut down, and that the app sends it nowhere), and says what `panic.log` holds and that it is renamed `panic.log.old` past 512 KB.
- **26 November 2026**: adds servers of the user's own (Ollama, or a server that speaks like OpenAI's) added in Settings by their address: what is sent there and to whom, the confirmation asked for an address on a network and not for one on this computer, unencrypted `http://` addresses, the small requests that find a server and try its models (none of them carrying the user's material), keys for such servers in the system's keychain, `servers.json`, and the server's name and address in `provenance.json` and in the logs when it fails.
- **25 November 2026 (copies of the job database)**: adds the `backups` folder: a daily copy of the job database and one before each update, kept few and skipped when the disk would be left with less than 1 GB free, and a damaged database moved there instead of being left in place.
- **25 November 2026**: deleting a project opened from a `.kalamu` file now removes the original files copied in for it (`originals`), and the copy of an older project file brought up to date is made in the app's data folder (`project-file-scratch`) instead of the system's temporary folder; what a crash left in either is removed at the next start; and the logs record failures in the interface (the error's name, its message without what it quotes, and its place in Kalamu's code).
- **23 November 2026**: records paths and SHA-256 fingerprints of exported table files (`exports.json`) so re-exporting never overwrites user-modified files.
- **20 November 2026**: adds screening project documents against a research question, multi-part interview analysis, custom interview themes/guides, and saving projects to portable `.kalamu` files.
- **19 November 2026**: adds interview analysis from transcripts (sending transcript text, speaker names, timestamps, and research context to the chosen provider).
- **18 November 2026**: adds search by meaning and the project document map, model-assisted correction of selected passages, user-drawn scan regions and region re-reading, uploading large Gemini batches as files (deleted afterwards), and storing items set aside from *What to check*.
- **17 November 2026**: adds storing review-list notes, random-sample seeds and sizes, exporting the review list, and deleting finished Anthropic Claude batches.
- **15 November 2026**: adds deleting OpenAI and Mistral batch files from account storage once answers are saved locally.
- **11 November 2026**: adds text translation (sending text to the chosen provider in the same way as text correction).
- **10 November 2026**: adds `offline-scratch` temporary files, resumable `.part` model downloads, GitHub-release update notices from the existing catalogue file, preserving unreadable settings as `settings.json.bad`, 30-day log retention, and *Clear unused results*.
- **7 November 2026**: adds offline language models (Google Gemma 4 downloaded from Hugging Face).
- **6 November 2026** (version 1.5.0): adds offline OCR vision models.
- **4 November 2026 (second revision, version 1.4.1)**: adds per-provider first-use confirmation, Mac App Store security-scoped bookmarks (`grants.json`) and container paths, and notes file paths in logs.
- **4 November 2026 (first revision, version 1.4.0)**: adds offline text extraction with Tesseract.
- **3 November 2026 (version 1.3.0)**: adds the local project search index (`search.sqlite`).
- **2 November 2026 (four revisions, including version 1.2.0)**: adds macOS coverage, renames the data folder from the bundle identifier to `Kalamu Data`, and adds frozen item pages (`snapshots`).
- **1 November 2026**: adds dictionary merge proposals and projects/workflows.
- **30 October 2026** (version 1.0.0): initial Microsoft Store release policy.

</details>

## Contact

For privacy questions, open an issue at <https://github.com/fmadore/Kalamu/issues> or use
the support contact shown on the Store listing.
