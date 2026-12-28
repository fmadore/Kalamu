import { describe, expect, it } from 'vitest';
import { drawnWith, nextRows, PAGE_ROWS, Paging, rowIndex, rowPlaces } from './paging.svelte.js';
import { largeRows, progressOf } from './dev/mockLarge.js';

describe('a long table drawn a page at a time', () => {
	it('draws the first page, then more on asking, and starts again when reset', () => {
		const all = Array.from({ length: 450 }, (_, i) => i);
		const paging = new Paging();
		expect(paging.of(all)).toHaveLength(PAGE_ROWS);
		expect(paging.next(all.length)).toBe(PAGE_ROWS);
		paging.more();
		expect(paging.of(all)).toHaveLength(400);
		expect(paging.next(all.length)).toBe(50);
		paging.more();
		expect(paging.of(all)).toBe(all);
		expect(paging.next(all.length)).toBe(0);
		paging.reset();
		expect(paging.of(all)).toHaveLength(PAGE_ROWS);
	});

	it('says how many rows more would add, and where a row stands under the header', () => {
		expect(nextRows(10, 200)).toBe(0);
		expect(nextRows(250, 200)).toBe(50);
		expect(nextRows(1000, 200, 100)).toBe(100);
		expect(rowIndex(0)).toBe(2);
	});

	it('draws rows further down that must be seen, each with its place, a page of them at most', () => {
		const all = Array.from({ length: 1000 }, (_, i) => i);
		const far = drawnWith(all, 200, (n) => n === 3 || n === 437 || n === 937);
		expect(far.map((d) => d.at)).toEqual([...all.slice(0, 200), 437, 937]);
		expect(far.every((d) => d.row === d.at)).toBe(true);
		// More asked for: the one now among the first is drawn once, in its place.
		expect(drawnWith(all, 600, (n) => n === 437).map((d) => d.at)).toEqual(all.slice(0, 600));
		expect(drawnWith(all, 200, () => true)).toHaveLength(2 * PAGE_ROWS);
		expect(drawnWith(all, 200, () => true, 5).at(-1)).toEqual({ row: 204, at: 204 });
		expect(drawnWith(all.slice(0, 3), 200, () => false)).toHaveLength(3);
		expect(drawnWith([], 200, () => true)).toEqual([]);
	});

	it('counts the rows opened under others, before a row and in the whole table', () => {
		const open = new Set(['b', 'c']);
		expect(rowPlaces(['a', 'b', 'c', 'd'], (row) => open.has(row))).toEqual({
			at: [2, 3, 5, 7],
			count: 7
		});
		expect(rowPlaces(['a', 'b'], () => false)).toEqual({ at: [2, 3], count: 3 });
		expect(rowPlaces([], () => true)).toEqual({ at: [], count: 1 });
	});
});

describe("the mock's large sample", () => {
	it('is asked for in the address, within a limit', () => {
		expect(largeRows('?mock')).toBe(0);
		expect(largeRows('?mock&rows=3000')).toBe(3000);
		expect(largeRows('?rows=1e9')).toBe(50_000);
		expect(largeRows('?rows=nope')).toBe(0);
	});

	it("counts a job's pieces as the store does", () => {
		const piece = (setup: string, source: string, status: string, error: string | null = null) =>
			({ setup_id: setup, source_id: source, status, error }) as const;
		const progress = progressOf(
			[
				piece('a', 'one', 'done'),
				piece('a', 'one', 'cached'),
				piece('a', 'one', 'failed', 'refused'),
				piece('a', 'one', 'failed', 'refused'),
				piece('b', 'one', 'submitted'),
				piece('a', 'two', 'submitted')
			] as Parameters<typeof progressOf>[0],
			['one']
		);
		expect(progress.held).toBe(2);
		expect(progress.failed_sources).toEqual(['one']);
		expect(progress.files).toEqual([
			{
				source_id: 'one',
				setup_id: 'a',
				total: 4,
				done: 2,
				failed: 2,
				errors: [{ error: 'refused' }]
			},
			{ source_id: 'one', setup_id: 'b', total: 1, done: 0, failed: 0, errors: [] }
		]);
	});
});
