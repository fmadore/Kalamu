# Large jobs and large projects, lighter

**Date:** 28 December 2026
**Context:** [#584](https://github.com/fmadore/Kalamu/issues/584), eleven places that an audit of the
code just before 2.3.0 found slow with many files, pages or names. One, the tables drawn whole, was
[done in 2.3.0](2026-12-26-eleven-more-faults-and-large-projects.md). The ten others are settled here.

## Decisions

- **New job copies its files when they change, not at each letter.** The whole form was copied at each
  letter typed in the job's name, every file with it, and every file had its row drawn. The list draws
  200 rows at a time, as the other long lists do. A file further down that cannot be read, or that a
  check found something about, is drawn with the first ones: the job leaves out one it cannot read, and
  its line is all that says so.
- **What a project holds is counted, not read.** The list of projects read every document, collection
  and link to say how many each holds, and a tag added on a document's page read all of them four times.
  The store counts, and gives one document's links or a project's tags alone (`store/documents.rs`). A
  document's page is handed what it shows of its project (`ProjectOutline`), no longer the table.
- **A retry leaves alone the documents it has nothing to read for.** It opened each of them and wrote its
  files again, and what the researcher had changed in those files was lost. They stay as they are while
  the record beside them is no older than what is stored and each file it lists stands
  (`engine/output/untouched.rs`). Pages each read with the page before are always gone through again:
  a stop can fall between a part read again and what is made from it.
- **Bringing a document's pieces together is a call like the others**, sent from the job's pool once
  the last piece is back. The run waited for it, and sent no page of its other documents meanwhile.
- **A frozen text keeps a fingerprint of what it was made from**: its pieces' answers by their keys, the
  corrections and the speakers' names (`DerivedFrom::made_from`). While that is the same the text is
  too, so a search says which analyses are out of date without reading an answer. Where it differs the
  text is made once and compared, as before: a correction taken back is no change.
- **Every match of a word search is counted, and only those it can list are kept.** The index copied
  every passage that holds the word, then every match (`SearchIndex::find`, gone). Passages are now read
  one after another and forgotten, and a search that a newer one replaced stops while it reads.
- **To check compares two readings as they stand.** It looked for each page's counterpart from the start
  of the list, and that was the smaller part: nearly all the time went to rewriting every word of both,
  its quotes and its accents, before comparing them. The counterpart is looked up, and a word is
  rewritten only when it holds something to rewrite. The words counted are those that the comparison
  marks, which a test holds together.
- **Names marked reviewed together are read once and written once**, all of them or none.
- **A compared page marked reviewed keeps its differences.** They are worked out when a text changes, not
  whenever the review is read again.

| Measured | Before | After |
| --- | ---: | ---: |
| A letter typed in the job's name, 5,000 files | 137 ms | under 1 ms |
| 5,000 files added in New job | 8.9 s | 1.7 s |
| The list of projects, one of 10,000 documents | 85 ms | 7 ms |
| A tag added from a page of that project, what it reads | 546 ms | 59 ms |
| One page read again in a job of 1,000 small documents | 2.5 s | 0.2 s |
| 200 names marked reviewed, of 2,500 | 1.27 s | 8 ms |
| Whether 200 analysed interviews of an hour changed | 290 to 302 ms | 4 to 5 ms |
| A word on 4,000 pages, 43,586 matches | 201 ms | 133 ms |
| *To check*, 10,000 pages read by two models | 9.6 to 10.0 s | 1.4 to 2.0 s |

In a Linux container: the first two in the development preview, in Chromium, and the last three in a
release build without link-time optimisation; the others with the crates concerned optimised and the
rest not. They compare the two versions, and say nothing of a researcher's computer. The page read again
writes 3 files where it wrote 3,000. A word on 20,000 pages, with 148,600 matches, takes 2 MB of memory
where it took up to 90.

## Consequences

- No new column. A frozen text's record gains an optional field, absent from what was written before and
  passed over by an earlier Kalamu. The release adds its database to the fixtures CI migrates.
- An analysis made before this has no such fingerprint: the first search that lists it makes its text
  again, once for as long as Kalamu is open.
- **A retry no longer puts back a result file that the researcher changed.** One that was deleted, or
  that no longer follows from the stored results, is written again.
- `JobStore` and `ProjectStore` gain the reads that count, and `SearchIndex` loses the one that copied.
- Nothing was timed on a real Windows PC or a real Mac, nor in WebKit.
