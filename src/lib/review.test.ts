import { describe, expect, it, vi } from 'vitest';

import type { Correction } from './bindings/Correction.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { PieceView } from './bindings/PieceView.js';
import type { RowEdit } from './bindings/RowEdit.js';
import type { Setup } from './bindings/Setup.js';

// The app's answers, as slow as the disk may be: each change is kept only a moment after it was
// asked for, on what is kept by then.
const app = vi.hoisted(() => ({
	cell: 'Abadie (J.)',
	mine: false,
	reviewed: false,
	/** What was asked, in the order it was made. */
	made: [] as string[],
	failing: false
}));
const answers = (cell: string): FieldAnswer[] => [
	{ key: 'entries', value: [[{ key: 'name', value: cell }]] }
];
vi.mock('./tauri.js', () => {
	const moment = () => new Promise((resolve) => setTimeout(resolve, 5));
	return {
		api: {
			sourcePieces: async () => [
				{
					setup_id: 'a',
					source_id: 'source',
					index: 0,
					ai_text: null,
					corrected_text: null,
					corrected_fields: app.mine ? answers(app.cell) : null,
					reviewed: app.reviewed
				}
			],
			editRows: async (_j: string, _s: string, _f: string, _i: number, change: RowEdit) => {
				await moment();
				if (app.failing) throw { id: 'records.no_row' };
				if (change.kind !== 'cell') return;
				app.cell = change.value;
				app.mine = true;
				app.made.push(change.value);
			},
			saveCorrection: async (c: Correction) => {
				const value = c.fields?.[0]?.value as FieldAnswer[][] | undefined;
				app.cell = value ? String(value[0]?.[0]?.value) : 'Abadie (J.)';
				app.mine = !!value;
				app.reviewed = c.reviewed;
				app.made.push(c.reviewed ? 'reviewed' : 'not reviewed');
				return {
					setup_id: c.setup_id,
					source_id: c.source_id,
					index: c.index,
					corrected_text: c.text,
					corrected_fields: c.fields ?? null,
					reviewed: c.reviewed
				};
			}
		}
	};
});
vi.mock('./toast.svelte.js', () => ({ toast: () => undefined, withdrawUndo: () => undefined }));

const { columns, corrected, leading, minShare, moveCut, Review } =
	await import('./review.svelte.js');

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
		const letters = [{ alphabet: 'cyrillic' as const, words: ['dáлары'], more: 0 }];
		const views = [
			view('a', 0),
			view('b', 0),
			{ ...view('a', 1), warnings: ['no_speakers' as const], other_letters: letters }
		];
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
		// The words named are those of the text as it now reads; a warning on the answer stays.
		expect(next[2]).toEqual({
			...views[2],
			corrected_text: 'mine',
			reviewed: true,
			other_letters: undefined
		});
	});
});

describe('changes made one after another', () => {
	const setup = { id: 'a' } as Setup;
	const cell = (value: string): RowEdit => ({ kind: 'cell', row: 0, key: 'name', value });

	async function opened() {
		Object.assign(app, { cell: 'Abadie (J.)', mine: false, reviewed: false, failing: false });
		app.made = [];
		const review = new Review('job', 'source');
		await review.refresh();
		return review;
	}

	it('mark a page reviewed with the cell just typed, still being kept', async () => {
		const review = await opened();
		// One gesture asks for both: the click on the button leaves the cell first.
		const typed = review.editRows(setup, 0, cell('Abadie (Jean)'));
		const marked = review.mark(setup, 0, true);
		expect(await typed).toBe(true);
		expect(await marked).toBe(true);
		expect(app.made).toEqual(['Abadie (Jean)', 'reviewed']);
		expect(app.cell).toBe('Abadie (Jean)');
		expect(review.views[0]).toMatchObject({
			corrected_fields: answers('Abadie (Jean)'),
			reviewed: true
		});
	});

	it('keep the order they were asked in', async () => {
		const review = await opened();
		const all = ['one', 'two', 'three'].map((v) => review.editRows(setup, 0, cell(v)));
		expect(await Promise.all(all)).toEqual([true, true, true]);
		expect(app.made).toEqual(['one', 'two', 'three']);
	});

	it('leave a page unmarked when what was typed could not be kept, and say why', async () => {
		const review = await opened();
		app.failing = true;
		const typed = review.editRows(setup, 0, cell('Abadie (Jean)'));
		const marked = review.mark(setup, 0, true);
		expect(await typed).toBe(false);
		expect(await marked).toBe(false);
		expect(app.reviewed).toBe(false);
		expect(review.error).not.toBeNull();

		// The next change is made as usual, the message gone.
		app.failing = false;
		expect(await review.mark(setup, 0, true)).toBe(true);
		expect(app.reviewed).toBe(true);
		expect(review.error).toBeNull();
	});
});
