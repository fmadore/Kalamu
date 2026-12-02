# 2026-12-02 · The providers' release notes watched for the calls Kalamu makes

## Context

Kalamu speaks to Anthropic, OpenAI, Google and Mistral with its own requests (`reqwest` and
`serde_json` in `crates/providers`), not through their software libraries, so Dependabot has
nothing to update when a provider changes its interface: no version of theirs is written in a
manifest. The [model watch](2026-12-01-model-watch.md) follows models and prices; the weekly
[live check](2026-11-25-scheduled-live-check.md) notices a request only once it fails. Neither
sees an announced change before it breaks anything: a version header superseded, a field
deprecated, a size limit raised, a request form a model no longer documents, a better way the
provider now recommends.

On 2 December the four providers' modules were audited by hand against their current
documentation and release notes. Most of what was found came from the release notes of the
weeks before (Anthropic's refusal fallback opened to Fable and its 128 MB request limit, Google
logging requests by default from 26 October and moving its documentation, Gemini 4 Argon
routed to Carbon from 15 December, Mistral's batched transcription and its `return_language`).
Reading the notes every day finds such entries the day they appear; an audit finds them weeks
later.

All four publish their notes on a public page that needs no key. Three serve it as Markdown
(Anthropic's and OpenAI's with a `.md` address, Google's as it is); Mistral's page is HTML whose
entries, with their text, sit in the data the page carries for its script. None publishes a
machine-readable list of changes, and none of the specifications is published at an address
that stays put (Google's discovery document aside, which covers Gemini alone).

## Decision

- **A fourth check in `model-watch.yml`, on the same terms**: daily, reports and never edits,
  findings in the same issue. The pages are read by `watch.py fetch-notes` in the `check` job,
  which holds no key; `report` reads what it wrote, with no network.
- **Each page cut into dated entries** by `notes.py`: under a dated heading, one entry per
  bullet (Anthropic, Google) or per dated section with its tags (OpenAI, whose headings give the
  month's year once and the day under it); Mistral's entries from the page's data, by their
  title and the date their slug starts with, each once.
- **What an entry is matched against**, per provider in `scripts/model-watch/api.json`: the
  endpoints, headers and fields Kalamu sends, written as the notes write them (`sends`; a
  camelCase field also matches its snake_case spelling, since Google's notes write
  `thinking_level`), the features it relies on (`words`), and every catalogued model's id and
  name. A term matches whole, case aside. An entry that speaks of a deprecation, a retirement,
  a sunset, a shutdown or a breaking change is reported whatever it names: a change that
  refuses requests may not name the field it refuses.
- **`sends` held to the code by a test**: each term must appear in the provider's module, its
  folder or the shared `http.rs`, `batch.rs` and `embed.rs` (`v1/x` looked for as `/x`). A field
  Kalamu stops sending fails the test until it is taken out of `api.json`; one it starts sending
  is added in the same pull request, by the author's care, as the test cannot see a field
  missing. The tests' workflow now runs on every change under `crates/providers/src/`.
- **Read once, then closed by a date.** Entries after the provider's `read_through` are
  findings (to look at); after reading them against the code, the maintainer sets
  `read_through` to the newest entry's day. The four start at 1 December, the day before the
  audit, so an entry added later on 2 December is still seen. Keys are the provider, the day
  and a digest of the entry's first words, so an entry reworded is reported again.
- **A blind check is a finding.** A page that loads and yields no dated entry has changed its
  layout: to look at. One whose newest entry is older than 120 days may have moved: to look at.
  A page not reached is read in the summary only, as a list not read is.
- **The pages' text is untrusted.** It goes into a public issue: a finding quotes at most a
  sentence of the entry, as plain text, with links reduced to their words, addresses and
  markup taken out and every `@` made inert, so a page cannot mention anyone or add a link.
  The link given is the provider's page, from `api.json`, with Google's anchor for the day.
- Weighed and left: following the providers' SDK releases on GitHub (generated from the
  specifications, so every new field shows, but most concern languages and features Kalamu
  does not use, and the notes say the same sooner); comparing the fields sent with Google's
  discovery document (Gemini alone, and it says nothing of deprecations the notes announce);
  matching only deprecation words (the audit's most useful findings were additions: a limit
  raised, a fallback opened, a parameter documented).

## Consequences

- On the day it was written, read through 1 December, the pages give one finding: Google's
  Gemini 4 Live entry of 2 December, which names `thinking_level`. Over the month before, the
  same reading gives thirty, a month's worth that the audit read by hand.
- The notes of Anthropic and Google are long and frequent; most entries name nothing Kalamu
  sends and are counted in the summary, not reported. A term that turns out to match too often
  is narrowed in `api.json`.
- A new parser is needed when a provider changes the layout of its page; the check says so the
  next day rather than going quiet. Small invented pages in each layout are the tests'
  fixtures (`fixtures/notes/`).
- What the app sends, to whom and what it keeps are unchanged: this is a developer's check that
  reads public pages, so `docs/privacy.md` needs no change.
