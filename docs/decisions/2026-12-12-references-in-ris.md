# 2026-12-12 · References in RIS

## Context

*Fill descriptions from Zotero* read CSL JSON and BibTeX
([decision](2026-12-02-references-from-a-bibliography-file.md)); RIS was left for later because
Zotero's RIS export writes an attachment's path (`L1`) only when *Export Files* is ticked. RIS
is still worth reading: it is what EndNote, many library catalogues and publishers' sites
export, a researcher may hold an older export in it, and with *Export Files* it names each PDF
as BibTeX does ([#217](https://github.com/fmadore/Kalamu/issues/217)).

## Decision

- **A third reader** (`crates/references/src/ris.rs`) behind the same `Reference`, so matching
  and the description's parts work unchanged. The format is told from the bytes: RIS when the
  first line that is a tag or starts a BibTeX entry is a `TY` line, checked before BibTeX so an
  abstract quoting `@article{` does not make it BibTeX.
- **Tags read**: `TY` (a type RIS does not define read as `GEN`), `AU`/`A1` authors, `A2`/`ED`
  editors, `TI`/`T1` title, `ST` short title, `T2`/`JF`/`JO`/`JA` container, the most precise of
  `DA`, `PY` and `Y1` (`2019/03//` as `2019-03`), `VL`, `IS`, `SP` and `EP` joined with an en
  dash as BibTeX's `--` is, `PB`, `CY`, `DO`, `UR`, `CN`, `ID` as the key, and `L1`/`L2` for
  attachments' file names (a web address in `L2` is no file). `SN`, `LA`, `KW`, `AB` and `N1`
  are read past, as BibTeX's `issn`, `language`, `keywords` and `abstract` are: `Reference` has
  no place for them.
- **Read leniently**, since many tools write it: the separator with one to three spaces or a tab
  before its dash and none after it; a line that is not a tag continues the value before it; an
  entry without `ER` ends at the next `TY` or the end of the file; a catalogue's header before
  the first entry is passed over; CRLF and a byte-order mark as anywhere else.
- **Set aside alone**: an entry with neither a title nor a name (`Empty`), and tags that an
  `ER` closes with no `TY` line before them (`Unreadable`), each with its place and line.
- The file dialog offers `.ris`, and the dialog's text says that Zotero's RIS names the PDFs
  only with *Export Files* ticked.

## Consequences

- The fixtures are written by hand from the RIS specification and what Zotero's and EndNote's
  exports are known to write; no file from a real Zotero or EndNote was read. The test pass
  should read one of each.
- A RIS reference offers the same description and citation as the same reference in BibTeX.
