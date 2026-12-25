import { afterEach, describe, expect, it, vi } from 'vitest';

const ask = vi.fn(async () => false);
vi.mock('./tauri.js', () => ({ api: {}, openUrl: async () => undefined }));
vi.mock('./dialogs.js', () => ({ ask }));

const { draftHeld, guardDraft, leaveThen, screenOf } = await import('./nav.svelte.js');

describe('screens', () => {
	it('tells a screen changed apart from a change inside it (#461)', () => {
		const project = screenOf({ name: 'projects', projectId: 'p1', pane: 'documents' });
		expect(screenOf({ name: 'projects', projectId: 'p1', pane: 'search' })).toBe(project);
		expect(screenOf({ name: 'projects', projectId: 'p1', documentId: 'd1' })).toBe(project);
		expect(screenOf({ name: 'projects', projectId: 'p2' })).not.toBe(project);
		expect(screenOf({ name: 'projects' })).not.toBe(project);
		const page = screenOf({ name: 'review', jobId: 'j', sourceId: 's', index: 0 });
		expect(screenOf({ name: 'review', jobId: 'j', sourceId: 's', index: 3 })).toBe(page);
		expect(screenOf({ name: 'review', jobId: 'j', sourceId: 't' })).not.toBe(page);
		expect(screenOf({ name: 'jobs', jobId: 'j' })).not.toBe(screenOf({ name: 'jobs' }));
	});
});

describe('work not saved', () => {
	const releases: (() => void)[] = [];
	/** A draft on screen, dirty until dropped, lost by at least `lostBy`. */
	function draft(lostBy?: 'turn' | 'screen' | 'window') {
		const held = { dirty: true };
		releases.push(
			guardDraft({ dirty: () => held.dirty, discard: () => (held.dirty = false), lostBy })
		);
		return held;
	}
	afterEach(() => {
		releases.splice(0).forEach((release) => release());
		ask.mockReset().mockResolvedValue(false);
	});

	it('is asked about only by what would lose it', async () => {
		const correction = draft();
		const names = draft('screen');
		const brief = draft('window');
		const then = vi.fn();
		ask.mockResolvedValue(true);

		leaveThen(then, 'turn');
		await vi.waitFor(() => expect(then).toHaveBeenCalledTimes(1));
		expect([correction.dirty, names.dirty, brief.dirty]).toEqual([false, true, true]);
		// Nothing left that turning loses: done at once.
		leaveThen(then, 'turn');
		expect(then).toHaveBeenCalledTimes(2);
		expect(ask).toHaveBeenCalledTimes(1);

		leaveThen(then);
		await vi.waitFor(() => expect(then).toHaveBeenCalledTimes(3));
		expect([names.dirty, brief.dirty]).toEqual([false, true]);
		// The shell is still told, so the window's closing asks.
		expect(draftHeld()).toBe(true);
		leaveThen(then, 'window');
		await vi.waitFor(() => expect(then).toHaveBeenCalledTimes(4));
		expect(draftHeld()).toBe(false);
		expect(ask).toHaveBeenCalledTimes(3);
	});

	it('stays when the researcher keeps editing', async () => {
		const names = draft('screen');
		const then = vi.fn();
		leaveThen(then);
		await vi.waitFor(() => expect(ask).toHaveBeenCalledTimes(1));
		await Promise.resolve();
		expect(names.dirty).toBe(true);
		expect(then).not.toHaveBeenCalled();
	});
});
