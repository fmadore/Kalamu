import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import { isWanted, languageData, languageRows } from './offlineLanguages.js';

const data = (id: string, over: Partial<OfflineModel> = {}): OfflineModel => ({
	id,
	bytes: 1_000_000,
	installed: false,
	downloading: false,
	downloaded_bytes: 0,
	in_use: false,
	languages: [id],
	...over
});
const catalog = {
	languages: [
		{ code: 'uz', name: 'Uzbek' },
		{ code: 'fr', name: 'French' },
		{ code: 'kk', name: 'Kazakh' },
		{ code: 'ar', name: 'Arabic' }
	]
} as unknown as Catalog;
const ids = (rows: { status: OfflineModel }[]) => rows.map(({ status }) => status.id);

describe('Tesseract’s languages', () => {
	it('are listed by name, a script shared by several after them', () => {
		const listed = languageData(catalog, [
			data('latin', { languages: ['fr', 'uz'] }),
			data('uz'),
			data('ar'),
			data('kk')
		]);
		expect(ids(listed)).toEqual(['ar', 'kk', 'uz', 'latin']);
		expect(listed[1].name).toBe('Kazakh');
	});

	it('are rows once kept, just asked for or named by New job; the others are found by name', () => {
		const listed = languageData(catalog, [
			data('ar', { installed: true }),
			data('fr', { downloaded_bytes: 10 }),
			data('kk'),
			data('uz')
		]);
		expect(ids(languageRows(listed, [], null).kept)).toEqual(['ar', 'fr']);
		expect(ids(languageRows(listed, ['kk'], null).kept)).toEqual(['ar', 'fr', 'kk']);
		expect(ids(languageRows(listed, [], 'uz').offered)).toEqual(['kk']);
	});

	it('are no longer asked for once downloaded', () => {
		expect(isWanted(data('kk'), ['kk'])).toBe(true);
		expect(isWanted(data('kk', { installed: true }), ['kk'])).toBe(false);
	});
});
