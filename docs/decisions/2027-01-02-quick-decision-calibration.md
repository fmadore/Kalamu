# Quick decision calibration: multi-question threshold suggestions and two-person sample agreement

**Date:** 2 January 2027
**Issue:** [#494](https://github.com/fmadore/Kalamu/issues/494)

## Context

Quick decision threshold calibration shipped on [23 December 2026](2026-12-23-finishing-shipped-features.md)
with two explicit items left for later:

1. Suggesting per-question thresholds when several questions sort files together (`Together::Every`
   or `Together::Any`), rather than asking the researcher to adjust each slider by hand.
2. Measuring inter-rater agreement when two people independently decide the same calibration sample.

## Decisions

**Multi-question threshold suggestion exploits the exact decoupling of upper and lower thresholds.**
Because Kalamu enforces `set_aside_below <= keep_at` on every criterion, the Kept set under both
`Together::Every` and `Together::Any` depends solely on the upper thresholds `u`, the Set-aside set
depends solely on the lower thresholds `l`, and the two sets are always disjoint. Compressing each
criterion's control grid (`0.01` for probabilities, `0.1` for scale levels) into sample-equivalence
cells lets a multi-dimensional suffix/prefix sum plus prefix-maximum dynamic programme find the
global minimum number of files left to check (subject to both sides staying within `most_wrong` and
`l <= u`) across all 2-question sorts and nearly all 3-question sorts in a few milliseconds. Ties
prefer the narrowest normalised uncertain band and widest centred safety margins across all criteria
(avoiding collapsing one criterion to zero when both separate cleanly). Higher-dimensional sorts
(4+ criteria or dense 3-question grids exceeding 250,000 cell states) fall back to deterministic
multi-start coordinate sweeps over the same compressed cells. `Suggested` keeps `keep_at` and
`set_aside_below` for backwards compatibility with one-question callers and carries per-criterion
pairs in `criteria`.

**Two-person sample agreement uses a blind plain CSV/TSV round-trip rather than new database tables.**
Because a calibration sample is deterministic (drawn evenly along the sort, sorted by file name),
any two people working from the same job and sample size receive the exact same files. Exporting a
blank CSV (`file,decision,source_id`, never carrying model probabilities) lets a second researcher
code the sample in Excel/LibreOffice or another copy of Kalamu; exporting hand decisions shares a
coder's labels cleanly. Comparing against a colleague's CSV or TSV (comma, semicolon or tab
delimited; UTF-8, UTF-16 or Windows-1252; English, French, German or yes/no labels) matches by
`source_id`, then `path`, then unique file name, refuses typos or ambiguous duplicate names rather
than silently dropping rows, computes exact agreement and Cohen's kappa through `core::agreement`'s
shared whole-number formula (`binary_agreement`), lists every disagreement for direct review, and
records the agreement summary in the job's methods memo when decisions are applied.

## Consequences

- `core` gains `agreement::binary_agreement` and `decision::sample_sheet` (pure, no I/O) plus
  `SuggestedThreshold` and `Suggested::criteria`.
- `engine` gains `decisions/calibrate_multi.rs`; `DecisionSort::calibrate` now populates `suggested`
  for multi-question sorts as well as single-question sorts.
- `projects` records optional `SampleAgreement` in `SortRecord`'s methods memo; no schema migration
  is required.
- `shell` (`decided.rs`), `kalamu-cli` (`calibrate --export-sample`, `--export-decisions`,
  `--compare-with`; `decide --sample --compare-with`), and `src-tauri` (`export_decision_sample`,
  `compare_decision_sample`) share one implementation.
- Manual researcher validation on real archive boxes remains tracked on the roadmap.
