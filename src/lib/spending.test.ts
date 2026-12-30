import { describe, expect, it } from 'vitest';
import type { SpendingRow } from './bindings/SpendingRow.js';
import {
	byMonth,
	ceilingShown,
	formatCeilingInput,
	monthName,
	parseCeilingInCurrency,
	totalOf
} from './spending.js';

function row(over: Partial<SpendingRow>): SpendingRow {
	return {
		month: '2026-03',
		provider: 'gemini',
		model: 'gemini-3.8-flash',
		project_id: 'p1',
		project_name: 'Letters',
		priced: 1,
		unpriced: 0,
		input_tokens: 1000,
		output_tokens: 100,
		cost_usd: 0.5,
		here: 0,
		...over
	};
}

describe('the spending ledger by month', () => {
	it('gathers months newest first, with providers and projects by cost', () => {
		const months = byMonth([
			row({}),
			row({ provider: 'openai', model: 'gpt', cost_usd: 1.5 }),
			row({ month: '2026-04', project_id: null, project_name: null, cost_usd: 0.25 }),
			row({ provider: 'tesseract', model: 'tesseract', priced: 0, here: 4, cost_usd: 0 }),
			row({ provider: 'own-0000abcd', model: 'gemma3:4b', priced: 0, unpriced: 3, cost_usd: 0 })
		]);
		expect(months.map((m) => m.month)).toEqual(['2026-04', '2026-03']);
		const march = months[1];
		expect(march.cost).toBe(2);
		// Nothing to pay on this computer, and not priced on the network, counted apart (#412).
		expect(march.unpriced).toBe(3);
		expect(march.here).toBe(4);
		expect(march.providers.map((p) => p.key)).toEqual([
			'openai',
			'gemini',
			'tesseract',
			'own-0000abcd'
		]);
		expect(march.projects).toEqual([
			{ key: 'p1', name: 'Letters', cost: 2, priced: 2, unpriced: 3, here: 4 }
		]);
		expect(months[0].projects[0].key).toBeNull();
		expect(totalOf(months)).toEqual({ cost: 2.25, unpriced: 3, here: 4 });
	});

	it('writes a month as the language does', () => {
		expect(monthName('2026-03', 'en')).toBe('March 2026');
		expect(monthName('2026-03', 'fr')).toBe('mars 2026');
		expect(monthName('soon', 'en')).toBe('soon');
	});

	it('reads a ceiling to the cent, or none', () => {
		expect(parseCeilingInCurrency('')).toBeNull();
		expect(parseCeilingInCurrency('0')).toBeNull();
		expect(parseCeilingInCurrency('-2')).toBeNull();
		expect(parseCeilingInCurrency('many')).toBeNull();
		expect(parseCeilingInCurrency(null)).toBeNull();
		expect(parseCeilingInCurrency('2,5')).toBe(2.5);
		expect(parseCeilingInCurrency(' 3.456 ')).toBe(3.46);
		expect(parseCeilingInCurrency(0.001)).toBe(0.01);
	});

	it('converts ceilings between USD and the display currency', () => {
		expect(formatCeilingInput(null, 0.9)).toBe('');
		expect(formatCeilingInput(5, 1)).toBe('5');
		expect(formatCeilingInput(10, 0.9342)).toBe('9.34');
		expect(parseCeilingInCurrency('9,34', 0.9342)).toBe(10);
		expect(parseCeilingInCurrency('5', 1)).toBe(5);
		expect(parseCeilingInCurrency('', 0.9342)).toBeNull();
		expect(parseCeilingInCurrency('0', 0.9342)).toBeNull();
		expect(parseCeilingInCurrency('0.001', 0.9342)).toBe(0.01);
	});

	it('shows a job’s ceiling until the ceiling holds it', () => {
		expect(ceilingShown({ ceiling_usd: null })).toBeNull();
		expect(ceilingShown({ ceiling_usd: 2 })).toBe(2);
		// Paused past its estimate: the ceiling still stands, and is shown.
		expect(
			ceilingShown({
				ceiling_usd: 2,
				hold: { kind: 'past_estimate', estimate_usd: 0.2, spent_usd: 0.5 }
			})
		).toBe(2);
		// Held by it: the hold's notice says it, with what was spent.
		expect(
			ceilingShown({ ceiling_usd: 2, hold: { kind: 'ceiling', limit_usd: 2, spent_usd: 2.01 } })
		).toBeNull();
		// Only while the job can still run: not once it is finished whole or cancelled.
		expect(ceilingShown({ ceiling_usd: 2, status: 'paused' })).toBe(2);
		expect(ceilingShown({ ceiling_usd: 2, status: 'completed_with_errors' })).toBe(2);
		expect(ceilingShown({ ceiling_usd: 2, status: 'completed' })).toBeNull();
		expect(ceilingShown({ ceiling_usd: 2, status: 'cancelled' })).toBeNull();
	});
});
