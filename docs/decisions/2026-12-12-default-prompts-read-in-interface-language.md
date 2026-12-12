# 2026-12-12 · The default prompts read in the interface language

Extends [2026-11-20 · The default prompts' fields in the interface language](2026-11-20-default-fields-interface-language.md).

## Context

Since 2026-11-20 a default prompt's name, description and fields are shown in the interface
language, word for word against the shipped English; its text (the instructions, the request
sent with each page or document, a table of contents' instructions for combining the pages)
stayed in English, and Prompts showed everything as stored. A French-speaking researcher with
little English could not easily read what a default asks the model, nor judge whether to adapt
it (#435).

Sending the prompt in the interface language was considered and set aside: the same default on
the same source would give different results, cost and `provenance.json` depending on a display
setting; the prompt is part of the cache key, so a re-run would pay again; a French prompt pulls
models towards French answers (an analysis of an English source answered in French, a
transcription drifting into translation), small local models most of all; the choice values
and marks the model must write are stored in English; and each default is tuned, so each
language's version would need its own evaluation, not only a translation.

## Decision

- **Read only, in Prompts.** For a default whose instructions, request and instructions for
  combining are, word for word, the shipped English, Prompts shows the translation in place of
  the English, in read-only boxes, under a note: *Translation for reading. The model receives
  this prompt in English, as stored.* **Show the original** puts the English back, editable,
  and **Show the translation** returns. The English is the only text edited, saved and sent: an
  edit made to the original makes the text no longer the shipped one, and the translation
  disappears. An edited default and the researcher's own prompts are shown as stored, as for
  the fields. Prompts still shows the fields as stored (2026-11-20): they are edited there.
- **What the model writes stays in English.** The marks the prompts ask for (`[illegible]`,
  `[BLANK PAGE]`, `Speaker 1`, `Continued: `), the choice values a prompt quotes ("The
  researcher's guide", **Relevant**, Other) and the worked examples of output (a column of a
  newspaper rejoined, a transcript's turns) are left as the English writes them, so the reader
  sees exactly what the model is asked to produce. `{languages}` and `{speakers}` are kept where
  they stand.
- **The shipped texts come from Rust, as the fields do.** A test in the prompts crate writes
  every default's texts to `src/lib/i18n/defaultPrompts.json` (the dictionary's prompt
  included: Prompts shows it), and CI checks the file is committed. The French texts live in
  `fr.ts` under the catalogue's `presets`, by preset id, as `prompt`: the instructions and the
  instructions for combining in Markdown files of their own (`src/lib/i18n/prompts/fr/`,
  imported as text, one per English file of the prompts crate), the short requests in `fr.ts`
  itself. German adds `de.ts` and `prompts/de/` the same way, and nothing else.
- **A translation says what it was made from.** Each `prompt` carries `from`, a fingerprint of
  the shipped English it translates (the first twelve hex digits of the SHA-256 of the three
  texts). The unit test fails when a shipped default has no French, when a French text is left
  for a default no longer shipped, when the English changed since the French was made (`from`
  differs, the test naming the new value), when a variable is missing or added, and when a mark
  quoted as code in the English is not in the French. The fields' rule matched keys only; the
  prompts' texts are long, and a stale translation read as the prompt sent would mislead.
- **Duplicate in French, through the ordinary save.** Beside the note, **Duplicate in French**
  (`duplicateTranslated`, named in each language) saves a new prompt of the researcher's own
  with the translated text, the name shown with *(copy)*, and the fields' labels and help as
  `localiseFields` shows them; keys, kinds and choice values stay as stored, so its answers are
  read, reviewed and exported as the default's are. It goes through `save_preset` with an empty
  id, which is what `duplicate_preset` does after reading the stored preset: no new command. From
  then on it is the researcher's text, sent as written, never translated, and unchanged by the
  interface language. The dictionary's prompt has no copy, as before.
- **Nothing sent depends on the interface language.** New job sends only a preset's id; the
  prompts crate freezes the stored text into the job, the cache key and `provenance.json`, with
  no input from the interface. A test in Rust would be true by construction, so the tests check
  the interface instead: the French helpers never change the preset they read
  (`src/lib/i18n/prompts.test.ts`), Prompts saves the stored English after the translation was
  shown, and New job asks for the same job in French as in English
  (`e2e/prompt-translation.spec.ts`).

## Consequences

- A change to a default's English (instructions, request or instructions for combining) changes
  `defaultPrompts.json` and fails the unit test until the French is brought up to date and its
  `from` set to the new fingerprint.
- About 10,000 words of French are maintained beside the English. They are a reading aid, not
  a second set of prompts: they are never evaluated against models.
- A copy made with *Duplicate in French* sends French instructions; the guide warns that this
  may pull a model's answers towards French.
- `privacy.md` is unchanged: nothing new is sent or kept.
