import { describe, expect, it } from 'vitest';
import type { PieceView } from './bindings/PieceView.js';
import { columns, corrected, leading, minShare, moveCut } from './review.svelte.js';

describe('the boundaries between the review’s panes', () => {
	it('moves a boundary, keeping each pane at its narrowest share', () => {
		expect(moveCut([0.5], 0, 0.4, 0.2)).toEqual([0.4]);
		expect(moveCut([0.5], 0, 0.05, 0.2)).toEqual([0.2]);
		expect(moveCut([0.5], 0, 0.95, 0.2)).toEqual([0.8]);
	});

	it('keeps the middle pane open between two boundaries', () => {
		expect(moveCut([0.33, 0.66], 0, 0.6, 0.2)).toEqual([0.46, 0.66]);
		expect(moveCut([0.33, 0.66], 1, 0.4, 0.2)).toEqual([0.33, 0.53]);
	});

	it('gives each pane its share of the grid', () => {
		expect(columns([0.25])).toBe('minmax(0, 0.25fr) minmax(0, 0.75fr)');
		expect(columns([0.25, 0.75])).toBe('minmax(0, 0.25fr) minmax(0, 0.5fr) minmax(0, 0.25fr)');
	});

	it('lets a pane be about 16rem wide, less in a narrow window', () => {
		expect(minShare(1300)).toBe(0.2);
		expect(minShare(600)).toBe(0.3);
		expect(minShare(0)).toBe(0.2);
	});
});

describe('the set-up a review shows first', () => {
	const setups = [{ id: 'a' }, { id: 'b' }, { id: 'c' }];

	it('puts the set-up it was opened for first, the others in the job order', () => {
		expect(leading(setups, 'c').map((s) => s.id)).toEqual(['c', 'a', 'b']);
		expect(leading(setups, 'a').map((s) => s.id)).toEqual(['a', 'b', 'c']);
	});

	it('keeps the job order when none is asked for or the one asked for is gone', () => {
		expect(leading(setups, undefined)).toBe(setups);
		expect(leading(setups, 'z')).toBe(setups);
	});
});

describe('a correction saved', () => {
	it('changes the one piece it was saved for, and of it only what a correction holds', () => {
		const view = (setup: string, index: number) =>
			({
				setup_id: setup,
				source_id: 'source',
				index,
				ai_text: `model ${index}`,
				corrected_text: null,
				corrected_fields: null,
				reviewed: false
			}) as unknown as PieceView;
		const views = [view('a', 0), view('b', 0), view('a', 1)];
		const next = corrected(views, {
			setup_id: 'a',
			source_id: 'source',
			index: 1,
			corrected_text: 'mine',
			corrected_fields: null,
			reviewed: true
		});
		expect(next[0]).toBe(views[0]);
		expect(next[1]).toBe(views[1]);
		expect(next[2]).toEqual({ ...views[2], corrected_text: 'mine', reviewed: true });
	});
});
