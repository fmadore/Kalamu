import { describe, expect, it } from 'vitest';
import {
	doubtText,
	nextToCheck,
	onPage,
	placeIn,
	placeName,
	printedWords,
	shownCells,
	startOf,
	valueText,
	wordsOf
} from './bibliography.js';
import type { CitedReference } from './bindings/CitedReference.js';
import type { Doubt } from './bindings/Doubt.js';
import type { ReferenceCell } from './bindings/ReferenceCell.js';
import type { ReferencePart } from './bindings/ReferencePart.js';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';

/** A reference read from these places, each a page and a row of it. */
function reference(
	key: string,
	places: [number, number][],
	more: Partial<CitedReference> = {}
): CitedReference {
	return {
		key,
		rows: places.map(([index, row]) => ({
			index,
			row,
			number: row,
			piece: { kind: 'page', number: index + 22 },
			printed: `${key} ${index}/${row}`
		})),
		cells: [],
		doubts: [],
		checked: false,
		left_out: false,
		to_check: false,
		...more
	};
}

const cell = (part: ReferencePart, value: string | string[], typed = false): ReferenceCell => ({
	key: part,
	part,
	value,
	typed
});

describe('the references of a page', () => {
	const list = [
		reference('a', [[0, 0]]),
		reference('b', [
			[0, 1],
			[1, 0]
		]),
		reference('c', [[1, 1]])
	];

	it('are those that begin on it, and the rest of one begun before', () => {
		expect(onPage(list, 0)).toEqual({ begun: [list[0], list[1]], rest: null });
		expect(onPage(list, 1)).toEqual({
			begun: [list[2]],
			rest: { reference: list[1], rows: [list[1].rows[1]] }
		});
		expect(onPage(list, 2)).toEqual({ begun: [], rest: null });
	});
});

describe('the next reference to check', () => {
	const asked = { to_check: true };
	const list = [
		reference('a', [[0, 0]]),
		reference('b', [[0, 1]], asked),
		reference('c', [[1, 0]]),
		reference('d', [[1, 1]], asked),
		reference('e', [[2, 0]])
	];
	const next = (from: string | null, delta: 1 | -1, index?: number) =>
		nextToCheck(list, from, delta, index)?.key;

	it('follows the one being read, and goes round', () => {
		expect(next('b', 1)).toBe('d');
		expect(next('d', 1)).toBe('b');
		expect(next('b', -1)).toBe('d');
		expect(next('d', -1)).toBe('b');
		expect(next('c', -1)).toBe('b');
	});

	it('starts from the page shown when none is being read', () => {
		expect(next(null, 1, 0)).toBe('b');
		expect(next(null, 1, 1)).toBe('d');
		expect(next(null, -1, 1)).toBe('b');
		// Nothing begins on the last page: the first again.
		expect(next(null, 1, 3)).toBe('b');
		expect(next(null, -1, 3)).toBe('d');
	});

	it('may be the one being read itself, when it is the last', () => {
		expect(nextToCheck([list[1]], 'b', 1)?.key).toBe('b');
	});

	it('is none once all are checked, or where none was read', () => {
		expect(nextToCheck([list[0], list[2]], 'a', 1)).toBeNull();
		expect(nextToCheck([], null, 1)).toBeNull();
	});
});

describe('the parts shown', () => {
	const cells = [
		cell('kind', 'Book'),
		cell('authors', ['Ba, M.', 'Fall, I.']),
		cell('date', ''),
		cell('title', 'Le fleuve'),
		cell('volume', ''),
		cell('doi', '', true),
		cell('doubt', 'the year is hard to read')
	];
	const shown = (one: Partial<CitedReference>, all = false) => {
		const { cells: parts, empty } = shownCells(reference('a', [[0, 0]], one), all);
		return { parts: parts.map((c) => c.part), empty };
	};

	it('are those that hold something, and one emptied by hand', () => {
		expect(shown({ cells })).toEqual({ parts: ['kind', 'authors', 'title', 'doi'], empty: 2 });
	});

	it('are also the one a doubt says is missing', () => {
		const doubts: Doubt[] = [{ kind: 'missing', part: 'date' }];
		expect(shown({ cells, doubts })).toEqual({
			parts: ['kind', 'authors', 'date', 'title', 'doi'],
			empty: 1
		});
	});

	it('are all of them when asked, but what the model said it doubted', () => {
		expect(shown({ cells }, true)).toEqual({
			parts: ['kind', 'authors', 'date', 'title', 'volume', 'doi'],
			empty: 2
		});
	});

	it('are the usual ones in a reference with nothing in it yet', () => {
		const none = (['kind', 'authors', 'date', 'title', 'container', 'volume'] as const).map((p) =>
			cell(p, p === 'authors' ? [] : '')
		);
		expect(shown({ cells: none })).toEqual({
			parts: ['kind', 'authors', 'date', 'title', 'container'],
			empty: 1
		});
	});

	it('are typed as one line, a list with semicolons', () => {
		expect(valueText(['Ba, M.', 'Fall, I.'])).toBe('Ba, M.; Fall, I.');
		expect(valueText('Le fleuve')).toBe('Le fleuve');
	});
});

describe('a doubt in words', () => {
	const doubts: Doubt[] = [
		{ kind: 'said', words: 'faded' },
		{ kind: 'missing', part: 'title' },
		{ kind: 'unclassified' },
		{ kind: 'repeated', part: 'authors' },
		{ kind: 'unresolved', part: 'authors' },
		{ kind: 'not_printed', part: 'title' },
		{ kind: 'malformed', part: 'doi' },
		{ kind: 'in_two', part: 'title' },
		{ kind: 'several' },
		{ kind: 'gap', from: 4, to: 4 },
		{ kind: 'gap', from: 4, to: 6 },
		{ kind: 'start_missing' },
		{ kind: 'end_missing' }
	];

	it('names the part by its column, in English', () => {
		expect(doubts.map((d) => doubtText(d, (part) => `[${part}]`, en))).toEqual([
			'The model says: faded',
			'Missing: [title]',
			'Kind of work not known',
			'[authors]: a dash, read as those of the reference before',
			'[authors]: a dash, and nothing says for whom',
			'[title]: not among the printed words',
			'[doi]: not in the form it should have',
			'[title]: put together from two pieces',
			'May be several references read as one',
			'Number 4 of the list is missing before it',
			'Numbers 4 to 6 of the list are missing before it',
			'May begin on the page before, which was not read',
			'Its end may be missing'
		]);
	});

	it('is said in French too, each its own way', () => {
		const said = doubts.map((d) => doubtText(d, (part) => `[${part}]`, fr));
		expect(new Set(said).size).toBe(doubts.length);
		expect(said[1]).toBe('Manque\u00a0: [title]');
		expect(said[9]).toBe('Le numéro 4 de la liste manque avant elle');
	});
});

describe('the words as printed', () => {
	it('are those of every page it runs over', () => {
		const one = reference('a', [
			[0, 0],
			[1, 0]
		]);
		expect(printedWords(one)).toBe('a 0/0 a 1/0');
	});

	it('are named by their first ones, cut between two words', () => {
		expect(startOf('Ba, M. (2019). Le fleuve.')).toBe('Ba, M. (2019). Le fleuve.');
		expect(startOf('Ba, M. (2019). Le fleuve et ses rives.', 25)).toBe('Ba, M. (2019). Le fleuve…');
		expect(startOf('https://example.org/a-very-long-address', 10)).toBe(
			'https://example.org/a-very-long-address'
		);
		expect(startOf('  ')).toBe('');
	});

	it('are cut into words that keep their place', () => {
		const text = 'Bâ, A.  (1980) كتاب';
		const words = wordsOf(text);
		expect(words.map((w) => w.word)).toEqual(['Bâ,', 'A.', '(1980)', 'كتاب']);
		expect(words.every(({ word, at }) => text.startsWith(word, at))).toBe(true);
	});

	it('say where they are, a page or a passage', () => {
		expect(placeName({ index: 0, piece: { kind: 'page', number: 22 } }, en)).toBe('page 22');
		expect(placeName({ index: 0, piece: { kind: 'passage', number: 9 } }, en)).toBe('passage 9');
	});
});

describe('the place of a reference in a text', () => {
	const text =
		'Bibliographie\n\nTouré, A. (2019), Le hajj et l’État :\nune correspondance admi-\nnistrative, 1952–1958, Bamako.\n\nBâ, A. (1980). Vie.';
	const at = (printed: string) => {
		const found = placeIn(text, printed);
		return found && text.slice(found.start, found.end);
	};

	it('is its words, whatever the line breaks', () => {
		expect(at('Bâ, A. (1980). Vie.')).toBe('Bâ, A. (1980). Vie.');
		expect(at('Touré, A. (2019), Le hajj et l’État : une correspondance')).toBe(
			'Touré, A. (2019), Le hajj et l’État :\nune correspondance'
		);
	});

	it('is where its first words are when the text does not have them all', () => {
		expect(
			at('Touré, A. (2019), Le hajj et l’État : une correspondance administrative, 1952–1958')
		).toBe('Touré, A. (2019), Le hajj et l’État :\nune correspondance');
		expect(at('Touré, A. (2019), Le hajj et l’Etat de quelque chose tout autre')).toBe(
			'Touré, A. (2019), Le hajj'
		);
	});

	it('is none when they are not there', () => {
		expect(at('Kaboré, S. (2020). L’école franco-arabe au Burkina Faso')).toBeNull();
		expect(at('')).toBeNull();
		expect(at('   ')).toBeNull();
	});
});
