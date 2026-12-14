import { describe, expect, it } from 'vitest';
import type { Volume } from './bindings/Volume.js';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import { chosenCount, chosenPages, confirmAsked, describedBy, offeredFrom } from './library.js';

function volume(n: number): Volume {
	return {
		address: 'https://iiif.example.org/m.json',
		version: 3,
		label: 'Register',
		rights: {},
		metadata: [],
		offered: [
			{ field: 'shelfmark', value: 'MS. 1', from: 'Shelfmark' },
			{ field: 'url', value: 'https://iiif.example.org/m.json', from: 'address' }
		],
		// Canvases numbered from 2: a range is by place in the list, sent by canvas index.
		pages: Array.from({ length: n }, (_, i) => ({
			index: i + 2,
			id: `c${i}`,
			label: `f. ${i + 1}`,
			images: 1
		}))
	};
}

describe('pages chosen from a library’s volume', () => {
	it('sends nothing for all of them, and the canvases of a range', () => {
		const v = volume(10);
		expect(chosenPages(v, { all: true })).toEqual([]);
		expect(chosenCount(v, { all: true })).toBe(10);
		expect(chosenPages(v, { all: false, from: 3, to: 5 })).toEqual([4, 5, 6]);
		expect(chosenPages(v, { all: false, from: 5, to: 3 })).toEqual([4, 5, 6]);
		expect(chosenPages(v, { all: false, from: 9, to: 40 })).toEqual([10, 11]);
		expect(chosenPages(v, { all: false, from: 0, to: 1 })).toEqual([2]);
		expect(chosenCount(v, { all: false, from: 2, to: 2 })).toBe(1);
	});
});

describe('the manifest’s description', () => {
	it('says where each value came from, in both languages', () => {
		const [shelfmark, address] = volume(1).offered;
		expect(offeredFrom(shelfmark, en)).toBe('From the manifest (Shelfmark)');
		expect(offeredFrom(address, en)).toBe('From the manifest (its address)');
		expect(offeredFrom(address, fr)).toBe('Tiré du manifeste (son adresse)');
	});

	it('fills only the parts ticked that the researcher left empty', () => {
		const offered = volume(1).offered;
		expect(describedBy(offered, ['shelfmark', 'url'], { url: 'https://mine.example.org' })).toEqual(
			{ shelfmark: 'MS. 1', url: 'https://mine.example.org' }
		);
		expect(describedBy(offered, [], {})).toEqual({});
	});
});

describe('a volume of many pages', () => {
	it('is confirmed when the shell asks, and only then', () => {
		expect(confirmAsked({ id: 'library.confirm_many', params: { count: '412' } })).toBe(412);
		expect(confirmAsked({ id: 'library.refused', detail: 'HTTP 403' })).toBeNull();
		expect(confirmAsked('library.confirm_many')).toBeNull();
	});
});
