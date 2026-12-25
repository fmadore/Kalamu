import { describe, expect, it } from 'vitest';
import { byHand, collate, findTerm, holdsWords } from './analysis.js';

const a = {
	siglum: 'a',
	answers: [
		{ key: 'places', value: ['Bamako', 'Ségou'] },
		{ key: 'tone', value: 'Neutral', reason: 'Factual.' }
	]
};
const b = {
	siglum: 'b',
	answers: [
		{ key: 'places', value: ['bamako', 'Dakar'] },
		{ key: 'tone', value: 'Negative' }
	]
};

describe('analysis collation', () => {
	it('gives each list item the sigla of the set-ups that found it', () => {
		expect(collate('places', [a, b])).toEqual([
			{ value: 'Bamako', sigla: ['a', 'b'] },
			{ value: 'Ségou', sigla: ['a'] },
			{ value: 'Dakar', sigla: ['b'] }
		]);
	});

	it('takes an accent written in one character or in two for the same value', () => {
		const apart = { siglum: 'c', answers: [{ key: 'places', value: ['Se\u0301gou'] }] };
		expect(collate('places', [a, apart])).toEqual([
			{ value: 'Bamako', sigla: ['a'] },
			{ value: 'Ségou', sigla: ['a', 'c'] }
		]);
	});

	it('groups whole answers to a choice and skips empty ones', () => {
		expect(collate('tone', [a, b])).toEqual([
			{ value: 'Neutral', sigla: ['a'] },
			{ value: 'Negative', sigla: ['b'] }
		]);
		expect(collate('tone', [{ siglum: 'c', answers: [{ key: 'tone', value: ' ' }] }])).toEqual([]);
	});

	it('tells the names the researcher wrote from those a model listed', () => {
		const models = [a.answers, b.answers];
		expect(byHand('places', 'DAKAR ', models)).toBe(false);
		expect(byHand('places', 'Ségou', models)).toBe(false);
		expect(byHand('places', 'Kankan', models)).toBe(true);
		expect(byHand('people', 'Kankan', models)).toBe(true);
		expect(byHand('places', 'Kankan', [])).toBe(true);
	});

	it('marks every occurrence of a term in the source text', () => {
		expect(findTerm('À Bamako, la mosquée de bamako.', 'Bamako')).toEqual([
			{ text: 'À ', hit: false },
			{ text: 'Bamako', hit: true },
			{ text: ', la mosquée de ', hit: false },
			{ text: 'bamako', hit: true },
			{ text: '.', hit: false }
		]);
		expect(findTerm('a (b) c', '(b)')).toEqual([
			{ text: 'a ', hit: false },
			{ text: '(b)', hit: true },
			{ text: ' c', hit: false }
		]);
		// Accents and capitals are forgiven, as in the review's search.
		expect(findTerm('Ségou, puis SEGOU', 'segou').filter((p) => p.hit)).toHaveLength(2);
		expect(findTerm('Bamako', '')).toEqual([{ text: 'Bamako', hit: false }]);
	});

	it('tells the fields whose answers or reasons hold the words searched for', () => {
		expect(holdsWords('places', [a, b], 'dakar')).toBe(true);
		expect(holdsWords('places', [a, b], 'segou')).toBe(true);
		expect(holdsWords('tone', [a, b], 'factual')).toBe(true);
		expect(holdsWords('tone', [a, b], 'dakar')).toBe(false);
		expect(holdsWords('missing', [a, b], 'dakar')).toBe(false);
	});
});
