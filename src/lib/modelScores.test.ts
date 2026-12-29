import { describe, expect, it } from 'vitest';

import type { AskedWith } from './bindings/AskedWith.js';
import type { ModelScore } from './bindings/ModelScore.js';
import type { SamePages } from './bindings/SamePages.js';
import type { TaskScores } from './bindings/TaskScores.js';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import { answerOf, askedWith, besides, namesOf, promptOf, sharing } from './modelScores.js';

const PLAIN: AskedWith = {
	reasoning: null,
	temperature: null,
	line_breaks: 'running_text',
	several_pages: false,
	with_page: false,
	names_given: false,
	speakers: false,
	timestamps: false
};

const model = (id: string, over: Partial<ModelScore> = {}): ModelScore => ({
	id,
	provider: 'gemini',
	model: `model-${id}`,
	preset_id: 'printed-document',
	prompt: 'Printed text',
	prompt_since: null,
	asked_with: PLAIN,
	checked: 20,
	cer: 0.01,
	wer: 0.03,
	unscored: 0,
	cost_usd: 0.001,
	last_job: 'job',
	last_job_name: 'Letters',
	last_used: Date.UTC(2026, 11, 3),
	reads_best: false,
	...over
});

/** `fewer` beside `more` on so many pages. */
const pair = (fewer: string, more: string, pages: number, even = false): SamePages => ({
	pages,
	fewer: { id: fewer, cer: 0.01, wer: 0.03 },
	more: { id: more, cer: even ? 0.01 : 0.03, wer: even ? 0.03 : 0.07 },
	even
});

const table = (models: ModelScore[], same_pages: SamePages[] = []): TaskScores => ({
	task: 'text_extraction',
	models,
	same_pages
});

describe('what a table of models answers', () => {
	it('says which made fewer errors on enough of the same pages', () => {
		const pairs = [pair('b', 'a', 24), pair('b', 'c', 12), pair('a', 'c', 4)];
		const of = table([model('a'), model('b', { reads_best: true }), model('c')], pairs);
		expect(answerOf(of, 10)).toEqual({ kind: 'told', pairs: [pairs[0]] });
		// Ahead of one another nowhere: each says so on its own pages.
		const apart = [pair('a', 'b', 30), pair('c', 'd', 12)];
		const four = [
			model('a', { reads_best: true }),
			model('b'),
			model('c', { reads_best: true }),
			model('d')
		];
		expect(answerOf(table(four, apart), 10)).toEqual({ kind: 'told', pairs: apart });
	});

	it('says as many errors once, and something when none is ahead of all', () => {
		const even = pair('a', 'b', 15, true);
		const both = [model('a', { reads_best: true }), model('b', { reads_best: true })];
		expect(answerOf(table(both, [even]), 10)).toEqual({ kind: 'told', pairs: [even] });
		const round = [pair('a', 'b', 20), pair('b', 'c', 15), pair('c', 'a', 11)];
		expect(answerOf(table([model('a'), model('b'), model('c')], round), 10)).toEqual({
			kind: 'told',
			pairs: [round[0]]
		});
	});

	it('says why it cannot tell', () => {
		const few = [pair('a', 'b', 4), pair('b', 'c', 2)];
		const three = [model('a'), model('b'), model('c')];
		expect(answerOf(table(three, few), 10)).toEqual({ kind: 'few', pairs: [few[0]] });
		expect(answerOf(table(three), 10).kind).toBe('apart');
		const unchecked = { checked: 0, cer: null, wer: null };
		expect(answerOf(table([model('a'), model('b', unchecked)]), 10).kind).toBe('alone');
		expect(answerOf(table([model('b', unchecked)]), 10).kind).toBe('unchecked');
	});
});

describe('a model beside another', () => {
	it('has its own rates first, whichever made fewer errors', () => {
		const of = table([model('a'), model('b'), model('c')], [pair('b', 'a', 24)]);
		expect(besides(of, 'a', 'b')).toMatchObject({
			pages: 24,
			own: { id: 'a' },
			other: { id: 'b' }
		});
		expect(besides(of, 'b', 'a')).toMatchObject({
			pages: 24,
			own: { id: 'b' },
			other: { id: 'a' }
		});
		expect(besides(of, 'a', 'c')).toBeNull();
		expect(sharing(of).map((x) => x.id)).toEqual(['a', 'b']);
	});
});

describe('a model’s name', () => {
	const nameOf = (_: string, id: string) => id;

	it('takes what tells it from the others only where they share it', () => {
		const same = { model: 'x' };
		const names = (...models: ModelScore[]) => [...namesOf(models, nameOf, en).values()];
		const high = { ...same, asked_with: { ...PLAIN, reasoning: 'high' } };
		expect(names(model('a', same), model('b', high), model('d'))).toEqual([
			'x',
			'x (Thinking: High)',
			'model-d'
		]);
		const mine = { ...same, prompt: 'My letters', preset_id: 'mine' };
		expect(names(model('a', same), model('b', mine), model('c', high))).toEqual([
			'x (Printed text)',
			'x (My letters)',
			'x (Printed text, Thinking: High)'
		]);
		expect(names(model('a'), model('b'))).toEqual(['model-a', 'model-b']);
	});

	it('says what it was asked with, in both languages', () => {
		const all: AskedWith = {
			reasoning: 'low',
			temperature: 0.2,
			line_breaks: 'as_on_page',
			several_pages: true,
			with_page: true,
			names_given: true,
			speakers: true,
			timestamps: true
		};
		expect(askedWith(all, en)).toEqual([
			'Thinking: Low',
			'Temperature 0.2',
			'As on the page',
			'Several pages a call',
			'With each page’s image',
			'Names given',
			'Speakers labelled',
			'Timestamps'
		]);
		expect(askedWith(all, fr).slice(0, 2)).toEqual(['Réflexion\u00a0: Faible', 'Température 0,2']);
		expect(askedWith({ ...PLAIN, line_breaks: null, temperature: 0 }, en)).toEqual([
			'Temperature 0'
		]);
	});

	it('dates a prompt’s wording when the table holds another', () => {
		expect(promptOf(model('a'), en)).toBe('Printed text');
		expect(promptOf(model('a', { prompt_since: Date.UTC(2026, 11, 3, 12) }), en)).toBe(
			'Printed text, as worded from Dec 3, 2026'
		);
		expect(promptOf(model('a', { preset_id: null, prompt: '', prompt_since: 1 }), en)).toBe('');
	});
});

describe('the sentences', () => {
	const rates = { characters: '1%', words: '3%' };
	const other = { characters: '3%', words: '7%' };
	it('count one page as one, in both languages', () => {
		expect(en.models.fewer(1, false, rates, other)).toBe(
			'On the page both read, {fewer} made fewer errors than {more}: 1% of characters and 3% of words wrong, against 3% and 7%.'
		);
		expect(en.models.even(12, true, rates)).toMatch(/^On the 12 parts both read, /);
		expect(fr.models.fewer(1, false, rates, other)).toMatch(/^Sur la page que les deux ont lue, /);
		expect(fr.models.fewer(24, true, rates, other)).toMatch(
			/^Sur les 24 parties que les deux ont lues, /
		);
		expect([0, 1, 2].map((n) => fr.models.unscored(n))).toEqual([
			'0 non comparée',
			'1 non comparée',
			'2 non comparées'
		]);
	});
});
