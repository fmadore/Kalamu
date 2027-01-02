# 2027-01-02 — Pre-export checks on register rows and extracted tables (#678)

## Context

Registers, directories and extracted tables often contain serial numbering jumps, repeated keys, rows
split across page breaks, unread pages or subtotal errors that look plausible once opened in Excel.
At the same time, historical sources legitimately skip numbers, reuse numbers in another parish or
reset numbering each year, so automated validation must never silently rewrite data, substitute
inferred values (`#54`), coerce zero-padded identifiers (`"001"` vs `"1"`) to integers, or treat
blank/unparseable cells as zero.

## Decision

1. **Shared logical-entry joining in `core`**: move the pure page-break joining rule out of
   `crates/export/src/records/joined.rs` into `crates/core/src/records/joined.rs`, so both table
   exports and register checks agree on how continued rows combine into one logical entry while
   keeping links to every original fragment's page.
2. **Pure local rule engine in `core` (`crates/core/src/records/checks/`)**:
   - Opt-in named `RegisterCheckSet` definitions saved in `<data>/register-checks/` via
     `kalamu_prompts::RegisterCheckLibrary` (automatically bumping `version` whenever `source_view`
     or `rules` change).
   - Five rule kinds: `Required`, `AllowedValues`, `UniqueKey` (strict literal string tuples),
     `Sequence` (exact base-10 integer progression with explicit `group_by` and `reset_on`
     boundaries, preserving literal observed text), and opt-in `Subtotal` (requiring explicit
     group, unit, decimal places and rounding mode, using exact `i128` fixed-point arithmetic).
   - Strict separation between `FindingCategory::RuleBroken` and `FindingCategory::IncompleteInput`
     (unread/failed pages, blank key cells, unparseable numbers, missing subtotal inputs).
   - Deterministic finding keys (`SHA-256` prefix) computed over the rule's canonical fingerprint,
     source view, finding kind, row fragment identities and relevant literal values. Re-running
     unchanged checks preserves acknowledgements and deferrals, while any edit to a relevant cell,
     continuation mark or rule reopens that finding without disturbing unaffected decisions.
3. **Persistence beside the job**: store attached check sets (`job_register_checks`) and researcher
   decisions (`register_check_decisions`, recording rule version, row identities, reading version,
   disposition and note) in SQLite beside the job, cascading on job deletion and never touching AI
   answers or corrections.
4. **Uniform surfacing & CLI parity**: expose preview, opt-in attach/detach, local evaluation,
   acknowledgements (requiring a non-empty note), deferrals, reopening, **To check** queue signals
   (`Signal::RegisterChecks`), companion `.exceptions.csv`/`.exceptions.xlsx` exports beside normal
   register tables, and `kalamu-cli checks` through one shared engine and shell implementation.

## Consequences

- Zero model or network calls are made by register checks; projects kept on this computer run them
  without restriction.
- Exporting a register job with attached checks writes its exceptions table beside the normal table
  automatically so downstream spreadsheets and scripts keep the audit trail together.
- Adding future non-register structured analysis checks can build on the same `RegisterCheckSet`
  and `FindingDecision` machinery once register workflows are proven.
