# 2026-12-05 · An archive box from scans to documents: what the Rotary in China workflow teaches

## Context

Cécile Armand's post *From archive boxes to linked databases: the Rotary in China workflow*
(ADVERTISING HISTORY, 16 November 2026, <https://doi.org/10.58079/174mg>) describes a pipeline
for 63 folders of scanned club records (about 12,000 pages, 1919–1952). Four steps use a model,
an open one served on Huma-Num's GPUs: the existing Google Vision OCR corrected against the page
image; the pages of a folder grouped into documents; each document described (title, genre,
dates, places, authors, recipients, summary, the names it mentions, absent or uncertain values
marked as such); and statements read from a website's articles, each kept only when its quoted
passage is found word for word. Everything else is rules: name variants proposed as one entity
and confirmed by the historian, the databases built and indexed, and a second database of
people, clubs and institutions made of dated statements that each cite their archive page.

The question was whether Kalamu should ship a new pipeline for such work. Compared step by step
with what Kalamu holds on 5 December:

- **Describe each document**: the *archival file* table of contents
  (`crates/prompts/src/defaults/contents.rs`) asks nearly the same fields: kind of document,
  date, from, to, summary, names.
- **Normalise names**: the project dictionary (#48), with model-proposed merges the researcher
  accepts or rejects, reversibly.
- **Search by words or meaning, a question answered from the documents**: project search, the
  search by meaning and #323, each quotation checked against the passages.
- **Quotations checked word for word, every call cached by a fingerprint of its input, resumable
  runs, corrections kept apart and never overwritten, prompts and settings exported, CSV**: the
  core design.
- **An open model on an institutional server, no page leaving it**: a server of the researcher's
  own (#283), and a project kept on this computer for the strictest case.

Three of her steps have no equivalent, and one of her measurements contradicts the
specification.

## Decisions

- **No new kind of pipeline.** The archival chain stays the one Kalamu has: a table of contents
  with the archival preset, its entries checked, items made from them (#50), then each item
  extracted, analysed and exported. What is missing is turned into three improvements of that
  chain, each an issue of its own.
- **Boundaries are the hard part of an archival file, not the easy one.** The specification
  said that reading the pages is the hard part of a table of contents and combining them the
  easy one, so a cheaper text model combines. For a periodical, whose articles have headlines,
  that holds. For an archival file it does not: on a pilot folder of 46 pages whose reference has
  29 documents, a segmentation in which the model grouped the pages found 22, placing nine
  boundaries in ten correctly but missing three in ten. Armand's answer, that the model describes
  each page's edges (a new letterhead? a continuation?) and fixed rules place the boundaries, is
  the proposal for the archival preset: four questions about the page's edges in the page step,
  each with its evidence; boundaries placed by documented rules in `core`; conflicts listed, not
  decided; the researcher's marks kept as a layer; the combining model given the groups and only
  titling and summarising them. It becomes the preset's default only once #361's benchmark shows,
  on real files, that it misses fewer boundaries than the current method.
- **A whole box as one workflow.** A workflow step reads the run's files or an earlier step's
  text, and a table of contents is refused as input (`WorkflowError::NotText`), so *table of
  contents → items → each item analysed* takes three separate gestures and cannot be saved. The
  proposal is a step input of its own, the items of an earlier table of contents step, behind a
  required review checkpoint, with items made once and then the researcher's, as #50 decided.
- **An existing OCR corrected beside its scan.** Many collections arrive with an OCR already
  made. #52 plans to pair such texts with their scans, and #262 a correction that sees the page;
  the proposal joins them, so a paired text is corrected with its image, labelled as brought in
  and never as Kalamu's reading.
- **The prosopographical database stays outside Kalamu.** Her second database (statements with
  dates and pages, persons with permanent identifiers, offices with terms, a network, a map,
  statistics), and the harvest of a website, are research databases, beyond the roadmap's scope
  of local preparation, review and export. Kalamu's part is to export what such a database
  imports: items with their pages and fields, and the dictionary's entities with their variants
  and the passages they rest on.

## Consequences

- The specification's paragraph on the two steps of a table of contents says that for an
  archival file the boundaries are the hard decision, and points to the proposal.
- The roadmap's *Supporting improvements* lists the three improvements. None is started before
  the work *Next* puts first; the boundary method waits on #361 for its measurement.
- Nothing a researcher sees changes yet: the guide, the privacy policy and the store listing are
  untouched.
