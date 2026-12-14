// References from a bibliography file (#217), as the dialog shows them: which matches start
// ticked, what is sent to be filled, and how a reference and a set-aside entry are named. What
// matches and what a fill writes are Rust's; this only keeps the researcher's ticks. Pure, so
// it is tested without the app.

import type { Fill } from './bindings/Fill.js';
import type { ReferenceBrief } from './bindings/ReferenceBrief.js';
import type { ReferenceMatch } from './bindings/ReferenceMatch.js';
import type { SetAside } from './bindings/SetAside.js';
import type { Messages } from './i18n/en/index.js';

/** The documents of the matches that start ticked: those a fill would change. */
export function startTicked(matches: ReferenceMatch[]): Set<string> {
	return new Set(matches.filter((x) => x.plan.changes > 0).map((x) => x.document.id));
}

/** Whether a match can be ticked: one that would change nothing cannot. */
export function fillable(match: ReferenceMatch): boolean {
	return match.plan.changes > 0;
}

/** What to fill: the ticked matches that change something, in the preview's order. */
export function ticked(matches: ReferenceMatch[], ticks: Set<string>): Fill[] {
	return matches.filter((x) => fillable(x) && ticks.has(x.document.id)).map((x) => x.fill);
}

/** A reference named for the preview: its title, then its creator and year. */
export function referenceLabel(reference: ReferenceBrief, m: Messages): string {
	return m.references.reference(
		reference.title ?? m.references.untitled,
		reference.creator,
		reference.year
	);
}

/** An entry set aside, with where it is in the file and why. */
export function setAsideLabel(entry: SetAside, m: Messages): string {
	const t = m.references;
	const reason =
		entry.reason.kind === 'field'
			? t.reasons.field(entry.reason.field)
			: t.reasons[entry.reason.kind];
	return t.entry(entry.place, entry.line, entry.key, reason);
}
