import { describe, expect, it, vi } from 'vitest';

import type { Entry } from './apparatus.js';
import type { Correction } from './bindings/Correction.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { Job } from './bindings/Job.js';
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
	failing: false,
	/** The model's text of a page, and the researcher's, for the readings used in it. */
	ai: null as string | null,
	text: null as string | null,
	/** Imported subtitles (#674): how many a page holds, and what was said once it was corrected. */
	subtitles: 0,
	said: [] as string[],
	/** What the message shown offers to undo. */
	undo: null as (() => void) | null
}));
const answers = (cell: string): FieldAnswer[] => [
	{ key: 'entries', value: [[{ key: 'name', value: cell }]] }
];
/** Whether a correction has as many paragraphs as the subtitles it is of. */
const lost = (text: string | null) => {
	const paragraphs = (text ?? '').split('\n\n').length;
	const { subtitles } = app;
	if (!subtitles || paragraphs === subtitles) return {};
	return { times_lost: { kind: 'paragraphs', paragraphs, lines: subtitles } };
};
vi.mock('./tauri.js', () => {
	const moment = () => new Promise((resolve) => setTimeout(resolve, 5));
	return {
		api: {
			sourcePieces: async () => [
				{
					setup_id: 'a',
					source_id: 'source',
					index: 0,
					ai_text: app.ai,
					corrected_text: app.text,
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
				if (c.text !== null) {
					await moment();
					if (app.failing) {
						app.failing = false;
						throw { id: 'disk.full' };
					}
					app.text = c.text;
				}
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
					reviewed: c.reviewed,
					...lost(c.text)
				};
			}
		}
	};
});
vi.mock('./toast.svelte.js', () => ({
	toast: (text: string, { action }: { action?: { run: () => void } } = {}) => {
		app.said.push(text);
		app.undo = action?.run ?? null;
	},
	withdrawUndo: () => undefined
}));

const { en } = await import('./i18n/index.js');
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

	it('changes the one piece it was saved for, and of it only what a correction holds', () => {
		const letters = [{ alphabet: 'cyrillic' as const, words: ['dáлары'], more: 0 }];
		const span = { start: 0, end: 4 };
		const about = { kind: 'number' as const, written: '1957', instead: [] };
		const doubt = { about, original: span, translation: span, key: 'a1', accepted: false };
		const views = [
			view('a', 0),
			view('b', 0),
			{
				...view('a', 1),
				warnings: ['no_speakers' as const],
				other_letters: letters,
				translation_doubts: [doubt, { ...doubt, key: 'b2' }],
				wordless: [{ from_ms: 0, to_ms: 90_000 }]
			}
		];
		const next = corrected(views, {
			setup_id: 'a',
			source_id: 'source',
			index: 1,
			corrected_text: 'mine',
			corrected_fields: null,
			reviewed: true,
			translation_doubts: [doubt]
		});
		expect(next[0]).toBe(views[0]);
		expect(next[1]).toBe(views[1]);
		// The words named, what a translation is to be read again for and the minutes without words
		// are those of the text as it now reads; a warning on the answer stays.
		expect(next[2]).toEqual({
			...views[2],
			corrected_text: 'mine',
			reviewed: true,
			other_letters: undefined,
			translation_doubts: [doubt],
			wordless: undefined
		});
	});

	it('gives the lines of a transcript as they now read, their times lost or not', () => {
		const line = (text: string) => ({ start_ms: 0, end_ms: 900, speaker: null, text });
		const views = [
			{
				...view('a', 0),
				segments: [line('Bonjour')],
				times_lost: { kind: 'paragraphs' as const, paragraphs: 2, lines: 1 }
			}
		];
		const saved = {
			setup_id: 'a',
			source_id: 'source',
			index: 0,
			corrected_text: 'Bonsoir',
			corrected_fields: null,
			reviewed: false
		};
		const [now] = corrected(views, { ...saved, segments: [line('Bonsoir')] });
		expect(now.segments).toEqual([line('Bonsoir')]);
		expect(now.times_lost).toBeUndefined();
		// Any other task has no lines, and none come back.
		expect(corrected(views, saved)[0].segments).toBe(views[0].segments);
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

describe('what is said once a correction is kept', () => {
	const setup = { id: 'a' } as Setup;

	async function opened(imported: boolean) {
		Object.assign(app, { ai: 'One.\n\nTwo.', text: null, said: [], subtitles: imported ? 2 : 0 });
		const review = new Review('job', 'source');
		const source = { id: 'source', ...(imported ? { imported: {} } : {}) };
		review.job = { sources: [source], setups: [] } as unknown as Job;
		await review.refresh();
		const keep = (text: string) => review.save({ setup, index: 0, text, reviewed: false });
		return keep;
	}

	it('is that the result files follow, but for an imported transcript, which has none', async () => {
		const keep = await opened(false);
		await keep('One.\n\nTwo, corrected.');
		expect(app.said).toEqual([en.review.saved]);
		const keepImported = await opened(true);
		await keepImported('One.\n\nTwo, corrected.');
		expect(app.said).toEqual([en.transcripts.saved]);
	});

	it('is that the times of its subtitles were just lost, which can be undone', async () => {
		const keep = await opened(true);
		const { saved, timesJustLost } = en.transcripts;
		await keep('One.\n\nTwo!');
		await keep('One. Two!');
		expect(app.said).toEqual([saved, timesJustLost]);
		app.undo?.();
		await vi.waitFor(() => expect(app.said).toHaveLength(3));
		expect(app.text).toBe('One.\n\nTwo!');
		// Lost already, they are not said to be lost again: the note above the text says it.
		await keep('One. Two!');
		await keep('One. Two?');
		expect(app.said.slice(2)).toEqual([saved, timesJustLost, saved]);
		expect(app.undo).toBeNull();
	});
});

describe('readings used one right after the other', () => {
	/** The place of `words` in `text`, as the differences give it. */
	const entry = (text: string, words: string): Entry => {
		const start = text.indexOf(words);
		return { id: 0, line: 1, start, end: start + words.length, lemma: words, readings: [] };
	};

	async function opened(ai: string) {
		Object.assign(app, { ai, text: null, mine: false, reviewed: false, failing: false });
		app.made = [];
		const review = new Review('job', 'source');
		await review.refresh();
		/** Uses `reading` at `words`, both read in the text shown when it is asked for. */
		const use = (words: string, reading: string) =>
			review.take(review.views[0], entry(app.text ?? ai, words), reading);
		return { review, use };
	}

	it('both stay, whichever is first in the text and whatever their length', async () => {
		for (const order of [
			['A', 'B'],
			['B', 'A']
		]) {
			for (const [a, b] of [
				['X', 'Y'],
				['a much longer reading', 'Y'],
				['', 'Y'],
				['X', '']
			]) {
				const { review, use } = await opened('A, B and C');
				const taken = order.map((words) => use(words, words === 'A' ? a : b));
				expect((await Promise.all(taken)).every((at) => at !== null)).toBe(true);
				const { corrected_text } = review.views[0];
				expect(corrected_text).toBe(`${a}, ${b}${b && ' '}and C`);
				expect(app.text).toBe(corrected_text);
				expect(review.error).toBeNull();
			}
		}
	});

	it('all stay, each at its place, when more are used while the first is saved', async () => {
		const { review, use } = await opened('one two three four');
		const taken = ['four', 'one', 'three', 'two'].map((words) => use(words, `${words}, ${words}`));
		// Where each then starts, for the focus to go back to.
		expect(await Promise.all(taken)).toEqual([14, 0, 13, 9]);
		expect(review.views[0].corrected_text).toBe('one, one two, two three, three four, four');
	});

	it('the second stays when the first could not be kept, which is said', async () => {
		const { review, use } = await opened('A B');
		app.failing = true;
		const [first, second] = [use('A', 'X'), use('B', 'Y')];
		expect(await first).toBeNull();
		expect(await second).toBe(2);
		expect(app.text).toBe('A Y');
		expect(review.views[0].corrected_text).toBe('A Y');
		expect(review.error).toMatch(/^The disk is full\./);
	});

	it('a second one at the same words is not used, and that is said', async () => {
		const { review, use } = await opened('A B');
		const [first, second] = [use('A', 'X'), use('A', 'Z')];
		expect(await first).toBe(0);
		expect(await second).toBeNull();
		expect(review.views[0].corrected_text).toBe('X B');
		expect(review.error).toMatch(/^The words there had just been changed/);
	});

	it('one is not used in a text corrected otherwise meanwhile, and that is said', async () => {
		const { review, use } = await opened('A B');
		const typed = review.save({
			setup: { id: 'a' },
			index: 0,
			text: 'Something else, B',
			reviewed: true
		});
		const used = use('B', 'Y');
		expect(await typed).toBe(true);
		expect(await used).toBeNull();
		expect(review.views[0].corrected_text).toBe('Something else, B');
		expect(review.error).not.toBeNull();
		// Used again on the text as it is, it is taken, and the page stays reviewed.
		expect(await use('B', 'Y')).toBe(16);
		expect(review.views[0]).toMatchObject({
			corrected_text: 'Something else, Y',
			reviewed: true
		});
	});

	it('one keeps the page reviewed when that was asked for while it waited', async () => {
		const { review, use } = await opened('A B');
		const shown = review.views[0];
		const marked = review.save({ setup: { id: 'a' }, index: 0, text: null, reviewed: true });
		const used = review.take(shown, entry('A B', 'B'), 'Y');
		await Promise.all([marked, used]);
		expect(review.views[0]).toMatchObject({ corrected_text: 'A Y', reviewed: true });
		await use('A', 'X');
		expect(review.views[0]).toMatchObject({ corrected_text: 'X Y', reviewed: true });
	});

	it('are all in the text once it is opened to be corrected', async () => {
		const { review, use } = await opened('A B');
		void use('A', 'X');
		void use('B', 'Y');
		await review.settled();
		expect(review.views[0].corrected_text).toBe('X Y');
	});

	it('a place is still found after the pieces are read again', async () => {
		const { review, use } = await opened('A B');
		const before = review.views[0];
		await use('A', 'longer');
		await review.refresh();
		expect(review.placeNow(before, { start: 2, end: 3 })).toEqual({ start: 7, end: 8 });
		expect(review.placeNow(before, { start: 0, end: 1 })).toBeNull();
	});
});
