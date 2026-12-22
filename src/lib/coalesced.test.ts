import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { coalesced } from './coalesced.js';

describe('coalesced readings', () => {
	beforeEach(() => void vi.useFakeTimers());
	afterEach(() => void vi.useRealTimers());

	it('reads at once, then once more for all that was asked meanwhile', async () => {
		const read = vi.fn(async () => undefined);
		const reading = coalesced(read, 1000);
		for (let i = 0; i < 50; i++) reading.ask();
		expect(read).toHaveBeenCalledTimes(1);
		await vi.advanceTimersByTimeAsync(1000);
		expect(read).toHaveBeenCalledTimes(2);
		await vi.advanceTimersByTimeAsync(5000);
		expect(read).toHaveBeenCalledTimes(2);
		reading.ask();
		expect(read).toHaveBeenCalledTimes(3);
	});

	it('never reads twice at once, and reads again after a slow one or a failed one', async () => {
		const ends: (() => void)[] = [];
		const read = vi.fn(
			() => new Promise<void>((done, fail) => ends.push(ends.length === 0 ? fail : done))
		);
		const reading = coalesced(read, 100);
		reading.ask();
		reading.ask();
		await vi.advanceTimersByTimeAsync(500);
		expect(read).toHaveBeenCalledTimes(1);
		ends[0]();
		await vi.advanceTimersByTimeAsync(0);
		expect(read).toHaveBeenCalledTimes(2);
	});

	it('stops with what asked', async () => {
		const read = vi.fn(async () => undefined);
		const reading = coalesced(read, 100);
		reading.ask();
		reading.ask();
		reading.end();
		await vi.advanceTimersByTimeAsync(500);
		reading.ask();
		expect(read).toHaveBeenCalledTimes(1);
	});
});
