# 19 December 2026 · Which job a menu acts on

## Context

With two rows checked, All jobs showed two Delete commands. The row menu had an accessible
name but no visible target. It fetched projects separately, included archived projects and
treated a failed read as an empty library. A plain cell offered no focus target on dismissal.

## Decision

Keep the single-job contract already exercised by the comparison tests. Print the existing
localized menu name and name the job again when asking to delete it. Keep the selection
toolbar responsible for every checked row. Use the sidebar's active projects for all three
ways of filing a job. Keep the last list on a failed refresh and distinguish a failed initial
read from a successful empty one. Give a plain cell the row's action button as its opener.
Listen for blur on the window itself. Capturing blur from controls inside the window
mistook a focus change for a pointer release. WebKit then opened the next menu while the
button was still down and dismissed it immediately on release.

## Consequences

This uses Kalamu's existing popover and focus handling. Neither pipeline reference supplies
a desktop job menu and Live Translation has no matching multi-job selection. The engine,
storage, consent and exported results are unchanged. The command line already names jobs
explicitly in `projects link` and `delete`. There is no new capability or IPC command.
The [implementation plan](../design/ui-evolution.md) tracks wider review work.

## Extension to project documents

The same scope applies to the document table. A researcher can check a batch and still
inspect a different document or start work on it. The row supplies its own ID to the
review queue and removal command. Job and workflow setup use the selection toolbar's
existing file and task rules for that row alone. This preserves project restrictions and
avoids silently substituting checked files when an original is missing. The existing
CLI accepts explicit document IDs. See the [parity table](../command-line-parity.md).

The table already handled filtering, paging and selection. Its first menu implementation
added roughly 200 lines. Move pointer and keyboard handling into `documentMenu.svelte.ts`
and render one `DocumentMenu` for the open row. The table still owns selection and
refresh after removal. The menu routes to existing screens, so it adds no provider,
storage or engine dependency and does not change resume, progress, caching or provenance.
