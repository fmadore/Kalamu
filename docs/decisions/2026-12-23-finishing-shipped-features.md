# Finishing shipped features: thresholds, references, joined entries, glossary, TEI

**Date:** 23 December 2026
**Issues:** [#494](https://github.com/fmadore/Kalamu/issues/494),
[#217](https://github.com/fmadore/Kalamu/issues/217),
[#54](https://github.com/fmadore/Kalamu/issues/54),
[#167](https://github.com/fmadore/Kalamu/issues/167),
[#37](https://github.com/fmadore/Kalamu/issues/37) (its first stage)

## Context

Five features had shipped with a part left for later. Each part is small, and each was wanted
where research work leaves Kalamu: deciding how far to trust a sort, joining an analysis to a
library, counting a register's entries, translating a term one way, and going on with an edition.

## Decisions

**Thresholds are checked on decisions, not on a new kind of record.** A sample is drawn at even
steps along the files' order by value, the same each time, so nothing about it is stored. The
researcher keeps or sets aside each file as anywhere else, without seeing the model's answer.
What is said of all the files is the upper end of Wilson's 95 % interval: none wrong of ten still
allows more than one in four, and a plain share would promise none. The suggested thresholds are
those that leave the fewest files to check with no more wrong ones, on the sample, than the
researcher accepts. The interval belongs to thresholds chosen beforehand; those suggested were
chosen on the sample itself, so theirs is a little hopeful, and a larger sample is the remedy.

**A reference is kept beside the description, not in it.** The description's ten parts are the
researcher's and are never overwritten; the reference is the library's, kept whole in CSL JSON
without the file's paths. Its key is what the tables, the export profiles and `provenance.json`
write. The column appears only when a document of the table has a reference, so other tables are
as before. A wrong match is forgotten without touching the description.

**Joined entries are a second table.** The decision of
[2 December](2026-12-02-neighbouring-pages-context.md) left joining for later. Joining in the
table itself would lose the page of each part and what was corrected on it, so the first table is
unchanged and a second sets each entry on one row. Nothing is mended, not even a word the break
cut: the two halves are what the page says.

**A glossary is a set-up's text, and a page carries only its own terms.** One term a line can be
typed, pasted, kept in a pipeline and read back by a person. The whole glossary stays out of a
page's cache key, which takes the terms the page holds: adding a term costs only the pages that
have it. It goes with the page's request, not the instructions, so batches and timed transcripts
carry it too. The dictionary's entries gained a translation per language; they fill the box, and
the job keeps what was in the box, so changing the dictionary later changes no job. In New job one
glossary serves every set-up compared, since two glossaries would compare the glossaries.

**TEI is written by rule.** The first stage of #37 asks no model for anything. The file holds what
Kalamu knows: the text's pages, paragraphs and lines, or its turns; the marks its prompts ask for;
and a header. A line has a place only when the engine placed every line and the text still reads
line for line, since any other place would be a guess. A project's description of an interview (who
speaks, their consent) stays out of the header. The golden files are valid against the TEI
Consortium's `tei_all` schema (P5 4.12.0).

## Consequences

- The job database gains two columns (a document's reference, a dictionary entry's translations),
  both added by migrations; older project files open as before. The next release adds its database
  to the fixtures.
- Results stored before keep their keys: a set-up without a glossary is fingerprinted as it was.
- `core` gained `glossary`, `reference` and `decision/calibrate`; `glossary` finds terms with the
  rules pseudonyms are found by, so there is one way to find a name in a text.
- The estimate does not count the few words a glossary adds to a page.
- Left for later: a check that a glossary was followed, more than one person deciding the same
  sample, overwriting chosen parts of a description, and names, dates and places marked in TEI.
