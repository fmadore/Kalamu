# 2026-11-28 · Citing Kalamu, and contributing to it

## Context

Kalamu is research software: a researcher who used it must be able to cite the version they
used in a methods section, and a funder or a hiring committee counts such citations. The
repository had a licence, `SECURITY.md`, `FUNDING.yml` and issue forms, but no `CITATION.cff`,
no DOI, no guide for contributors, no code of conduct and no pull request template (#291).

## Decision

- **`CITATION.cff` at the root** (Citation File Format 1.2.0, valid by `cffconvert --validate`
  2.0.0): Kalamu as software, its author with the affiliation the README and the website give
  (University of Bayreuth) and his website, the repository, the website, the MIT licence, and the
  version with its `date-released`. GitHub reads it for **Cite this repository**. No ORCID: none
  is written anywhere in the repository, and one is added only by the maintainer
  (`orcid: "https://orcid.org/…"` under the author).
- **It joins the files that carry the version.** `scripts/check-version-files.sh` replaces the
  check written inline in `release.yml`: `package.json`, `src-tauri/tauri.conf.json`,
  `Cargo.toml` and `CITATION.cff` must name one version, and `date-released` must be a real
  date. CI's `scripts` job runs it on every pull request, so a version moved in three files
  fails before merging, not at the tag; `scripts/check-version-files.test.sh` tries it on
  copies. For a final tag not yet published, `prepare` adds `--release`: the date must be no
  later than the day the workflow runs and no more than 14 days before it. A rebuild of a
  published release keeps its date, so the check is skipped there.
- **The release gate counts `CITATION.cff` as documentation.** The release day is often known
  only after the candidate's test pass, and moving the date compiles nothing; `release-gate.sh`
  allows it between a candidate and its final tag, beside `docs/` and the root's Markdown files,
  with a case in its test.
- **No `.zenodo.json`.** Zenodo reads `CITATION.cff` when it archives a release, and ignores it
  entirely when a `.zenodo.json` is present
  ([Zenodo's help](https://help.zenodo.org/docs/github/describe-software/citation-file/)); a
  second file would also write the version in a fifth place.
- **The concept DOI, never a placeholder.** Linking the repository to Zenodo is the
  maintainer's act (steps in [development.md](../development.md#citing-kalamu)). The DOI the app
  and the README carry is the concept DOI, which stands for every version, because a version's
  own DOI is minted only after its release is published and can never be built into it. It is
  kept in `crates/core/src/citation.rs` (`KALAMU_DOI`, for the pipeline's and the workflow's
  Markdown records, which then add one line under their introduction) and `src/lib/citation.ts`
  (for Settings › About, which then shows "To cite Kalamu in a publication, give the version
  above and its DOI:" and the link), and as `doi:` in `CITATION.cff`. A test on each side holds
  the value to `CITATION.cff`. All three are empty today, and then nothing is shown. The README's
  *How to cite* gives the citation from `CITATION.cff` and marks where the badge goes with a
  comment, which renders as nothing.
- **`CONTRIBUTING.md`** is short and points to `AGENTS.md` and `development.md`. It names four
  contributions and where each lives, as the architecture promises: a translation (one file in
  `src/lib/i18n/` and the guide's folder), a prompt (a file in `crates/prompts/defaults/`), a
  model's entry (`crates/catalog/catalog.json`), and a report from a real archive (an issue, for
  the test notes).
- **A pull request template** carries AGENTS.md's own questions: both systems, what was not tried
  on a real Mac, the guide in both languages, the privacy policy and the store listing,
  screenshots out of date, the checks run, and `main` as the target.
- **The Contributor Covenant 3.0**, its current version, as `CODE_OF_CONDUCT.md`. Reports go to
  the maintainer through the contact on his website, the only public contact the repository
  names; no new address was made.

## Consequences

- GitHub should show **Cite this repository** once `CITATION.cff` is on `main`; not seen here.
- Every release moves four files, and the date may move again in a documentation commit before
  the final tag.
- The DOI waits for the maintainer: Zenodo linked, a release published, then one pull request
  that fills the three places and the README's badge.
- Left for later: a paper in the Journal of Open Source Software, once the test passes are
  caught up, as #291 suggests; the website's *How to cite*, with the DOI.
