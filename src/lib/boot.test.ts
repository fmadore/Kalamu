import { describe, expect, it, vi } from 'vitest';
import type { Settings } from './bindings/Settings.js';

// The app's answers after a command `kalamu-cli` handed to it changed them.
const shell = vi.hoisted(() => ({ settings: {} as unknown, keys: [] as unknown[], labels: 0 }));
vi.mock('./tauri.js', () => ({
	api: {
		getSettings: async () => shell.settings,
		keyStatus: async () => shell.keys,
		setShellLabels: async () => {
			shell.labels++;
		}
	},
	on: {},
	onDragging: async () => () => undefined,
	openUrl: async () => undefined
}));

const { app, serversChanged } = await import('./state.svelte.js');
const { applyStateChanged } = await import('./boot.svelte.js');

describe('what the command line changed through the app', () => {
	it('has the settings read again, so a save from the window does not put the old ones back', async () => {
		app.settings = { language: 'en', theme: 'light' } as unknown as Settings;
		shell.settings = { language: 'en', theme: 'dark' };
		applyStateChanged('settings');
		await vi.waitFor(() => expect(app.settings?.theme).toBe('dark'));
		// The language did not move: the words outside the window are not sent again.
		expect(shell.labels).toBe(0);
		shell.settings = { language: 'fr', theme: 'dark' };
		applyStateChanged('settings');
		await vi.waitFor(() => expect(app.locale).toBe('fr'));
		expect(shell.labels).toBe(1);
	});

	it('has the keys read again, and the servers listed again by what lists them', async () => {
		shell.keys = [{ provider: 'gemini', saved: true }];
		applyStateChanged('keys');
		await vi.waitFor(() => expect(app.keys).toEqual(shell.keys));
		const before = serversChanged.times;
		applyStateChanged('servers');
		expect(serversChanged.times).toBe(before + 1);
	});
});
