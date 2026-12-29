import { describe, expect, it } from 'vitest';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import { allPages, pagesToRead, pagesWords, shownPages, typedPages } from './pageRanges.js';

const chosen = [
	{ first: 24, last: 31 },
	{ first: 60, last: 60 }
];

describe('the pages chosen in a document', () => {
	it('are written as a field takes them, and shown as a page range is printed', () => {
		expect(typedPages(chosen)).toBe('24-31, 60');
		expect(shownPages(chosen)).toBe('24–31, 60');
		expect(typedPages([])).toBe('');
	});

	it('are counted in place of all it has', () => {
		expect(pagesToRead({ page_count: 62, chosen_pages: chosen })).toBe(9);
		expect(pagesToRead({ page_count: 62 })).toBe(62);
		expect(pagesToRead({ page_count: 62, chosen_pages: [] })).toBe(62);
		expect(pagesToRead({ page_count: null })).toBeNull();
	});

	it('are none when they are all of them', () => {
		expect(allPages([{ first: 1, last: 62 }], 62)).toBe(true);
		expect(allPages([{ first: 2, last: 62 }], 62)).toBe(false);
		expect(allPages(chosen, 62)).toBe(false);
		expect(allPages([{ first: 1, last: 3 }], null)).toBe(false);
	});

	it('are said beside the file’s name', () => {
		expect(pagesWords({ page_count: 62, chosen_pages: chosen }, en)).toBe('pages 24–31, 60 of 62');
		const one = [{ first: 60, last: 60 }];
		expect(pagesWords({ page_count: 62, chosen_pages: one }, en)).toBe('page 60 of 62');
		expect(pagesWords({ page_count: 62, chosen_pages: one }, fr)).toBe('page 60 sur 62');
		// A text has pages where it marks them, and passages where it does not.
		expect(pagesWords({ page_count: null, chosen_pages: chosen }, en)).toBe(
			'pages or passages 24–31, 60'
		);
		expect(pagesWords({ page_count: 62 }, en)).toBe('62 pages');
		expect(pagesWords({ page_count: null }, en)).toBe('');
	});
});
