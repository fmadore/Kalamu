# 19 December 2026 · Reading a result in a narrow window

## Context

The [interface review](../design/ui-evolution.md) found the start of the French reading pane
at y=535 in a 560 px window. Stacking the panes had preserved enough of the scan for zoom
and pan (#388), but left the result below the fold. A 900 px laptop window also stacked
the panes while keeping 288 px for the job list. A workflow waiting for confirmation used
the same check mark as the page's separate review action.

## Decision

Measure the space left for the work, including any change the researcher makes to the sidebar.
At 960 CSS pixels or less offer single panes and a split view. Below 780 start with the
result. When two panes fit, keep them beside one another. Keep the existing stacked layout
for an explicit split below that width and for three panes in a compact workspace. At larger
widths keep the desktop splitters, their keyboard controls and saved proportions.

The job list folds temporarily for review between the top navigation breakpoint and 1080 px.
It can be reopened without changing the saved desktop preference. At 680 px high or less use
page numbers and check marks in place of thumbnails. Dock the zoom controls below the page in
short or narrow windows. Show the next step beside Continue, with the full explanation in a
disclosure. Missing pages, errors and consent checks remain explicit.

## Consequences

`ReviewPanes.svelte` owns the shared layout. The source, editor and comparison stay mounted
in the same grid, with inactive panes hidden from display and keyboard navigation. There is no
new storage or IPC. The engine still owns approvals and the shell still asks for consent.
An explicit view choice lives only in the open review. Zoomed interfaces can still scroll
vertically when the controls and a readable pane cannot both fit.

Kalamu keeps its own review frame. The pipeline references have no paired desktop review
surface and Live Translation's caption overlay has no source document or correction draft.
The [review pane tests](../../e2e/review-panes.spec.ts) exercise the switcher. The existing
scan-space checks still measure the stacked scan directly, after choosing Split view.
