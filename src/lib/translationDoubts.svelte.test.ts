import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { PieceView } from './bindings/PieceView.js';
import type { TranslationDoubt } from './bindings/TranslationDoubt.js';
import type { Review } from './review.svelte.js';
import { hasPlace, TranslationDoubts } from './translationDoubts.svelte.js';

const { acceptDoubt } = vi.hoisted(() => ({ acceptDoubt: vi.fn() }));
vi.mock('./tauriTranslation.js', () => ({ translationApi: { acceptDoubt } }));

const span = (start: number, end: number) => ({ start, end });
const doubt = (key: string, over: Partial<TranslationDoubt> = {}): TranslationDoubt => ({
	about: { kind: 'number', written: '1957', instead: ['1975'] },
	original: span(0, 40),
	named: span(12, 16),
	translation: span(0, 38),
	key,
	accepted: false,
	...over
});

const page = (index: number, doubts: TranslationDoubt[], setup = 'a') =>
	({
		setup_id: setup,
		source_id: 'letters',
		index,
		source_text: 'Il arriva en 1957.',
		translation_doubts: doubts
	}) as unknown as PieceView;

/** The passages of the page `at`, the document's pages being `views`. */
function over(views: PieceView[], at: number) {
	const review = $state({ jobId: 'job', views, error: null }) as unknown as Review;
	return { review, doubts: new TranslationDoubts(review, () => review.views[at]) };
}

beforeEach(() => acceptDoubt.mockReset());

describe('the passages of a translation to read again', () => {
	it('lead to the next page that has some, the first one after the last', () => {
		const right = doubt('r', { accepted: true });
		const views = [
			page(0, [doubt('a')]),
			page(1, [right]),
			page(2, []),
			page(3, [doubt('b')]),
			// Another model's translation of the pages between has its own.
			page(1, [doubt('c')], 'b')
		];
		expect(over(views, 0).doubts.next?.index).toBe(3);
		expect(over(views, 3).doubts.next?.index).toBe(0);
		expect(over([views[0], views[1]], 0).doubts.next).toBeNull();
	});

	it('are shown in the original by the number or the term, else by the whole passage', () => {
		const missing = doubt('m', {
			about: { kind: 'paragraphs', count: 1 },
			named: undefined,
			original: span(50, 90)
		});
		const { doubts } = over([page(0, [doubt('n'), missing])], 0);
		expect(doubts.inOriginal).toBeNull();
		doubts.show(doubts.left[0]);
		expect(doubts.inOriginal).toEqual(span(12, 16));
		doubts.show(doubts.left[1]);
		expect(doubts.inOriginal).toEqual(span(50, 90));
	});

	it('leave the list once found right, and come back', async () => {
		const { doubts } = over([page(0, [doubt('n'), doubt('o')])], 0);
		doubts.show(doubts.left[0]);
		await doubts.accept(doubts.left[0], true);
		expect(acceptDoubt).toHaveBeenLastCalledWith('job', 'a', 'letters', 0, 'n', true);
		expect(doubts.left.map((d) => d.key)).toEqual(['o']);
		expect(doubts.right.map((d) => d.key)).toEqual(['n']);
		// What is settled is marked no more in the two texts.
		expect(doubts.shown).toBeNull();
		await doubts.accept(doubts.right[0], false);
		expect(doubts.left.map((d) => d.key)).toEqual(['n', 'o']);
	});

	it('stay in the list when that could not be kept', async () => {
		acceptDoubt.mockRejectedValueOnce({ id: 'job.database', detail: 'disk' });
		const { review, doubts } = over([page(0, [doubt('n')])], 0);
		await doubts.accept(doubts.left[0], true);
		expect(doubts.left).toHaveLength(1);
		expect(review.error).toBeTruthy();
	});

	it('have no place to show when they are of the page as a whole', () => {
		const about = { kind: 'length' as const, percent: 48 };
		expect(hasPlace(doubt('l', { about, named: undefined }))).toBe(false);
		const term = { kind: 'term' as const, written: 'médersa', translation: 'medersa' };
		expect(hasPlace(doubt('t', { about: term }))).toBe(true);
		// Cut at a line's end, the term is not found as the page writes it.
		expect(hasPlace(doubt('t', { about: term, named: undefined }))).toBe(false);
	});
});
