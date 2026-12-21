// Settings › Spending (#281): the ledger's rows gathered by month, and within a month by
// provider and by project, with what is not priced counted apart; a ceiling as typed, and the
// one a job's page shows.
// Pure, so it is tested without the app.

import type { JobSummary } from './bindings/JobSummary.js';
import type { SpendingRow } from './bindings/SpendingRow.js';

/** What one provider, or one project, cost in a month. */
export interface Share {
	/** The provider's id, or the project's id (`null`: no project). */
	key: string | null;
	/** The project's name, when `key` is a project. */
	name: string | null;
	cost: number;
	priced: number;
	unpriced: number;
	/** Calls on this computer without a cost: nothing to pay (#412). */
	here: number;
}

/** One month of the ledger. */
export interface Month {
	/** `YYYY-MM`, in the computer's own time zone. */
	month: string;
	cost: number;
	priced: number;
	unpriced: number;
	here: number;
	providers: Share[];
	projects: Share[];
}

function add(
	shares: Map<string, Share>,
	key: string | null,
	name: string | null,
	row: SpendingRow
) {
	const id = key ?? '';
	const share = shares.get(id) ?? { key, name, cost: 0, priced: 0, unpriced: 0, here: 0 };
	share.cost += row.cost_usd;
	share.priced += row.priced;
	share.unpriced += row.unpriced;
	share.here += row.here;
	share.name = share.name ?? name;
	shares.set(id, share);
}

/** The most costly first; those of equal cost (nothing priced) by most calls. */
function ranked(shares: Map<string, Share>): Share[] {
	const calls = (s: Share) => s.priced + s.unpriced + s.here;
	return [...shares.values()].sort((x, y) => y.cost - x.cost || calls(y) - calls(x));
}

/** The rows gathered by month, newest first, each with its providers and projects. */
export function byMonth(rows: SpendingRow[]): Month[] {
	const months = new Map<
		string,
		{ month: Month; providers: Map<string, Share>; projects: Map<string, Share> }
	>();
	for (const row of rows) {
		let found = months.get(row.month);
		if (!found) {
			found = {
				month: {
					month: row.month,
					cost: 0,
					priced: 0,
					unpriced: 0,
					here: 0,
					providers: [],
					projects: []
				},
				providers: new Map(),
				projects: new Map()
			};
			months.set(row.month, found);
		}
		found.month.cost += row.cost_usd;
		found.month.priced += row.priced;
		found.month.unpriced += row.unpriced;
		found.month.here += row.here;
		add(found.providers, row.provider, null, row);
		add(found.projects, row.project_id, row.project_name, row);
	}
	return [...months.values()]
		.map(({ month, providers, projects }) => ({
			...month,
			providers: ranked(providers),
			projects: ranked(projects)
		}))
		.sort((x, y) => y.month.localeCompare(x.month));
}

/** What the months cost together, how many calls had no price, and how many had nothing to pay
 *  on this computer. */
export function totalOf(months: Month[]): { cost: number; unpriced: number; here: number } {
	return months.reduce(
		(sum, m) => ({
			cost: sum.cost + m.cost,
			unpriced: sum.unpriced + m.unpriced,
			here: sum.here + m.here
		}),
		{ cost: 0, unpriced: 0, here: 0 }
	);
}

/** `YYYY-MM` written as the interface language writes a month: "March 2026". */
export function monthName(month: string, locale: string): string {
	const found = /^(\d{4})-(\d{2})$/.exec(month);
	if (!found) return month;
	return new Date(Number(found[1]), Number(found[2]) - 1, 1).toLocaleDateString(locale, {
		year: 'numeric',
		month: 'long'
	});
}

/** A ceiling as typed, in US dollars: `null` for none (left empty, nothing, or not a number),
 *  otherwise to the cent, a comma read as the decimal mark. */
export function parseCeiling(typed: string | number | null | undefined): number | null {
	if (typed === null || typed === undefined) return null;
	const n = typeof typed === 'number' ? typed : Number(typed.trim().replace(',', '.'));
	if (!Number.isFinite(n) || n <= 0) return null;
	return Math.max(0.01, Math.round(n * 100) / 100);
}

/** Converts a USD ceiling into the display currency (rounded to two decimal places) for editing
 * in an input field; empty string for none. */
export function formatCeilingInput(usd: number | null | undefined, rate = 1): string {
	if (usd === null || usd === undefined || !Number.isFinite(usd) || usd <= 0) return '';
	if (!Number.isFinite(rate) || rate <= 0 || rate === 1) return usd.toString();
	return (Math.round(usd * rate * 100) / 100).toString();
}

/** Parses a ceiling typed in the display currency and converts it to US dollars (rounded to the
 * cent, as the engine and settings store it); `null` for none. */
export function parseCeilingInCurrency(
	typed: string | number | null | undefined,
	rate = 1
): number | null {
	if (typed === null || typed === undefined) return null;
	const n = typeof typed === 'number' ? typed : Number(typed.trim().replace(',', '.'));
	if (!Number.isFinite(n) || n <= 0) return null;
	const usd = !Number.isFinite(rate) || rate <= 0 || rate === 1 ? n : n / rate;
	return Math.max(0.01, Math.round(usd * 100) / 100);
}

/** The ceiling a job's page shows under what it has spent, before the ceiling is reached: the
 *  job's own, or `null` when it has none, is held by it (the hold's notice says it then), or
 *  can no longer run: finished whole or cancelled, it pauses at nothing (rc1's H6). A job
 *  finished with errors keeps it, as retrying its failures runs under it. */
export function ceilingShown(
	summary: Pick<JobSummary, 'ceiling_usd' | 'hold'> & Partial<Pick<JobSummary, 'status'>>
): number | null {
	if (summary.ceiling_usd == null || summary.hold?.kind === 'ceiling') return null;
	if (summary.status === 'completed' || summary.status === 'cancelled') return null;
	return summary.ceiling_usd;
}
