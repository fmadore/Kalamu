import { describe, expect, it } from 'vitest';
import type { Entry } from './apparatus.js';
import { Readings } from './readings.svelte.js';

const entry = (id: number, start: number, lemma: string): Entry => ({
	id,
	line: 1,
	start,
	end: start + lemma.length,
	lemma,
	readings: []
});

function opened(entries: Entry[]) {
	let shown = entries;
	const readings = new Readings({
		entries: () => shown,
		textPane: () => null,
		comparePane: () => null
	});
	return { readings, shows: (next: Entry[]) => (shown = next) };
}

describe('the readings open when the text changes', () => {
	const before = [entry(0, 0, 'one'), entry(1, 4, 'two'), entry(2, 8, 'three')];

	it('stay at their own words, whatever number these then have', () => {
		const { readings, shows } = opened(before);
		readings.show(1, true);
		const keyBefore = readings.key;
		// The first difference is gone, and what stands there is longer by two.
		readings.follow(({ start, end }) => ({ start: start + 2, end: end + 2 }));
		shows([]);
		expect(readings.open).toBeNull();
		shows([entry(0, 6, 'two'), entry(1, 10, 'three')]);
		expect(readings.open?.lemma).toBe('two');
		expect(readings.selected).toBe(0);
		expect(readings.pinned).toBe(true);
		expect(readings.key).toBe(keyBefore);
		readings.show(1, true);
		expect(readings.key).not.toBe(keyBefore);
	});

	it('close when their words were changed', () => {
		const { readings } = opened(before);
		readings.show(1, true);
		readings.follow(() => null);
		expect(readings.selected).toBeNull();
		expect(readings.pinned).toBe(false);
	});

	it('closed, stay closed', () => {
		const { readings } = opened(before);
		readings.follow((at) => at);
		expect(readings.open).toBeNull();
	});
});
