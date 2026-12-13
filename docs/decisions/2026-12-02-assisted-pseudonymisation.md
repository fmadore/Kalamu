# 2026-12-02 · Assisted pseudonymisation, first increment: replacements in the dictionary, a pseudonymised copy exported

## Context

Ethics boards, the GDPR and data repositories ask that interview transcripts be pseudonymised
before they are shared, deposited or published, and many researchers would rather not send
names to a cloud model at all ([#214](https://github.com/fmadore/Kalamu/issues/214), from the
review of 20 November, with additions of 27 November). Today it is done by hand in a word
processor, with search and replace.

What the code held on 2 December:

- **The project dictionary** ([1 November](2026-11-01-project-dictionary.md)): entries the
  researcher made, each mapping the forms the analyses wrote (as written, capitals and accents
  kept) to one label, field by field (`people`, `places`), in `dictionary_entries`. A form no
  entry holds is its own row, not yet reviewed. Nothing in the crate calls a model or changes a
  result.
- **The corrected view of a result** (`Engine::export_document`, frozen by *Use this text* and
  by the screening): the model's text with the researcher's corrections and the speakers' names
  applied. The text a project's document is read in is chosen by `Projects::document_texts`:
  the preferred (or only) reading of a correction, then a text extraction, then a
  transcription, or a text file's own words.
- **A project kept on this computer** ([28 November](2026-11-28-a-project-kept-on-this-computer.md)):
  the engine refuses work that would send any of its documents, or a text frozen from them,
  off the computer. Pseudonymisation answers the other case: a model off the computer is
  wanted, and the names must not go.
- **A saved project** (`.kalamu`) carries the dictionary's tables by name (`project_file.rs`'s
  `TABLES`); the dictionary's own export (`kalamu-dictionary`, JSON and a CSV of every form)
  writes its entries.

The reference projects hold no pseudonymisation to port.

## What replacement cannot promise

Replacing listed names is **pseudonymisation**, never anonymisation, and the interface must not
let a researcher believe otherwise:

- **Only the names the dictionary holds** are replaced, and only those the researcher gave a
  replacement. A name no analysis listed, or listed in a field the researcher did not look at,
  stays.
- **Only as the dictionary spells them.** Capitals, accents, curly or straight apostrophes and
  the spaces between words are set aside; a name spelt another way (a nickname, initials, a
  misheard transcription, a possessive glued to it in another language) is not found unless that
  spelling is one of the entry's forms.
- **Indirect identifiers stay:** a job and a village, a relative, a date, a rare event, the
  voice in the recording. A pseudonymised transcript shared beside its recording identifies the
  speakers by their voices, which the GDPR counts as biometric data.
- **A short or common word can be replaced where it is not the name** (a person called Rose, a
  town called Grand). Every replacement is shown and can be left as written, one by one.

The screens say this in plain words, before the copy and beside its export, and never use the
word "anonymised" (or "anonymisé"). The guide says the same.

## Decision

### Replacements set in the dictionary

- **A replacement is set on an entry**, beside its label: *Moussa Ouédraogo* → *Person 1*,
  *Koupéla* → *Place 2*. A form no entry holds becomes an entry of its own to carry it, as
  marking it reviewed does. Every form of the entry is replaced, and its label too, which is a
  spelling of the same person.
- **Proposed by rule, always edited by the researcher.** *Suggest* fills the field with a kind
  and the next free number in the project (*Person 3* after *Person 1* and *Person 2*), the kind
  being the field's (*Person*, *Place*, *Organisation* for the default fields, the field's own
  name for others). Nothing is proposed by sending names to a provider; a model's proposals are
  left for later and would go through the engine as the dictionary's merges do.
- **Refused** when blank, or when it is itself one of the entry's spellings (folded as matching
  folds them), which would hide nothing. Two entries may share one replacement (*[name]* for
  every minor name is a common practice); the copy then cannot tell them apart, which is the
  researcher's choice.
- **Kept in the job database only**, in a table of its own, `dictionary_replacements` (entry,
  project, replacement, when; migration 29), which
  follows its entry: an entry deleted takes its replacement with it, and a merge keeps the kept
  entry's replacement, or else the first one the merged entries had. Never in `provenance.json`,
  a result file, the dictionary's JSON or CSV export, nor a saved project file: the table is not
  among those a `.kalamu` file carries, so a project shared as a file holds the names and no
  key to the pseudonyms (including it on an explicit choice is left for later). The job
  database's safety copies (`backups`) do hold it, as they hold everything else the database
  does; where those copies are kept elsewhere ([#304](https://github.com/fmadore/Kalamu/issues/304)),
  this table is one more reason to think about it.
- **The replacement table is exported on its own, on request:** *Save the replacement table…*
  in the dictionary writes the field, the label, the forms and the replacement of each entry
  that has one, as a workbook and its CSV twin, with a line saying that the file links every
  pseudonym to the name and must be kept apart from the copies. A passphrase for that file is
  left for later.

### The pseudonymised copy: a layer of its own, made each time

- **Of a project's document**, in the text the project already reads it in
  (`Projects::document_texts`, as the screening does): the corrected text of its preferred or
  only reading, speakers' names included, or a text file's own words. A document read more than
  once with none preferred asks the researcher to choose one first; a document with nothing read
  says so.
- **Made from the corrected text and the dictionary as they stand, never stored.** The original
  file, the model's answer and the researcher's corrections are not changed, and no frozen copy
  is kept: a correction or a replacement changed shows in the copy the next time it is opened,
  as the dictionary's inventory is gathered rather than stored.
- **Matching** (`core::pseudonym`, no I/O): whole words only, a match starting and ending where
  neither side is a letter or a digit; capitals, accents (Unicode decomposition, marks set
  aside), curly and straight apostrophes and runs of spaces or line breaks are set aside, every
  other character compared as written; the longest spelling wins where two start at one place
  (*Moussa Ouédraogo* before *Moussa*); the text is read once, left to right, so a replacement
  is never read again; a spelling held by two entries (a place and a surname) is replaced by the
  entry made first. A spelling of one character is never matched alone: it would replace a word
  of the language.
- **Every replacement placed and listed.** The copy is shown in the document's page with each
  replacement marked where it stands, and a list of what was replaced (each spelling found, its
  replacement, how many times). Each replacement can be **left as written**, one by one, and put
  back; the choices hold while the copy is open and apply to its export. They are not stored in
  this increment: the text they were made on may change, and a choice kept for another text
  would leave a name in place without the researcher seeing it. (Kept since [12 December](2026-12-12-pseudonymised-copy-safeguards.md),
  each with the text and the place it was made on.)
- **The document's title is pseudonymised too**, since it often names the person interviewed:
  it names the file the export offers.

### Exported

- **Export the pseudonymised copy…** writes the copy as a UTF-8 text file where the researcher
  chooses, offered under the pseudonymised title. The file holds the copy's text and nothing
  else: no `provenance.json` beside it (it names the original file's path and title, which may
  name the person), no table, no time codes.
- **The copy exported is the copy shown.** The export names the text it was shown on by its
  fingerprint; when the corrected text changed in between, it is refused and the researcher
  looks at the copy again, rather than leave-as-written choices landing on other words.
- **Plain text only, in this increment.** Word, PDF, subtitles, ALTO and the tables carry times,
  words' places on a page, analysis answers and file names that each need their own pass; a
  format added later reads the same copy.

### Sent to a cloud model: the second increment

The issue asks for the copy as the frozen input of a new job, a model that never sees the
names. It is left for the next increment, because doing it safely needs the engine:

- the copy must become a frozen text that says where it came from (`derived_from`, with which
  copy and when), so that provenance names the copy and not the replacement table, and the
  kept-project lock still follows it back. `Engine::text_sources`, which the dictionary's
  proposals use, makes a source with no origin: a pseudonymised copy made that way would escape
  the lock and a job's provenance would not say what it read;
- the request body must be tested to hold no original name, as the issue's acceptance says.

**A project kept on this computer stays kept.** Its pseudonymised copy will be no exception in
the next increment either: the lock says nothing of the project leaves through Kalamu, and
replacement cannot promise what the lock does. A copy exported to a file is the researcher's,
as any export is; Kalamu does not follow it.

### Simple first

- **The dictionary is unchanged until asked.** One button, **Pseudonyms**, in the dictionary's
  heading, beside its export, shows the replacements: a column *Replace with*, the field in an
  entry's details with *Suggest* and *Remove*, the notice above, and *Save the replacement
  table…*. It is shown pressed when the project already has a replacement, and pressing it
  again hides them; nothing is lost by hiding.
- **A document's page shows the copy only once a replacement exists in its project:** a card
  *Pseudonymised copy* with the notice and **Show the pseudonymised copy**. A project with no
  replacement sees its documents exactly as before.
- **Every word in the interface plain:** *replace*, *pseudonym*, *leave as written*; never
  *anonymise*, *redact* or *de-identify*.

## Kalamu differs deliberately

Word processors and most transcription tools replace by search across the whole text, with no
record of what each replacement stood for and no check of what was left. Kalamu replaces only
what the researcher decided, entry by entry, shows every place it did so, and says what it did
not look for. It never claims a text is anonymous.

## Consequences

- `core::pseudonym` (the rules and the matching), `DictionaryStore` gains the replacements,
  `dictionary` sets them, suggests one, makes the copy and the table; `store` keeps them
  (one migration); the engine gains a read of a result's corrected text and of a text file's
  own words, without freezing either; the shell wires them (`commands/pseudonyms.rs`, six
  commands).
- `DictionaryRow` gains `replacement`.
- The privacy policy (new effective date) lists the replacements in the job database and the
  table's export, and says the copy is made on the computer and sent nowhere.
- The guide, in both languages (*Projects › The dictionary › Pseudonyms*).
- A fixture of the job database of the release that ships this is owed to CI
  (`crates/store/fixtures/make.sh`).

## Left for later

- The copy as a new job's frozen input (above), with provenance naming the copy and a test on
  the request body; the kept-project lock unchanged.
- Leave-as-written choices kept with the text they were made on; exceptions for one document
  (*in this letter, Rose is a flower*).
- The replacement table in a saved project file on an explicit choice; a passphrase for its
  export; its interplay with safety copies kept elsewhere (#304).
- Other export formats of the copy; a whole collection's copies at once.
- Replacements proposed by a model (local, or on a server allowed for the project), never
  applied unasked; quasi-identifiers and contextual details proposed for review (*my
  brother-in-law at the ministry*); *Quotation* and *Deposit* levels; muting replaced spans in an
  exported copy of the recording from the transcript's word timings; a check across a project's
  copies for details that still link them to one person; consent and access conditions beside a
  source's description.

## Untried

- The shell's commands, the dictionary's *Pseudonyms* and the document's copy have not been
  seen in the packaged app on Windows or on a Mac; macOS is compiled by CI only.
