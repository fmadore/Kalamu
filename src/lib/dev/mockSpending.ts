// The pretend back end's spending (#281): a ledger of a few months, a ceiling kept per job, and
// the export, which keeps where it went on `window.__kalamuSpendingSaved` for the tests.
// `?spending=none`: nothing spent yet.

import type { SpendingReport } from '../bindings/SpendingReport.js';
import type { SpendingRow } from '../bindings/SpendingRow.js';

declare global {
	interface Window {
		__kalamuSpendingSaved?: string;
	}
}

const ceilings = new Map<string, number | null>();

function row(
	month: string,
	provider: string,
	model: string,
	project: [string, string] | null,
	cost: number,
	unpriced = 0,
	here = 0
): SpendingRow {
	return {
		month,
		provider,
		model,
		project_id: project?.[0] ?? null,
		project_name: project?.[1] ?? null,
		priced: unpriced + here > 0 ? 0 : 12,
		unpriced,
		input_tokens: 48_000,
		output_tokens: 9_600,
		cost_usd: cost,
		here
	};
}

const LETTERS: [string, string] = ['project-letters', 'Lettres de la mission'];
const PRESS: [string, string] = ['project-press', 'Presse coloniale'];

const ROWS: SpendingRow[] = [
	row('2026-11', 'gemini', 'gemini-3.8-flash', LETTERS, 1.42),
	row('2026-11', 'mistral', 'mistral-ocr-3', PRESS, 0.64),
	// An engine on this computer: nothing to pay (#412).
	row('2026-11', 'tesseract', 'tesseract', PRESS, 0, 0, 38),
	row('2026-10', 'openai', 'gpt-6.2-mini', null, 0.31),
	row('2026-10', 'gemini', 'gemini-3.8-flash', LETTERS, 2.08),
	row('2025-12', 'anthropic', 'claude-sonnet-5', PRESS, 0.97)
];

function report(year: number | null): SpendingReport {
	if (new URLSearchParams(location.search).get('spending') === 'none') {
		return { years: [], rows: [], since: null, earlier: false };
	}
	return {
		years: [2026, 2025],
		rows: ROWS.filter((r) => year === null || r.month.startsWith(`${year}-`)),
		since: Date.UTC(2026, 10, 30),
		earlier: true
	};
}

export function spendingCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'set_job_ceiling':
			ceilings.set(String(a.id), (a.ceilingUsd as number | null) ?? null);
			return null;
		case 'job_ceiling':
			return ceilings.get(String(a.id)) ?? null;
		case 'spending_report':
			return report((a.year as number | null) ?? null);
		case 'export_spending':
			window.__kalamuSpendingSaved = String(a.path);
			return [];
		default:
			return undefined;
	}
}
