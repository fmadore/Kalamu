# The speaker labels run by RTen

**Date:** 30 December 2026

## Context

Kalamu carried two runtimes for ONNX files, both written in Rust: tract for the two networks that label
the speakers ([14 December](2026-12-14-offline-speaker-diarisation.md)), and RTen for Omnilingual ASR
([29 December](2026-12-29-omnilingual-asr-for-african-speech.md)), a model tract runs far too slowly. Each
adds to the app and to every build.

## Measured

On two threads of an x86-64 computer with four, as Kalamu runs there:

| | tract 0.23.12 | RTen 0.28.0 |
| --- | --- | --- |
| Twenty minutes of talk, the longest piece | 152 s | 74 s |
| Memory at most, 115 MB of it the sound | 521 MB | 187 MB |
| The networks read from their files | 0.42 s | 0.02 s |
| Scores furthest from ONNX Runtime's, among the answers likelier than one in 20,000 | 0.13 | 0.01 |

The turns are the same, to the millisecond, for that piece and for fourteen recordings of twenty seconds to
three minutes: the two interviews Kalamu comes with, four of real voices in Amharic, Baoulé and Dagbani, and
eight conversations of two to six voices made from such recordings, some over the end of the one before.

## Decision

- **RTen runs both networks, and tract is gone**, with 39 more of the 747 packages Kalamu was built from.
- **`onnx.rs` opens and runs a network** for Omnilingual ASR and for the labels alike. An engine names the
  operations its network is made of, and no other is kept in the app.
- **Several windows are heard at once, as several voices already were**, each on a thread of its own. One
  network spread over the threads is a tenth to a fifth slower for the voices, and gains nothing past two
  threads for who speaks when.
- **What is kept of an answer is copied out.** RTen may give an answer of 256 numbers in a buffer of several
  megabytes that it used for something else: kept as it came, one for each voice, twenty minutes took 1.7 GB.
- **The labels keep their networks in the slot the speech engines use**, which they had a copy of.
- Two small networks made of the same operations are run in the tests on each system, their answers checked
  against ONNX Runtime's (`crates/offline/fixtures/small-speaker-networks.py`).

## Consequences

- The models, their downloads, the labels and what provenance records do not change.
- `crates/offline/cmake/windows-x64.cmake` was there because tract's assembly does not build with `clang-cl`.
  It stays: SQLite and the others that compile their own C build with MSVC as before.
