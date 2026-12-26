import { describe, expect, it, vi } from 'vitest';

vi.mock('./tauri.js', () => ({ api: {}, openUrl: async () => undefined }));

const { app } = await import('./state.svelte.js');
const { holdToast, toast, undoFromToast, withdrawUndo, TOAST_ACTION_MS, TOAST_MS } =
	await import('./toast.svelte.js');

describe('toasts', () => {
	it('keeps a toast that offers to undo for twelve seconds, and while it is pointed at', () => {
		vi.useFakeTimers();
		try {
			const run = vi.fn();
			toast('IMG_0415.jpg left out of this job', { action: { label: 'Undo', run } });
			vi.advanceTimersByTime(TOAST_MS + 1000);
			expect(app.toast).toBe('IMG_0415.jpg left out of this job');
			// Pointed at, it stays however long; once left, its time starts again.
			holdToast('pointer', true);
			vi.advanceTimersByTime(TOAST_ACTION_MS * 2);
			expect(app.toast).not.toBeNull();
			holdToast('pointer', false);
			vi.advanceTimersByTime(TOAST_ACTION_MS - 1);
			expect(app.toast).not.toBeNull();
			vi.advanceTimersByTime(1);
			expect(app.toast).toBeNull();
			expect(run).not.toHaveBeenCalled();
			// A plain confirmation goes after four seconds.
			toast('Saved');
			vi.advanceTimersByTime(TOAST_MS);
			expect(app.toast).toBeNull();
		} finally {
			vi.useRealTimers();
		}
	});

	it('undoes from the keyboard what the toast shown offers to undo, and nothing else', () => {
		const run = vi.fn();
		toast('Saved');
		expect(undoFromToast()).toBe(false);
		toast('IMG_0415.jpg left out of this job', { action: { label: 'Undo', run } });
		expect(undoFromToast()).toBe(true);
		expect(run).toHaveBeenCalledOnce();
		expect(app.toast).toBeNull();
		expect(undoFromToast()).toBe(false);
	});

	it('undoes from the keyboard what a message replaced, within its twelve seconds', () => {
		vi.useFakeTimers();
		try {
			const run = vi.fn();
			toast('Region removed.', { action: { label: 'Undo', run } });
			toast('Job finished');
			expect(undoFromToast()).toBe(true);
			expect(run).toHaveBeenCalledOnce();
			expect(undoFromToast()).toBe(false);
			// Past its time, nothing.
			const late = vi.fn();
			toast('Region removed.', { action: { label: 'Undo', run: late } });
			vi.advanceTimersByTime(TOAST_ACTION_MS + 1);
			expect(undoFromToast()).toBe(false);
			expect(late).not.toHaveBeenCalled();
		} finally {
			vi.useRealTimers();
		}
	});

	it('withdraws an Undo that puts back whole what is changing again, shown or not', () => {
		vi.useFakeTimers();
		try {
			const run = vi.fn();
			const action = { label: 'Undo', run, whole: ['region 1', 'region a/2'] };
			toast('Region removed.', { action });
			// Another region changes, and other messages come: the Undo stands.
			withdrawUndo(['region 3']);
			toast('Job finished');
			expect(undoFromToast()).toBe(true);
			expect(run).toHaveBeenCalledOnce();

			// The same region changes, by any of its names, while its message shows: the message
			// stays its time without its button, though the focus was on that button.
			toast('Region removed.', { action });
			holdToast('focus', true);
			withdrawUndo(['region 9', 'region a/2']);
			expect(app.toast).toBe('Region removed.');
			expect(app.toastAction).toBeNull();
			expect(undoFromToast()).toBe(false);
			vi.advanceTimersByTime(TOAST_MS);
			expect(app.toast).toBeNull();

			// Or once another message took its place.
			toast('Region removed.', { action });
			toast('Job finished');
			withdrawUndo(['region 1']);
			expect(app.toast).toBe('Job finished');
			expect(undoFromToast()).toBe(false);
			expect(run).toHaveBeenCalledOnce();

			// An Undo that puts back only its own item is never withdrawn.
			const own = vi.fn();
			toast('IMG_0415.jpg left out of this job', { action: { label: 'Undo', run: own } });
			withdrawUndo(['region 1']);
			expect(undoFromToast()).toBe(true);
			expect(own).toHaveBeenCalledOnce();
		} finally {
			vi.useRealTimers();
		}
	});
});
