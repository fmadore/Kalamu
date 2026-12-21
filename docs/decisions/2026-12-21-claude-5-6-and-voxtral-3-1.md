# 2026-12-21 · Claude Opus 5.6, Claude Sonnet 5.6 and Voxtral 3.1

## Context

Checked on the providers' pages on 21 December 2026.

**Anthropic** ([models](https://platform.claude.com/docs/en/about-claude/models/overview),
[prices](https://platform.claude.com/docs/en/about-claude/pricing),
[retirements](https://platform.claude.com/docs/en/about-claude/model-deprecations)) serves
`claude-opus-5-6` and `claude-sonnet-5-6` at the prices of the 5.5 models ($4 / $20 and $2 / $10
per million tokens, the same cache and batch prices), with the same window of a million tokens and
answers of up to 128,000. What differs for Kalamu:

- Sonnet's default thinking level is `medium`, as Opus's already was; it was `high` in 5.5.
- An answer asked for in a form may stop with `schema_enforcement_failed`, over HTTP 200, billed.
- Opus 5.6 needs Anthropic's 30-day retention: an organisation with zero data retention gets an
  error unless Anthropic has authorised it. A usual account is not concerned.

The 5.5 models stay served, until September 2027 at the earliest.

**Mistral** ([release note](https://docs.mistral.ai/resources/release-notes/2026-12-21-voxtral-3-1-audio-family),
[prices](https://docs.mistral.ai/inference/pricing)) released Voxtral Small Transcribe 3.1 and
Voxtral Mini Transcribe 3.1 in public preview: the request, limits and prices of Voxtral 3 ($0.004
and $0.0035 a minute), 54 languages instead of 53. The note calls them an upgrade; it does not
say that Voxtral 3 is replaced, nor deprecate it.

## Decision

- **Add the four models** to the catalogue (revision 31). Claude Sonnet 5.6 and Voxtral Small
  Transcribe 3.1 take over as their provider's usual model, and Voxtral Small Transcribe 3.1 as a
  recommended one, from the models they follow.
- **Name each the successor of the one it follows**, which stays in the catalogue with its name and
  prices for the jobs, comparisons and pipelines that use it, and is no longer offered in New job.
  For Voxtral this goes one step past Mistral's words: same family, same price, same request, and
  a point release presented as an upgrade. If Mistral says otherwise, or 3.1 leaves preview for
  something else, removing the two `successor` lines offers Voxtral 3 again.
- **`schema_enforcement_failed` is an answer that did not fit**, asked for again with its cost
  counted, as when Kalamu's own check of an analysis fails.
- **Not used**: Voxtral 3.1's `languages` field (two to five candidate languages). It cannot be
  sent with `language` and refuses some languages; New job keeps saying that Voxtral takes one.
  Its live transcription and speech synthesis models are outside what Kalamu does.
- **`latest_version` is 2.1.0**, published the same day, so copies from the releases page say so.

## Consequences

No live call was made: the four models are added from the providers' documentation, and the live
check's plans now name them. A saved pipeline keeps the model it names until the researcher changes
it.
