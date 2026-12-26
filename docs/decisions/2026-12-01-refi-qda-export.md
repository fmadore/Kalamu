# 2026-12-01 · An analysis exported for qualitative analysis software (REFI-QDA)

## Context

Interview analysis ([#38](https://github.com/fmadore/Kalamu/issues/38)) and screening
([#51](https://github.com/fmadore/Kalamu/issues/51)) give themes and passages quoted word for
word, each found in the text and kept with its place ([cited answers](2026-11-19-interview-analysis-design.md)).
For a sociologist or an anthropologist the next step is their coding software, NVivo, MAXQDA or
ATLAS.ti, and the only way there was copying text. The three import REFI-QDA, an open exchange
standard (MIT-licensed): a `.qdpx` zip holding `project.qde`, the project as XML in the
namespace `urn:QDA-XML:project:1.0`, and the sources in a flat `sources/` folder named by GUID
([#285](https://github.com/fmadore/Kalamu/issues/285)).

What the standard says, read in REFI-QDA 1.5 and the project schema 1.0 (`Project.xsd`, from
the openqda/refi-tools mirror of qdasoftware.org):

- plain text is a `TextSource` whose text is a UTF-8 `.txt` file in `sources/`, named
  `<GUID>.txt` and referred to as `plainTextPath="internal://<GUID>.txt"` (8, 9.1.2);
- a selection of text is a `PlainTextSelection` with `startPosition` and `endPosition`
  counted in Unicode code points from 0 (10.2), each `Coding` of it naming a `Code` of the
  `CodeBook` by GUID;
- a code may hold codes, which makes a tree; every element that names something has a GUID.

The standard says a selection is "defined by the first and the last character", without saying
whether the last is counted. Kalamu writes the end as the position after the last code point,
as an anchor counts (`end` not counted); whether each program reads it so, or loses one
character at the end of each passage, is among what the trial by hand must check.

## Decision

- **One analysis job at a time, from its page.** *Export as a REFI-QDA project…*, under *For
  NVivo, MAXQDA or ATLAS.ti* on the job page of an analysis that has a field quoting the text,
  one button per such set-up. An interview analysis is started from a transcript's job and is
  often in no project, so the job is the unit that always exists; an analysis over many
  documents (a screening, an interview guide run over a folder) gives one file of all of them,
  which matters because each program opens a `.qdpx` as a new project. A whole project's
  analyses in one file is left for later.
- **What goes in.** Each source of the job with an answer, in the job's order: its text as the
  analysis read it (`Engine::cited_source`'s text, the frozen snapshot or the text file), named
  by the source's title or its file's name. Each quotation of the **corrected** answers is a
  selection: removed themes and quotations are not there, and a quotation the researcher added
  is there and says so. Positions are the anchors' own, which count `char`s across the whole
  text (`core::snapshot`): exactly the standard's unit, with no conversion. (Amended on
  [26 December](2026-12-26-eight-faults-a-second-audit-found.md): they are moved with the line breaks,
  which the file writes as `\n`, and a document whose text no longer holds the quoted words is
  left out and named.)
- **What a model proposed never passes for the researcher's coding.** Every code sits under one
  code named for the analysis, `Kalamu: <prompt's name>`, then the field (`Themes`), then the
  entry's first field (the theme's name); an entry that is quotations alone is coded with the
  field. A code's description is its entry's other fields (`Description: …`). Each selection's
  description says *Proposed by <model> in Kalamu; checked by the researcher* or *not checked*,
  from whether the researcher marked the document's analysis as reviewed, or *Added by the
  researcher in Kalamu*. Everything is exported, marked, rather than only what was checked: a
  researcher who has not yet checked every interview can still code in their program, and the
  marks and the one parent code let them find, keep or delete what Kalamu proposed.
- **Provenance as a memo of each document:** the file read, the model and prompt that analysed
  it, and whether it was checked, as the `TextSource`'s description. The project's `origin` is
  `Kalamu <version>`.
- **Identifiers made from what they name** (`core::qda::guid`: SHA-256 of a key, shaped as a
  version-5 UUID), so the same analysis exported twice gives the same entries, and a test can
  hold them: the golden `.qdpx` is compared entry by entry, not byte for byte, since the
  compressor chose other bytes on Windows ARM64 for the same text.
- **Where the code lives.** `core::qda` holds the exchange's model and the rule from a document's
  answers to coded passages (`passages`); `export::qdpx` writes the zip and the XML;
  `Engine::qda_project` gathers a job's documents, answers and texts; the shell's `export_qda`
  writes the file where the researcher chose, after the free-space check (`disk.short`).
  `Projects::analysed_documents`, which `answers_table` now uses, gathers one analysis's answers
  over a project's documents for a project-level file later.

## Consequences

- Tested: the rule (`core`), the file against a golden `project.qde` and a golden `.qdpx`
  (`export`), every passage inside its text and covering the words quoted in a Yoruba text where
  code points and bytes part ways, the same file twice, an analysis read from the cache
  (`engine`), and the button in Playwright. `golden/interviews.qde` **validates against the
  standard's `Project.xsd`** with `xmllint --schema` (checked by hand: CI has no XSD validator).
- **Not yet tried in NVivo, MAXQDA or ATLAS.ti.** The issue asks for a file opened in two of
  them before the export is advertised: `crates/export/golden/interviews.qdpx` is that file, and
  what each program shows (the codes' tree, the passages' places, how a description is shown,
  whether an accented or Yoruba text keeps its marks) is to be written here. The store listing
  names the export only once it has been tried.
- The shell's command is first compiled by CI; untried in the packaged app.
- Later: a project's analyses in one file (`Projects::analysed_documents`); speakers as cases;
  the researcher's tags as sets or document variables; the recording as an `AudioSource` with
  the quotations' times; the dictionary's entries as codes; importing a coded project back.
