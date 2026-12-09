import { afterEach, describe, expect, it, vi } from 'vitest';
import { copyLater, keepsOwnMenu, menuTarget } from './menu.js';

describe('the keys of a menu', () => {
	it('go round with the arrows', () => {
		expect(menuTarget(3, 0, 'ArrowDown')).toBe(1);
		expect(menuTarget(3, 2, 'ArrowDown')).toBe(0);
		expect(menuTarget(3, 0, 'ArrowUp')).toBe(2);
		expect(menuTarget(3, 1, 'ArrowUp')).toBe(0);
	});

	it('start from the first or the last when nothing has the focus', () => {
		expect(menuTarget(3, -1, 'ArrowDown')).toBe(0);
		expect(menuTarget(3, -1, 'ArrowUp')).toBe(1);
	});

	it('go to either end with Home and End, in every menu', () => {
		expect(menuTarget(4, 2, 'Home')).toBe(0);
		expect(menuTarget(4, 1, 'End')).toBe(3);
		// A name's menu has two items.
		expect(menuTarget(2, 0, 'End')).toBe(1);
		expect(menuTarget(2, 1, 'Home')).toBe(0);
	});

	it('leave every other key alone', () => {
		expect(menuTarget(3, 0, 'Enter')).toBe(-1);
		expect(menuTarget(3, 0, 'ArrowRight')).toBe(-1);
		expect(menuTarget(3, 0, 'a')).toBe(-1);
	});
});

describe('the webview’s own menu', () => {
	it('is kept on a selection and withheld where nothing is selected or written in', () => {
		expect(keepsOwnMenu(null, 'Bamako')).toBe(true);
		expect(keepsOwnMenu(null, '  ')).toBe(false);
		expect(keepsOwnMenu(null, '')).toBe(false);
	});
});

describe('a text copied once it is asked for', () => {
	afterEach(() => vi.unstubAllGlobals());

	/** A clipboard that keeps what it is given, as an item promised or as text. */
	function clipboard(items: boolean) {
		const kept: { text: string | null } = { text: null };
		const write = async (list: { parts: Record<string, Promise<Blob>> }[]) => {
			kept.text = await (await list[0].parts['text/plain']).text();
		};
		vi.stubGlobal('navigator', {
			clipboard: {
				...(items ? { write } : {}),
				writeText: async (t: string) => {
					kept.text = t;
				}
			}
		});
		if (items)
			vi.stubGlobal(
				'ClipboardItem',
				class {
					constructor(public parts: Record<string, Promise<Blob>>) {}
				}
			);
		else vi.stubGlobal('ClipboardItem', undefined);
		return kept;
	}

	it('is promised to the clipboard at once and given when it comes', async () => {
		const kept = clipboard(true);
		await copyLater(Promise.resolve('Page 1\n\nPage 2'));
		expect(kept.text).toBe('Page 1\n\nPage 2');
	});

	it('is written as text where the clipboard takes no promise', async () => {
		const kept = clipboard(false);
		await copyLater(Promise.resolve('texte'));
		expect(kept.text).toBe('texte');
	});

	it('writes nothing when the text cannot be had', async () => {
		const kept = clipboard(false);
		await expect(copyLater(Promise.reject(new Error('gone')))).rejects.toThrow('gone');
		expect(kept.text).toBeNull();
	});
});
