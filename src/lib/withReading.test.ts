import { describe, expect, it } from 'vitest';
import { apparatus } from './apparatus.js';
import type { DiffSpan } from './bindings/DiffSpan.js';
import { placeAfter, readingIn, replace, withReading } from './withReading.js';

/** The entry for the words of `base` from `start`, `lemma` long, as the apparatus keys it. */
const at = (base: string, lemma: string, from = 0) => {
	const start = base.indexOf(lemma, from);
	return { start, end: start + lemma.length, lemma };
};

describe('a reading taken into the text', () => {
	it('replaces words at the start, in the middle and at the end', () => {
		const base = 'Le minaret est haut';
		expect(withReading(base, at(base, 'Le'), 'La')).toBe('La minaret est haut');
		expect(withReading(base, at(base, 'minaret'), 'marché')).toBe('Le marché est haut');
		expect(withReading(base, at(base, 'haut'), 'bas')).toBe('Le minaret est bas');
	});

	it('counts places as the interface does, in UTF-16 units, through accents, Arabic and emoji', () => {
		const base = 'Écoute 🎧 الإمام à Bobo';
		expect(withReading(base, at(base, 'الإمام'), 'الشيخ')).toBe('Écoute 🎧 الشيخ à Bobo');
		expect(withReading(base, at(base, 'à'), 'de')).toBe('Écoute 🎧 الإمام de Bobo');
		expect(withReading(base, at(base, '🎧'), '📻')).toBe('Écoute 📻 الإمام à Bobo');
		expect(withReading(base, at(base, 'Écoute'), 'Écouté')).toBe('Écouté 🎧 الإمام à Bobo');
	});

	it('takes a reading with accents and emoji in the place of plain words', () => {
		const base = 'a cafe here';
		expect(withReading(base, at(base, 'cafe'), 'café ☕')).toBe('a café ☕ here');
	});

	it('takes an empty reading by leaving the words out with one of the spaces around them', () => {
		const base = 'one two three';
		expect(withReading(base, at(base, 'two'), '')).toBe('one three');
		expect(withReading(base, at(base, 'one'), '')).toBe('two three');
		expect(withReading(base, at(base, 'three'), '')).toBe('one two');
		expect(withReading(base, at(base, 'one two'), '')).toBe('three');
	});

	it('leaves no space at either end of a line, nor before punctuation, for an empty reading', () => {
		const base = 'one two\nthree four';
		expect(withReading(base, at(base, 'two'), '')).toBe('one\nthree four');
		expect(withReading(base, at(base, 'three'), '')).toBe('one two\nfour');
		const comma = 'one two, three';
		expect(withReading(comma, at(comma, 'two'), '')).toBe('one, three');
		// French keeps its space before a colon.
		const colon = 'il dit : non';
		expect(withReading(colon, at(colon, 'dit'), '')).toBe('il : non');
	});

	it('keeps the spaces when nothing is left out, or the reading is not empty', () => {
		const base = 'one two three';
		expect(withReading(base, { start: 3, end: 3, lemma: '' }, '')).toBe(base);
		expect(withReading(base, at(base, 'two'), 'deux')).toBe('one deux three');
	});

	it('puts words another witness adds where the empty lemma stands', () => {
		const base = 'one three';
		expect(withReading(base, { start: 3, end: 3, lemma: '' }, ' two')).toBe('one two three');
		expect(withReading(base, { start: 0, end: 0, lemma: '' }, 'zero ')).toBe('zero one three');
		expect(withReading(base, { start: 9, end: 9, lemma: '' }, ' four')).toBe('one three four');
	});

	it('keeps punctuation shared by every reading after the reading taken', () => {
		const base = 'Il vit le minaret. Puis';
		const [entry] = apparatus(base, [
			{
				siglum: 'b',
				spans: [
					{ kind: 'same', text: 'Il vit le ' },
					{ kind: 'removed', text: 'minaret.' },
					{ kind: 'added', text: 'marché.' },
					{ kind: 'same', text: ' Puis' }
				]
			}
		]);
		expect(entry.lemma).toBe('minaret');
		expect(base.slice(entry.start, entry.end)).toBe('minaret.');
		expect(entry.readings[0].text).toBe('marché');
		expect(withReading(base, entry, entry.readings[0].text)).toBe('Il vit le marché. Puis');
	});

	it('keeps a whole lemma of shared punctuation when the reading is empty', () => {
		const base = 'Fin. Puis';
		expect(withReading(base, { start: 3, end: 4, lemma: '' }, '!')).toBe('Fin!. Puis');
	});

	it('keeps no tail when the lemma is not what the text holds at that place', () => {
		// A stale entry: its words are replaced whole, whatever they were.
		const base = 'Le minaret est haut';
		expect(withReading(base, { start: 3, end: 10, lemma: 'marché' }, 'toit')).toBe(
			'Le toit est haut'
		);
	});

	it('appends past the end of the text, as slicing does', () => {
		expect(withReading('abc', { start: 5, end: 7, lemma: '' }, 'z')).toBe('abcz');
	});

	it('keeps the words added apart from those around them', () => {
		const taken = (base: string, spans: DiffSpan[]) => {
			const [entry] = apparatus(base, [{ siglum: 'b', spans }]);
			return withReading(base, entry, entry.readings[0].text);
		};
		const same = (text: string): DiffSpan => ({ kind: 'same', text });
		const added = (text: string): DiffSpan => ({ kind: 'added', text });
		expect(taken('one three', [same('one '), added('two '), same('three')])).toBe('one two three');
		expect(taken('one three', [same('one'), added(' two'), same(' three')])).toBe('one two three');
		expect(taken('one', [same('one'), added(' two')])).toBe('one two');
		// A line one model left out comes with its line break.
		expect(taken('a\nc', [same('a\n'), added('b\n'), same('c')])).toBe('a\nb\nc');
		expect(taken('a\n\nc', [same('a'), added('\n\nb'), same('\n\nc')])).toBe('a\n\nb\n\nc');
		// The researcher's own words, typed where the text has none.
		expect(withReading('one three', { start: 4, end: 4, lemma: '' }, 'two')).toBe('one two three');
	});
});

describe('a place once another reading is in the text', () => {
	const base = 'Le vieux minaret est haut.';
	/** The words at `lemma`'s place once `text` is taken at `other`'s; none when it is lost. */
	const after = (lemma: string, other: string, text: string) => {
		const by = readingIn(base, at(base, other), text);
		const place = placeAfter(at(base, lemma), by);
		return place && replace(base, by).slice(place.start, place.end);
	};

	it('moves with the words before it, longer, shorter or left out, and not with those after', () => {
		for (const text of ['Le très vieux et très blanc', 'Un', '']) {
			expect(after('haut', 'Le vieux', text)).toBe('haut');
			expect(after('Le', 'minaret', text)).toBe('Le');
			expect(after('est', 'minaret', text)).toBe('est');
			expect(after('vieux', 'minaret', text)).toBe('vieux');
		}
		expect(after('haut', 'est', 'était')).toBe('haut');
	});

	it('is lost when its own words changed, in whole or in part', () => {
		for (const other of ['minaret', 'vieux minaret', 'Le vieux minaret est']) {
			expect(after('minaret', other, 'marché')).toBeNull();
		}
		expect(after('vieux minaret', 'minaret', 'marché')).toBeNull();
	});

	it('holds beside words added at its edge, and is lost where they were added at the place itself', () => {
		const added = { start: 3, end: 3, put: 'très ' };
		expect(placeAfter({ start: 3, end: 8 }, added)).toEqual({ start: 8, end: 13 });
		expect(placeAfter({ start: 0, end: 3 }, added)).toEqual({ start: 0, end: 3 });
		expect(placeAfter({ start: 3, end: 3 }, added)).toBeNull();
		// Nothing was put there after all.
		expect(placeAfter({ start: 3, end: 3 }, { ...added, put: '' })).toEqual({ start: 3, end: 3 });
	});

	it('is the one chosen where the same words come again', () => {
		const words = 'de de de la ville';
		const second = { start: 3, end: 5, lemma: 'de' };
		const by = readingIn(words, at(words, 'de'), '');
		const place = placeAfter(second, by);
		expect(replace(words, by)).toBe('de de la ville');
		expect(place).toEqual({ start: 0, end: 2 });
		const both = place && withReading(replace(words, by), { ...second, ...place }, 'dans');
		expect(both).toBe('dans de la ville');
	});
});

describe('a reading taken into a table written in HTML', () => {
	const row = '<table><tr><td>12</td><td>14</td><td>16</td></tr></table>';

	it('replaces a cell’s words and adds a cell or a row as another way of writing it does', () => {
		expect(withReading(row, at(row, '14'), '15')).toBe(row.replace('14', '15'));
		const more = '<tr><td>Kayes</td></tr>';
		const end = row.indexOf('</table>');
		expect(withReading(row, { start: end, end, lemma: '' }, more)).toBe(
			row.replace('</table>', `${more}</table>`)
		);
		const cell = at(row, '<td>14</td>');
		expect(withReading(row, cell, '')).toBe(row.replace('<td>14</td>', ''));
	});

	it('keeps its cells when the reading does not say how the table is made', () => {
		// The witness has no cell of its own there: its figure still goes where 14 stands.
		expect(withReading(row, at(row, '</td><td>14'), '15')).toBe(row.replace('14', '15'));
		const two = at(row, '14</td><td>16');
		expect(withReading(row, two, '15 | 17')).toBe(row.replace('14', '15').replace('16', '17'));
		expect(withReading(row, two, '| 15 | 17 | 18 |')).toBe(
			row.replace('14', '15').replace('16', '17 18')
		);
		expect(withReading(row, two, '15')).toBe(row.replace('14', '15').replace('16', ''));
	});

	it('puts words into the empty cells where the table had none, and joins no two figures', () => {
		const empty = '<table><tr><td>12</td><td></td><td>16</td></tr></table>';
		const cells = at(empty, '</td><td></td><td>');
		expect(withReading(empty, cells, '| 14 |')).toBe(row);
		expect(withReading(row, at(row, '</td><td>14</td><td>'), '')).toBe(
			'<table><tr><td>12 16</td></tr></table>'
		);
		expect(withReading(row, at(row, '</td><td>'), '13')).toBe(row.replace('12', '12 13'));
	});
});
