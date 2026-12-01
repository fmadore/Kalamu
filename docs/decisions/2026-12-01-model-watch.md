# 2026-12-01 · The model list watched against the providers and the calendar

## Context

Every installed copy downloads the model list (`crates/catalog/catalog.json`) from `main`, so
its prices are every researcher's estimates and its models what New job offers
([decision](2026-11-25-model-list-checked.md)). Nothing checked that list against the world. On
1 December 2026 Google's introductory prices for Gemini 4 Carbon and Argon ended and doubled
($2 / $10 to $4 / $20 per million tokens). The list's own notes said so ("Introductory price
until 2026-11-30, then $4 / $20."), and the [successors decision](2026-11-11-model-successors.md)
had said the entries would be updated on that date, yet nobody noticed until the maintainer
asked: every estimate for those two models was half the bill from that day. The same kind of
note waits on Gemini 3.8 Flash ("until 2026-12-31").

The checks of 25 November test the list's sense (`checks.rs`), the releases that read it
(`catalog.yml`) and the providers' interfaces with real calls once a week (`live.yml`), but
not whether a price, a model or a retirement has moved since the list was written. No provider
publishes its prices through an interface; each publishes its models through a free list call.

## Decision

- **A daily workflow, `model-watch.yml`, that reports and never edits.** It runs every day at
  05:41 UTC and by hand, on `main` only. It never changes `catalog.json` and opens no pull
  request: a finding is confirmed on the provider's own page and the list is changed by hand,
  as before. Daily rather than weekly because a dated note matters on its day (a weekly run
  would have seen 1 December up to six days late), the providers' list calls and the public
  price lists cost nothing, and the issue notifies only when the findings change (below). A
  weekly key run with a daily date check was weighed: it saves nothing worth having and splits
  one report in two.
- **Three checks, one script.** `scripts/model-watch/watch.py` (Python 3, standard library
  only, as the runner has it) with its comparing in `analysis.py`, which does no I/O:
  - *The list's dated notes.* A date in a model's `pricing.note` (`2026-11-30`, `1 January
    2027`, `January 1, 2027`) is read with the word before it: after `until` the change is the
    next day. From 14 days before that day it is a warning; from the day on, while the note is
    still there, it is *due*. This alone would have caught 1 December.
  - *The providers' own lists*, with the keys of the `live` environment: Gemini's
    `v1beta/models` (paged, the key in `x-goog-api-key`), OpenAI's, Anthropic's (paged, the
    version the app sends) and Mistral's `v1/models`. A catalogued model, embedding model
    included, that the provider no longer lists is *due* (a model marked `retired` is expected
    to be gone; an alias's old id is not looked for). A retirement the provider announces
    (OpenAI's `shutdown_date`, Anthropic's `lifecycle` and `retires_at`, Mistral's
    `deprecation` and its replacement) warns when the catalogue neither marks the model
    deprecated nor gives it a successor, and again from 30 days before the day, *due* after
    it. A listed model the catalogue does not name is reported as new unless
    `scripts/model-watch/known.json` names it or matches it: ids already looked at and
    declined, each with its reason, and patterns for families Kalamu has no task for (speech
    synthesis, images, video, moderation, live conversation, code agents), none of which can
    hide a model the catalogue names or a transcription model. A dated snapshot of a known id
    (`-2026-11-12`, `-001`) and a Mistral alias of one are not new. The account's fine-tuned
    models are dropped before anything is written.
  - *Prices beside two public lists*: OpenRouter's `api/v1/models` and LiteLLM's
    `model_prices_and_context_window.json`, both read without a key. Input, output and
    cached-input prices per million tokens are compared, and embedding prices with LiteLLM's;
    models priced per minute or per page are not compared. A catalogue id is looked up under
    one exact id per list (`google/<id>`, `gemini/<id>` and so on, LiteLLM's entry also
    naming the same provider), or the id `scripts/model-watch/mapping.json` gives where the
    names differ (OpenRouter writes Claude's versions with a dot), or not at all where the
    mapping says the list does not carry it (Z.ai's and DeepSeek's models as Mistral serves
    them, whose OpenRouter entries are other hosts' prices). A model not found is listed as
    unmatched, never guessed. A difference beyond 1 % or $0.005 is reported *to confirm on the
    provider's page*, with that page's link. A third-party figure is a signal and nothing
    more: never treated as the price, never written into the catalogue. A difference that is
    the list's own (a blended or tiered figure) is recorded in known.json's `prices` with its
    figure and not reported again until the figure moves. Either list's retirement date
    (OpenRouter's `expiration_date`, LiteLLM's `deprecation_date`) counts as the providers'
    do, which covers Gemini, whose list carries none.
- **The keys stay where `live.yml` keeps them.** The same four secrets of the `live`
  environment, which admits only `main`, and no `pull_request` trigger. `lists`, the only job
  that sees them, checks out `scripts/model-watch` alone and runs that one script: no install,
  no build, a read-only token. Each key goes into a request's headers, never an address, and
  the script prints a count of models or a status; an error is reduced to its status or the
  kind of network failure, with any key the script holds or anything shaped like one taken
  out. It hands on only the models' ids, names and dates. `check` has no key: it reads the
  public price lists, compares and writes the job summary, and reads the open issue with
  `issues: read`. `report` has `issues: write`, no secret, and runs `gh` and `jq` only. The
  script's tests run without keys in `model-watch-tests.yml`, on pull requests that touch the
  script, the catalogue, the Anthropic module or either workflow.
- **One issue, *Model list: changes to check*, and notifications only for news.** A finding
  *due* or to look at opens it. A list not read for want of a key or after a passing failure,
  a public list not reached and an unmatched id are read in the summary only; a key refused
  (401, 403) is reported. While the issue is open, each run replaces its description with the
  current findings, which notifies no one, and the description records the findings' keys in
  a hidden comment. A run whose findings differ from those keys also comments, saying what is
  new and what is gone. Keys hold no count of days, so a note's countdown is not news, but its
  passing from *soon* to *due* is. The first run that finds nothing comments and closes it.
  The job summary has the full report every run, with every price compared.
- **The first run reports a baseline, not a flood.** No list could be read when this was
  written, so `known.json` holds the patterns but no ids, and each provider's `seeded_on` is
  empty. Until it is set, a provider's unknown ids are one finding, and the summary and the
  issue hold them as a ready-to-paste JSON block (also the run's `model-watch-report`
  artifact, `known-additions.json`). The maintainer reads it once, moves the ids to decline
  into `known.json` with their reasons and sets `seeded_on`; from then on each new id is its
  own finding.

## Consequences

- On the day it was written, run on the public lists alone, the report shows Carbon's and
  Argon's notes *due* and their prices at $4 / $20 in both lists, against $2 / $10 in the
  catalogue; and OpenRouter's Gemini 3.8 Flash at $0.825 / $4.125 against $0.75 / $3.75 in the
  catalogue and LiteLLM, which is OpenRouter's to explain or Google's to confirm. The
  providers' lists have not yet been read: the first run on `main` is the first.
- The first run needs the maintainer twice: the `live` environment's secrets (already set up
  for `live.yml`), and seeding `known.json` from the first report's block. Keys made for the
  live check suffice; list calls need no spending limit, and none is spent.
- Each run records a deployment to the `live` environment, every day.
- `mapping.json` and `known.json` are kept with the catalogue: a new model whose third-party
  id differs gets an entry, and a test fails when either names a model the catalogue does not
  have or declines one it does. The Anthropic version the script sends is held to the app's by
  a test.
- The workflow cannot see a price that changed without a dated note and without either public
  list following, nor a model a provider serves but does not list for the key; the providers'
  pricing and deprecation pages, linked from each report, stay the source.
- What the app sends, to whom, and what it keeps are unchanged: this is a developer's check
  with the maintainer's keys, so `docs/privacy.md` needs no change.
