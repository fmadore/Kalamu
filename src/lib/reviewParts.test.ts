// The parts a text's review turns through, where two set-ups cut one recording otherwise (#642).

import { describe, expect, it } from 'vitest';
import type { PieceRef } from './bindings/PieceRef.js';
import type { PieceView } from './bindings/PieceView.js';
import { cutOtherwise, partsOf, samePart } from './reviewParts.js';

const minutes = (index: number, from: number, to: number): PieceRef => ({
	kind: 'segment',
	index,
	start_ms: from * 60_000,
	end_ms: to * 60_000
});
const view = (setup_id: string, index: number, piece: PieceRef) =>
	({ setup_id, index, piece }) as PieceView;
/** The set-ups that read each part, by the part's number. */
const read = (views: PieceView[], lead: string | undefined) =>
	partsOf(views, lead).map((p) => [p.index, p.views.map((v) => `${v.setup_id}${v.index}`)]);

const halves = [view('a', 0, minutes(0, 0, 21)), view('a', 1, minutes(1, 21, 42))];
const thirds = [
	view('b', 0, minutes(0, 0, 14)),
	view('b', 1, minutes(1, 14, 28)),
	view('b', 2, minutes(2, 28, 42))
];

describe('what stands side by side in a review', () => {
	it('is what was read of the same pages, the text shown first', () => {
		const page = (setup: string, n: number) => view(setup, n - 1, { kind: 'page', number: n });
		const views = [page('a', 1), page('b', 1), page('a', 2), page('b', 2)];
		expect(read(views, 'b')).toEqual([
			[0, ['b0', 'a0']],
			[1, ['b1', 'a1']]
		]);
		expect(cutOtherwise(views, partsOf(views, 'b')[0], 'a')).toBeNull();
	});

	it('is never two pieces of one number that hold other minutes', () => {
		const views = [...halves, ...thirds];
		expect(read(views, 'a')).toEqual([
			[0, ['a0']],
			[1, ['a1']]
		]);
		expect(read(views, 'b')).toEqual([
			[0, ['b0']],
			[1, ['b1']],
			[2, ['b2']]
		]);
	});

	it('is the same minutes under another number', () => {
		// Both end on the same fourteen minutes.
		const other = [view('c', 0, minutes(0, 0, 28)), view('c', 1, minutes(1, 28, 42))];
		expect(read([...thirds, ...other], 'c')).toEqual([
			[0, ['c0']],
			[1, ['c1', 'b2']]
		]);
	});

	it('says where a set-up that cut the recording otherwise holds the moment shown', () => {
		const views = [...halves, ...thirds];
		const [first, second] = partsOf(views, 'a');
		expect(cutOtherwise(views, first, 'b')).toBe(0);
		expect(cutOtherwise(views, second, 'b')).toBe(1);
		// One that has read nothing yet has nothing to show.
		expect(cutOtherwise(views, second, 'c')).toBeNull();
		expect(cutOtherwise(views, undefined, 'b')).toBeNull();
	});

	it('holds a failure of the whole file at each part', () => {
		const failed = view('d', 0, { kind: 'whole' });
		expect(read([...halves, failed], 'a')).toEqual([
			[0, ['a0', 'd0']],
			[1, ['a1', 'd0']]
		]);
	});

	it('goes by the others’ numbers while the set-up shown has read nothing', () => {
		expect(read([...halves], 'b')).toEqual([
			[0, ['a0']],
			[1, ['a1']]
		]);
		expect(partsOf([], 'a')).toEqual([]);
	});
});

describe('the same part of a source', () => {
	it('is told by what it holds, whatever its number', () => {
		expect(samePart(minutes(0, 14, 28), minutes(1, 14, 28))).toBe(true);
		expect(samePart(minutes(0, 0, 14), minutes(0, 0, 21))).toBe(false);
		const left: PieceRef = { kind: 'page', number: 2, half: 'left' };
		expect(samePart(left, { ...left })).toBe(true);
		expect(samePart(left, { kind: 'page', number: 2 })).toBe(false);
		expect(samePart({ kind: 'passage', number: 2 }, { kind: 'passage', number: 2 })).toBe(true);
		expect(samePart({ kind: 'passage', number: 2 }, { kind: 'whole' })).toBe(false);
		const turns: PieceRef = { kind: 'turns', number: 1, first: 1, last: 40 };
		expect(samePart(turns, { ...turns, last: 80 })).toBe(false);
	});
});
