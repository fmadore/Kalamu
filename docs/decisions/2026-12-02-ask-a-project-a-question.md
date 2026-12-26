# 2026-12-02 · Ask a project a question, first increment: a short answer made only of the passages found

## Context

A researcher who has searched a project by meaning reads a list of passages; to learn what they
say together about the question, they read them all and write the answer themselves
([#323](https://github.com/fmadore/Kalamu/issues/323)). Screening
([20 November](2026-11-20-research-question-screening.md)) reads every chosen document against a
question and gives a verdict per document; between the two there was no way to get a few
sentences that draw the passages together. The specification said of the search by meaning
"No answer, summary or chat".

What the code held on 2 December:

- **The search by meaning** ([18 November](2026-11-18-search-by-meaning-map-passage-correction-added-items.md)):
  `Meaning::search` embeds the question once through the engine (consented to, retried,
  costed in `EmbeddingLog` and the ledger), and `kalamu_search` ranks every current stretch of
  about 1,200 characters, listing up to 50 documents by their best stretch with three passages
  each, every passage opening the review where it begins (`Hit`). The interface receives the
  passages' opening words only, never their whole text.
- **Answers that quote the text** ([19 November](2026-11-19-interview-analysis-design.md),
  [20 November](2026-11-20-research-question-screening.md)): `FieldKind::Cited`, whose entries
  carry quotations given as a numbered turn and the words; `cited::place` looks for the words
  in that turn, then in the nearest that holds them, forgiving only what a model changes when it
  copies (`snapshot::forgiving`), and copies where they stand from the text, never from the
  model. Every provider already answers a cited field through its structured output
  (`providers/tests/screening.rs`).
- **Requests outside a job** ([`asked.rs`](../../crates/engine/src/asked.rs)): a passage
  corrected or a region read again from the review is recorded before and after its call in a
  table of its own, but belongs to a job: its cost and a billed refusal are charged to the job's
  piece. A question has no job.
- **Spending** ([28 November](2026-11-28-spending.md)): the ledger takes lines with a project
  and no job (the search by meaning's runs and questions); the monthly ceiling holds every paid
  call once the month's lines reach it; a job's ceiling is a job's.
- **A project kept on this computer** ([28 November](2026-11-28-a-project-kept-on-this-computer.md)):
  `Meaning::ready` refuses the search's calls off the computer for it.

The reference projects run batch pipelines over whole documents; they hold no answer written
from passages found by a search to port. What this needs of them (the quotation check) was
ported with the interview analysis.

Architecture checkpoint, as the issue asks: this is the first model call whose input is
passages chosen by a search rather than a document. It fits the crates as they are: `search`
chooses and holds the passages and never calls a model; `core` holds the answer's fields, the
numbered text and the check, with no I/O; `engine` makes the call; nothing new depends on
anything new.

## Decision

### Where it is asked: the search by meaning, one named control

- **Under the results of a search by meaning**, once it listed passages: one button, *Write an
  answer from these passages*. Nothing is shown or sent before it is pressed; a search by words,
  and a search by meaning that is never asked for an answer, behave exactly as before. It opens
  a panel in place (not a dialog, not a chat window): what will be sent and to whom, the model,
  the cost, and *Write the answer*.
- **One question, one answer.** The question is the one just searched; the answer is written
  from the passages that search listed. No follow-up remembers the last answer; a new question
  is a new search. Searching again closes the panel and its answer, which no longer matches the
  passages listed.
- The engine keeps the last search by meaning of each project in memory, with the passages it
  would send, and answers only a question equal to that search's (`meaning.search_first`
  otherwise). The interface never sends a passage's text: what is sent is what the search
  chose, read from the text as the review shows it. *Since 26 December 2026* a search is known by
  an identifier, not by its question, and a project's last eight are kept ([decision](2026-12-26-eleven-more-faults-and-large-projects.md)).

### Which passages are sent

- **The twelve stretches closest to the question** among those the search listed, closest
  first, numbered 1 to 12, and never more than 16,000 characters in all (a stretch that would
  pass it ends the list). With stretches of about 1,200 characters, that is about 14,000
  characters, so every model offered reads them at once and the cost is bounded. Taken across
  documents by closeness, not three of the first document then three of the next: a document
  whose passages are all close gives several, as the ranking says it should.
- Each is sent as `[n]` and its words, nothing else: no file name, document title, project name
  or place. The places stay on this computer and are shown with the answer.
- The panel says before sending how many passages, from how many documents, and how many
  characters go, to which provider, and the estimated cost; and, as the search already does,
  that passages not listed (text not prepared, corrected since, or simply not close enough) are
  not read.

### The answer's shape

- **Fields every provider fills by structured output**, a schema the engine builds (not a
  preset, so it is not offered in New job or Prompts): `answered`, a choice (*yes*, *no*), and
  `sentences`, a cited field of at most eight entries, each one `sentence` (text) and its
  quotations (`turn` and `words`, as any cited field). The instructions say: answer from the
  numbered passages only, never from what the model knows; a few sentences in the language of
  the question; each sentence with one to three quotations copied word for word from the
  passages it rests on; when the passages do not answer, `answered` is *no* and no sentence is
  written.
- **Every quotation checked against the passages**, by `cited::place` over a text made of the
  passages, one turn and one part each: found in the passage it names, else in the nearest that
  holds it, and then shown under that passage's number, since where words stand is read from
  the text and never from the model. A quotation found nowhere is left out and counted.
- **A sentence with no quotation found is never shown as part of the answer, nor dropped
  silently**: it is listed apart, under *Sentences that could not be checked*, with a line
  saying the model wrote it without words that could be found in the passages and that it
  should not be relied on.
- **"The passages found do not answer this question"** is an answer in its own right: shown
  when the model answers *no*, with nothing invented, and with what to try next (other words, a
  search by words, or *Which of these speak of my question?* to have every document read).
- Each checked quotation opens the review on its own words (a `Hit` made from where the words
  stand in the piece's text, as a passage's does); each numbered passage opens the review where
  it begins.

### Which models may answer

The models the catalogue says do an analysis and the provider takes text for
(`model.does(Task::Analysis)` and the provider's accepted inputs), as New job offers them for an
analysis: the interface lists them with the same rule (`modelsFor` for `analysis`, text in), and
the engine checks it again before sending (`meaning.cannot_answer`). Never a provider's or a
model's name. A retired model is refused. The reasoning level is the catalogue's suggestion for
an analysis, settled as a job's would be.

### Consent

The passages go to the answering provider, which may not be the one that embedded the text: an
answer is new work for that provider. So it asks the consent every job asks
(`askConsent`, `require_agreed` in the shell): the first time a provider is sent anything, the
researcher is told what is sent and agrees, and the shell refuses `meaning_answer` without it.
The search by meaning's own consent (sending the project's text for embedding) is not taken
for it. A model on this computer, or a server of the researcher's own on it, is never asked
about.

### Spending

- **A ledger line of a new kind, `answer`**, with the project, no job, the model's tokens and its
  price, written in the same place the answer is stored. An answer the provider billed and the
  engine could not read (a broken or cut-off answer) writes a `refused` line with the project,
  and no charge row, which needs a job. An answer taken from the cache writes nothing.
- **The month's ceiling** applies: once the ledger's lines of the month reach it, an answer is
  refused before anything is sent (`spending.month_ceiling`), as every job pauses then. **A
  job's ceiling** does not: there is no job, and the call is one, bounded by what is sent
  (16,000 characters at most) and shown before it goes.
- The SQL kind is text: no migration.

### A project kept on this computer

Refused in the engine, before anything is sent, when the answering provider's `reach()` is not
`ThisComputer` and the project is kept (`MeaningError::KeptHere`), whatever was agreed before;
offered models on this computer only, as everywhere (`catalogFor`). A test in
`engine/src/tests/kept.rs`.

### Kept or not

**Shown and copyable, not stored as a project's answer in this increment**, but stored in the
simplest resumable way the engine already offers: the result cache. The model's answer, its
quotations already checked and placed, is kept under a key made of the model, the instructions,
the question and the numbered passages (`CacheKey::project_answer`), so asking the same question
again over the same passages with the same model shows the same answer at no cost, after a
restart too; and its cost is in the ledger. *Copy the answer* copies the sentences with their
numbers and the passages beneath with their document, page or time and the words quoted.

Why not kept with the project now: a kept answer needs a list of answers in the project, their
export, and an answer marked out of date when a document it quotes is corrected. Each is the
issue's second increment, and the cache already makes the first one resumable and costed.
Before the call nothing is recorded: one call of a few seconds, stopped by a quit, is sent again
when asked again, as the search's own question is. *Stop waiting* stops waiting; an answer that
still comes is stored, and asking again costs nothing.

### What the interface says

- Before sending: who receives what (*your question and the N passages closest to it, numbered;
  nothing else from the documents*), the model and the cost.
- With every answer, above it: *Written only from the N passages below, not from every document
  of the project, nor from what the model knows. Kalamu checked that each quotation stands word
  for word in its passage.* The search's coverage stays shown above the answer.
- The words "RAG", "retrieval" or "LLM" appear nowhere. The search's lede no longer says "no
  answer": it says an answer is written only when asked for.

## Consequences

- A project's passages can leave the computer for a new purpose, to the provider chosen for the
  answer, after the provider's consent: `docs/privacy.md` says so, dated 2 December 2026.
- The specification's "No answer, summary or chat" becomes "no chat, and no answer without its
  passages"; the roadmap, README and Store listing are the maintainer's to update.
- Three commands (`meaning_answer_estimate`, `meaning_answer`, `cancel_meaning_answer`), one
  ledger kind (`answer`), no migration, no new dependency.
- `search` gains a function that returns the passages a search would send with their text, so
  the interface still receives only their opening words.

## What is left

- **Kept and exported** (the issue's second increment): answers kept with the project with their
  question, model, date, passages and cost; listed and exported as the memo and quotations table
  analyses write; marked out of date after a correction to a document they quote.
- **Words as well as meaning**: passages from the search by words, so a project never prepared
  for the search by meaning can be asked.
- The researcher's correction of an answer, as a layer above it.
- Which passages are sent chosen by the researcher (a passage left out, another added); a choice
  of how many.
- An evaluation on a set of questions with known answers, known absences and answers in
  documents the search did not rank, reporting unsupported sentences and missed passages, as the
  issue asks; the tests here cover French and Arabic text, repeated wording at two places, a
  quotation from a passage other than the one named, and a stop mid-call, with a pretend model.
- The thinking a model does is not in the estimate, which counts what is read and an answer of
  about 800 tokens.
