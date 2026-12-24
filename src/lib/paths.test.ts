import { describe, expect, it, vi } from 'vitest';

import { offeredName } from './paths.js';

const save = vi.hoisted(() =>
	vi.fn<(options: { defaultPath: string }) => Promise<string | null>>(async () => null)
);
vi.mock('./dialogPlugin.js', () => ({ dialogPlugin: async () => ({ save }) }));
vi.mock('./tauri.js', () => ({ isTauri: () => true, api: {}, PRIVACY_URL: '' }));

const { pickJsonSave, pickTableSave, pickTextSave } = await import('./dialogs.js');

describe('a name offered for a file to save', () => {
	it('is one name, whatever a project or a prompt is called', () => {
		for (const [name, offered] of [
			['Missions 1998/1999', 'Missions 1998 1999'],
			['\\\\server\\share\\table', 'server share table'],
			['../../table', '.. .. table'],
			['C:\\Users\\me', 'C Users me'],
			['Who? What: “why”', 'Who What “why”'],
			['Letters. ', 'Letters'],
			['v1.2 of the prompt', 'v1.2 of the prompt'],
			['...', 'Kalamu'],
			['', 'Kalamu']
		]) {
			expect(offeredName(name), name).toBe(offered);
			expect(offeredName(name)).not.toMatch(/[\\/:]/);
		}
	});

	it('is what every save dialog offers', async () => {
		await pickJsonSave('\\\\server\\share\\prompt');
		await pickTableSave('Missions 1998/1999');
		await pickTextSave('Person 1-pseudonymised');
		expect(save.mock.calls.map(([o]) => o.defaultPath)).toEqual([
			'server share prompt.json',
			'Missions 1998 1999.xlsx',
			'Person 1-pseudonymised.txt'
		]);
	});
});
