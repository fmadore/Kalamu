# 2026-12-12 · The pseudonymised copy: names left as written kept, an export refused once the dictionary changed

## Context

The first increment of assisted pseudonymisation ([2 December](2026-12-02-assisted-pseudonymisation.md),
[#214](https://github.com/fmadore/Kalamu/issues/214)) left two safeguards out, which a triage
of 12 December found in the code:

- **The export checked the text, not the dictionary.** `export_pseudonymised` carried the
  fingerprint of the text the copy was made from and refused the export once the text changed,
  but made the copy again from the dictionary as it stood at export. A name given a replacement,
  two entries merged, a form taken out or a pseudonym changed after the copy was shown, and the
  file written was not the copy the researcher read and checked.
- **The names left as written lasted only while the copy was open.** They were occurrence
  numbers held by the card, sent with each request. Reopening the document forgot them, so a
  name deliberately left (an author cited, a public figure, *Rose* the flower) was replaced
  again, and the researcher had to make each choice again every time.

The first increment had not stored the choices on purpose: an occurrence number means another
name once the text or the dictionary changes, and a choice applied to another name would leave
it in place without the researcher seeing it.

## Decision

### A name left as written is kept where it stands, and nowhere else

- **Kept per document, in the job database**, in a table of its own,
  `dictionary_left_as_written` (project, document, the text's SHA-256, the byte where the name
  starts, the entry, the name as written, when; one migration), through `DictionaryStore`
  (`left_as_written`, `put_left_as_written`, `remove_left_as_written`). A choice is a
  document's, as it was while the copy was open: *Rose* left in one letter is replaced in the
  next.
- **Anchored, not numbered.** A choice applies only while all four still hold of the copy made
  now: the same text (its fingerprint), a name found at that byte, by that entry, written that
  way. A correction to the text, a longer spelling that now covers the name, or a merge that
  moves it to another entry, and the choice no longer applies: the name is **replaced again**,
  the safe side, and the card says how many choices were set aside (*A name you had left as
  written is replaced again…*). They are forgotten the next time the researcher changes a
  choice in that document, so what is kept is what the copy shows.
- **Never in a project file**, like the replacements: the table is not among those a `.kalamu`
  file carries (`project_file::TABLES`), and no export reads it. Gone with the document and with
  the project (`ON DELETE CASCADE`); not tied to the entry, so a choice whose entry was merged
  away still counts as set aside rather than vanishing unseen. The job database's safety copies
  hold it, as they hold the replacements.
- **The choice goes through the core**: `pseudonym_leave_as_written` (a new command) names the
  name by the copy's text fingerprint, its byte, entry and spelling, and is refused when the
  text is no longer the one shown or no longer holds that name there.

### The export is the copy shown

- **The copy carries a second fingerprint**, `made_with`: SHA-256 over every rule that made it
  (entry, field, spellings, replacement, in the order they apply) and the occurrences left as
  written (`core::pseudonym::fingerprint`). Same text, same rules, same choices: the same copy,
  byte for byte.
- **`export_pseudonymised` refuses**, in Rust, when the text's fingerprint differs
  (`dictionary.copy_changed`, as before) or when `made_with` differs
  (`dictionary.copy_dictionary_changed`: *The dictionary changed since this copy was shown, so
  the file would not be the copy you read…*). The card then shows the copy again, as the file
  would hold it, and the researcher reads it before exporting again. Nothing is written.
- **What changes nothing replaced does not refuse.** A pair kept apart, a row reviewed, a label
  or a form of an entry without a replacement: the copy is unchanged, so its export is written.
  The fingerprint follows what is replaced rather than every decision of the dictionary, so a
  refusal always means the file would have differed.

### Word and Markdown exports: not in this change

The brief offered the copy as Word and Markdown through the existing exporters, if small and
clean. It is not: `Exporter` writes an `ExportDocument` made from stored results, and both
formats print what such a document carries (the source's file name, which often names the
person, the provider, model and prompt; Word's document properties). Feeding them the copy
would mean a made-up `ExportDocument` whose every field must be checked never to hold a name,
in formats whose files are harder to read through than a text file. Left for a pass of its own,
with a test that every byte of the file comes from the copy.

## Consequences

- `core::pseudonym`: `Piece::Name` gains `at` (its byte in the text), `LeftAsWritten`,
  `fingerprint`; `DictionaryError::DictionaryChanged`. `DictionaryStore` gains three methods;
  `store` one migration, the tests that wind a database back undoing it too.
- `dictionary`: `pseudonymise`, `leave_as_written` and `pseudonymised_text` take the document
  and read the kept choices; `PseudonymisedCopy` gains `made_with` and `set_aside`.
- The shell: `pseudonymised_document` no longer takes `kept`; `export_pseudonymised` takes
  `made_with`; one new command.
- The privacy policy lists the names left as written among what the job database keeps; the
  guide (both languages) and the specification say the choices are kept and the export refused.
- A fixture of the job database of the release that ships this is owed to CI
  (`crates/store/fixtures/make.sh`).

## Untried

- In the packaged app on Windows, macOS and Linux; tested in Rust and in Chromium against the
  browser mock.
