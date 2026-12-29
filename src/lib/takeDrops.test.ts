import { describe, expect, it, vi } from 'vitest';

const window = vi.hoisted(() => ({ handlers: new Set<(paths: string[]) => void>() }));
vi.mock('./tauri.js', () => ({
	api: {},
	openUrl: async () => undefined,
	onDrop: async (handler: (paths: string[]) => void) => {
		window.handlers.add(handler);
		return () => window.handlers.delete(handler);
	},
	listenWhileMounted: (subscribe: () => Promise<() => void>) => {
		const subscribed = subscribe();
		return () => void subscribed.then((stop) => stop());
	}
}));

const { app, takeDrops } = await import('./state.svelte.js');

describe('files dropped on the window', () => {
	it('go to the dialog over a page, then to the page again once it is closed', async () => {
		const drop = (path: string) => window.handlers.forEach((handler) => handler([path]));
		const got: string[] = [];
		const leavePage = takeDrops('Add to the job', ([p]) => got.push(`page ${p}`));
		await Promise.resolve();
		drop('1.jpg');
		const closeDialog = takeDrops('Import', ([p]) => got.push(`dialog ${p}`));
		await Promise.resolve();
		expect(app.dropTarget?.label).toBe('Import');
		drop('2.srt');
		closeDialog();
		await Promise.resolve();
		expect(app.dropTarget?.label).toBe('Add to the job');
		drop('3.jpg');
		expect(got).toEqual(['page 1.jpg', 'dialog 2.srt', 'page 3.jpg']);
		leavePage();
		await Promise.resolve();
		expect(app.dropTarget).toBeNull();
		expect(window.handlers.size).toBe(0);
	});
});
