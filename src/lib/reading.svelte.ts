// A project's texts read as a whole, as the interface keeps them: the last concordance, check
// and search for reused passages of each project, so that going to the review and back finds
// them, and the documents another screen hands the timeline. Kept in memory only.

import type { Concordance } from './bindings/Concordance.js';
import type { ConcordanceRequest } from './bindings/ConcordanceRequest.js';
import type { QuotationReport } from './bindings/QuotationReport.js';
import type { ReuseReport } from './bindings/ReuseReport.js';
import type { ReuseRequest } from './bindings/ReuseRequest.js';
import type { PieceRef } from './bindings/PieceRef.js';
import type { TextScope } from './bindings/TextScope.js';
import type { TimelineGroup } from './bindings/TimelineGroup.js';
import type { TimeStep } from './bindings/TimeStep.js';
import type { Messages } from './i18n/index.js';
import { clock, pieceLabel } from './pieces.js';

/** The most groups the timeline compares, as `kalamu_projects::MAX_GROUPS`. */
export const MAX_GROUPS = 5;

export const blankScope = (): TextScope => ({
	collection: null,
	tag: null,
	from: null,
	to: null,
	task: null,
	review: 'any'
});

export const blankConcordance = (): ConcordanceRequest => ({
	query: '',
	near: null,
	any_accent: false,
	case: false,
	old_spelling: false,
	context: 8,
	order: 'document',
	scope: blankScope()
});

interface Kept {
	concordance?: { request: ConcordanceRequest; found: Concordance | null };
	quotations?: { text: string; draft: string | null; report: QuotationReport };
	/** The reused passages looked for, and those found. */
	reused?: { request: ReuseRequest; report: ReuseReport };
	timeline?: { groups: TimelineGroup[]; step: TimeStep; share: boolean };
	/** The documents whose models are compared. */
	models?: TextScope;
	/** The control that opened a review from a concordance or a check. */
	opened?: string;
}

const kept = new Map<string, Kept>();

/** What is kept for a project, to read and to change. */
export function keptFor(projectId: string): Kept {
	let found = kept.get(projectId);
	if (!found) kept.set(projectId, (found = {}));
	return found;
}

/** Hands the timeline some documents under a name, in place of those it had under that name;
 * the last of a full comparison gives way. */
export function handToTimeline(projectId: string, name: string, ids: string[]): void {
	const of = keptFor(projectId);
	const others = (of.timeline?.groups ?? []).filter(
		(g) => !(g.kind === 'documents' && g.name === name)
	);
	of.timeline = {
		step: 'year',
		share: false,
		...of.timeline,
		groups: [...others.slice(0, MAX_GROUPS - 1), { kind: 'documents', name, ids }]
	};
}

/** Where a passage stands: its time in a recording, else its page or part. */
export function placeOf(p: { at_ms: number | null; piece: PieceRef }, m: Messages): string {
	return p.at_ms !== null ? clock(Number(p.at_ms)) : pieceLabel(p.piece, m);
}

/** The bar `start` begins, named. */
export function period(start: number, step: TimeStep, m: Messages): string {
	return step === 'decade' ? m.timeline.decade(start) : String(start);
}

/** Round numbers up an axis from zero, three or four of them, the last at or above `most`;
 * whole ones for a count. */
export function ticks(most: number, whole = false): number[] {
	if (!(most > 0)) return [0];
	const rough = whole ? Math.max(1, most / 3) : most / 3;
	const power = 10 ** Math.floor(Math.log10(rough));
	const step =
		([1, 2, 2.5, 5, 10].find((n) => n * power >= rough && !(whole && (n * power) % 1)) ?? 10) *
		power;
	const out = [0];
	while (out[out.length - 1] < most * (1 - 1e-9)) out.push(+(out.length * step).toPrecision(12));
	return out;
}

/** The years named under an axis of `count` bars from `first`: round ones, eight at most. */
export function yearLabels(first: number, last: number, step: number): number[] {
	const bars = (last - first) / step + 1;
	const every = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000].find(
		(n) => n % step === 0 && (bars * step) / n <= 8
	);
	if (!every) return [first, last];
	const out: number[] = [];
	for (let y = Math.ceil(first / every) * every; y <= last; y += every) out.push(y);
	return out.length > 0 ? out : [first];
}
