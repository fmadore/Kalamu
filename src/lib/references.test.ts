import { describe, expect, it } from 'vitest';
import type { ReferenceMatch } from './bindings/ReferenceMatch.js';
import { en, fr } from './i18n/index.js';
import { fillable, referenceLabel, setAsideLabel, startTicked, ticked } from './references.js';

function match(id: string, changes: number): ReferenceMatch {
	return {
		document: { id, title: id, file_name: `${id}.pdf` },
		reference: { place: 1, key: null, title: id, creator: null, year: null },
		by: 'file_name',
		plan: { document: id, parts: [], title: null, reference: false, changes },
		fill: { document: id, description: { creator: `Creator of ${id}` } }
	};
}

describe('references from a bibliography file', () => {
	it('starts with the matches that change something ticked', () => {
		const matches = [match('a', 2), match('b', 0), match('c', 1)];
		expect([...startTicked(matches)]).toEqual(['a', 'c']);
		expect(fillable(matches[1])).toBe(false);
	});

	it('fills only the ticked matches that change something, in their order', () => {
		const matches = [match('a', 2), match('b', 0), match('c', 1)];
		const fills = ticked(matches, new Set(['c', 'b', 'a']));
		expect(fills.map((f) => f.document)).toEqual(['a', 'c']);
		expect(ticked(matches, new Set(['c']))).toEqual([matches[2].fill]);
		expect(ticked(matches, new Set())).toEqual([]);
	});

	it('names a reference by its title, creator and year, or as untitled', () => {
		expect(
			referenceLabel(
				{
					place: 1,
					key: 'k',
					title: 'Islam and the State',
					creator: 'Traoré, Aminata',
					year: '2019'
				},
				en
			)
		).toBe('Islam and the State — Traoré, Aminata, 2019');
		expect(
			referenceLabel({ place: 2, key: null, title: null, creator: null, year: '1956' }, fr)
		).toBe('Référence sans titre — 1956');
	});

	it('says where an entry set aside is and why, in each language', () => {
		const entry = {
			place: 3,
			line: 28,
			key: 'kone_2015',
			reason: { kind: 'unclosed' as const }
		};
		expect(setAsideLabel(entry, en)).toBe(
			'Entry 3, line 28 (kone_2015): a brace or a quote is never closed'
		);
		expect(
			setAsideLabel(
				{ place: 4, line: null, key: null, reason: { kind: 'field', field: 'author' } },
				fr
			)
		).toBe('Entrée 4 : le champ « author » est illisible');
	});
});
