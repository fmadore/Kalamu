import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { CitedEntry } from './bindings/CitedEntry.js';
import type { CitedValue } from './bindings/CitedValue.js';
import type { Field } from './bindings/Field.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { FieldKind } from './bindings/FieldKind.js';
import type { MatrixAnalysis } from './bindings/MatrixAnalysis.js';
import type { MatrixColumn } from './bindings/MatrixColumn.js';
import type { MatrixReading } from './bindings/MatrixReading.js';
import { en } from './i18n/en/index.js';
import { fr } from './i18n/fr/index.js';
import { setLocale, type Messages } from './i18n/index.js';
import shipped from './i18n/defaultFields.json';
import {
	answerGroups,
	answerKey,
	answerOf,
	askedWords,
	comparedOf,
	inOneEntry,
	kindWords,
	marksOf,
	numbersList,
	quotesText,
	shownColumns,
	shownOf,
	STATES,
	whoWords
} from './matrix.js';

const m = en as unknown as Messages;
const catalog = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
afterEach(() => setLocale('en'));

const field = (key: string, kind: FieldKind, label = key): Field => ({
	key,
	label,
	instructions: '',
	kind,
	reason: false
});
const answer = (key: string, value: FieldAnswer['value']): FieldAnswer => ({ key, value });

/** The ready-made prompt for a literature review, its fields as shipped. */
const LITERATURE = 'analysis.literature_evidence';
const fields = (shipped as unknown as Record<string, Field[]>)[LITERATURE];
const sources = fields.find((f) => f.key === 'sources_and_data') as Field;

const column = (of: string, f: Field, extra: Partial<MatrixColumn> = {}): MatrixColumn => ({
	id: `${of}.${f.key}`,
	field: f,
	shown: true,
	differs: false,
	answered: 0,
	values: [],
	...extra
});
const counts = (read: number) => ({
	documents: 12,
	read,
	to_choose: 0,
	waiting: 0,
	failed: 0,
	not_read: 12 - read,
	incomplete: 0,
	changed: 0,
	earlier_version: 0,
	to_review: read,
	reviewed: 0
});
const analysis = (extra: Partial<MatrixAnalysis> = {}): MatrixAnalysis => ({
	id: 'a1',
	name: 'Reading grid',
	job_id: 'j1',
	versions: [{ fingerprint: 'v1', first_asked: Date.UTC(2026, 2, 3), documents: 8 }],
	kinds: [],
	columns: [],
	counts: counts(8),
	lacking: [],
	outdated: [],
	shown: true,
	...extra
});

const passage = (quote: string) => ({
	anchor: { part: 0, start: 0, end: quote.length },
	quote,
	turn: 1,
	speaker: null,
	start_ms: null,
	end_ms: null
});
const entry = (answers: FieldAnswer[], quotes: string[], extra: Partial<CitedEntry> = {}) => ({
	answers,
	evidence: quotes.map(passage),
	...extra
});
const cited = (entries: CitedEntry[], extra: Partial<CitedValue> = {}): CitedValue => ({
	entries,
	left_out: 0,
	dropped: 0,
	...extra
});
const holding = (value: FieldAnswer['value']) =>
	({ kind: 'answer', answer: answer('x', value) }) as const;

describe('what a cell shows', () => {
	it('tells a field with no answer from one that was never asked', () => {
		const f = field('limits', { type: 'text' });
		expect(shownOf({ kind: 'no_answer' }, f)).toEqual({ kind: 'no_answer' });
		expect(shownOf({ kind: 'not_asked' }, f)).toEqual({ kind: 'not_asked' });
	});

	it('is the text, or the items of a list', () => {
		expect(shownOf(holding('Rain decided.'), field('argument', { type: 'text' }))).toEqual({
			kind: 'text',
			text: 'Rain decided.'
		});
		expect(
			shownOf(holding(['Dori', 'Kaya']), field('places', { type: 'list', max: null }))
		).toEqual({ kind: 'items', items: ['Dori', 'Kaya'] });
	});

	it('is each entry with its choices, an archive used told from one only discussed', () => {
		const used = entry(
			[
				answer('source', 'Forty reports of the district of Dori'),
				answer('kind', 'Archives'),
				answer('role', 'Used by the authors')
			],
			['We read the forty reports kept in Dori.']
		);
		const discussed = entry(
			[
				answer('source', 'The mission’s diaries'),
				answer('kind', 'Archives'),
				answer('role', 'Only discussed')
			],
			[]
		);
		const value = cited([used, discussed], { dropped: 2, unsupported: [{ id: 3, answers: [] }] });
		expect(shownOf(holding(value), sources)).toEqual({
			kind: 'entries',
			entries: [
				{
					title: 'Forty reports of the district of Dori',
					marks: ['Archives', 'Used by the authors'],
					passages: 1
				},
				{
					title: 'The mission’s diaries',
					marks: ['Archives', 'Only discussed'],
					passages: 0
				}
			],
			// Those set apart are counted once, whether their words were kept or not.
			apart: 2
		});
	});

	it('is the first passage of an entry that only quotes', () => {
		const f = field('passages', {
			type: 'cited',
			fields: [field('why', { type: 'text' })],
			max: null
		});
		const value = cited([
			entry([answer('why', 'It names the sources')], ['The reports are lost.'])
		]);
		expect(shownOf(holding(value), f)).toEqual({
			kind: 'entries',
			entries: [{ title: 'The reports are lost.', marks: [], passages: 1 }],
			apart: 0
		});
	});

	it('is a repeating group’s rows by what each says first', () => {
		const f = field('people', {
			type: 'entries',
			fields: [
				field('role', { type: 'choice', values: ['Author', 'Witness'] }),
				field('name', { type: 'text' })
			]
		});
		const row = [answer('role', 'Witness'), answer('name', 'Awa Ba')];
		expect(shownOf(holding([row]), f)).toEqual({
			kind: 'entries',
			entries: [{ title: 'Awa Ba', marks: ['Witness'], passages: null }],
			apart: 0
		});
	});

	it('says a ready-made prompt’s choices in the interface’s language', () => {
		setLocale('fr');
		const [of] = comparedOf(
			[analysis({ preset_id: LITERATURE, columns: fields.map((f) => column('a1', f)) })],
			fr as unknown as Messages
		);
		const shown = of.columns.find((c) => c.column.id === 'a1.sources_and_data');
		expect(shown?.field.label).toBe('Sources et données');
		const value = cited([
			entry(
				[answer('source', 'x'), answer('kind', 'Archives'), answer('role', 'Only discussed')],
				[]
			)
		]);
		expect(shownOf(holding(value), shown?.field ?? sources)).toMatchObject({
			entries: [{ marks: ['Archives', 'Seulement discutée'] }]
		});
	});
});

describe('who wrote a document', () => {
	it('is said as it is cited', () => {
		expect(whoWords({ authors: ['Diallo', 'Koné'], year: '2021' })).toBe('Diallo and Koné 2021');
		expect(whoWords({ authors: ['Ba', 'Sow', 'Ly', 'Fall'], year: '2014' })).toBe('Ba et al. 2014');
		expect(whoWords({ authors: [], year: '1957' })).toBe('1957');
		expect(whoWords({ authors: [] })).toBe('');
	});
});

describe('what is said of a reading', () => {
	const reading = (extra: Partial<MatrixReading>): MatrixReading => ({
		states: ['read'],
		others: [],
		missing: [],
		parts_failed: [],
		changed_passages: [],
		cells: [],
		...extra
	});

	it('is every state but the one its answers say, with the pages missing', () => {
		const words = marksOf(
			reading({ states: ['read', 'incomplete', 'to_review'], missing: [7, 3, 4, 5] }),
			m
		);
		expect(words).toEqual([
			{ state: 'incomplete', words: 'Pages 3–5, 7 missing', tone: 'warn' },
			{ state: 'to_review', words: 'Not reviewed', tone: null }
		]);
	});

	it('says what stands in place of the answers when none do', () => {
		expect(marksOf(reading({ states: ['failed'] }), m)).toEqual([
			{ state: 'failed', words: 'Failed', tone: 'danger' }
		]);
	});

	it('has words and a hint for every state', () => {
		for (const s of STATES) {
			expect(m.matrix.states[s]).not.toBe('');
			expect(m.matrix.stateHints[s]).not.toBe('');
		}
	});

	it('lists pages that follow each other as a range', () => {
		expect(numbersList([12, 3, 4, 5])).toBe('3–5, 12');
		expect(numbersList([7])).toBe('7');
		expect(numbersList([])).toBe('');
	});
});

describe('the ways an analysis read', () => {
	it('are told by their model, and by their prompt where there were several', () => {
		const kind = (version: string) => ({
			id: version,
			version,
			provider: 'gemini',
			model: 'gemini-3.8-flash',
			documents: 7,
			stands: false
		});
		const one = analysis();
		expect(kindWords(one, kind('v1'), catalog, m)).toBe('Gemini 3.8 Flash (7)');
		const two = analysis({
			versions: [
				{ fingerprint: 'v2', first_asked: Date.UTC(2026, 5, 9), documents: 7 },
				{ fingerprint: 'v1', first_asked: Date.UTC(2026, 2, 3), documents: 1 }
			]
		});
		expect(kindWords(two, kind('v2'), catalog, m)).toBe('Gemini 3.8 Flash, the newest prompt (7)');
		expect(kindWords(two, kind('v1'), catalog, m)).toMatch(
			/^Gemini 3\.8 Flash, the prompt of .*2026 \(7\)$/
		);
	});
});

describe('the answers a filter can ask for', () => {
	const of = (extra: Partial<MatrixAnalysis> = {}) =>
		analysis({
			preset_id: LITERATURE,
			name: 'Evidence for a literature review',
			columns: [
				column('a1', sources, {
					answered: 8,
					values: [
						{ of: 'a1.sources_and_data.kind', value: 'Archives', documents: 3 },
						{ of: 'a1.sources_and_data.kind', value: 'Interviews', documents: 0 },
						{ of: 'a1.sources_and_data.role', value: 'Used by the authors', documents: 7 }
					]
				}),
				column('a1', field('limits', { type: 'text' }, 'Limits'), { answered: 2 })
			],
			...extra
		});

	it('are those given, by field, then the columns some have no answer in', () => {
		const groups = answerGroups(comparedOf([of()], m), m);
		expect(groups.map((g) => [g.label, g.options.map((o) => o.label)])).toEqual([
			['Sources and data: Kind', ['Archives (3)']],
			['Sources and data: Role', ['Used by the authors (7)']],
			['With no answer in', ['Limits']]
		]);
		expect(answerOf(groups[0].options[0].key)).toEqual({
			of: 'a1.sources_and_data.kind',
			value: 'Archives'
		});
		expect(answerOf(groups[2].options[0].key)).toEqual({ of: 'a1.limits' });
	});

	it('name their analysis where several are shown', () => {
		const second = analysis({
			id: 'a2',
			question: 'Which archives?',
			columns: [column('a2', field('answer', { type: 'text' }, 'Answer'), { answered: 1 })]
		});
		const groups = answerGroups(comparedOf([of(), second], m), m);
		expect(groups[0].label).toBe('Evidence for a literature review: Sources and data: Kind');
		expect(groups.at(-1)?.options.at(-1)?.label).toBe('“Which archives?”: Answer');
	});

	it('are named on the button that stops asking for them', () => {
		const compared = comparedOf([of()], m);
		const asked = { of: 'a1.sources_and_data.kind', value: 'Archives' };
		expect(askedWords(asked, compared, m)).toBe('Kind: Archives');
		expect(askedWords({ of: 'a1.limits' }, compared, m)).toBe('Limits: no answer');
		expect(answerOf(answerKey(asked))).toEqual(asked);
	});

	it('are of one entry when two are asked of one column', () => {
		const compared = comparedOf([of()], m);
		const kind = { of: 'a1.sources_and_data.kind', value: 'Archives' };
		const role = { of: 'a1.sources_and_data.role', value: 'Used by the authors' };
		expect(inOneEntry([kind], compared)).toBe(false);
		expect(inOneEntry([kind, { of: 'a1.limits' }], compared)).toBe(false);
		expect(inOneEntry([kind, role], compared)).toBe(true);
	});

	it('leave out a column that is hidden, whose passages are not exported either', () => {
		const hidden = of({
			columns: [
				column('a1', sources, { shown: false, answered: 8 }),
				column('a1', field('limits', { type: 'text' }, 'Limits'), { answered: 8 })
			]
		});
		const compared = comparedOf([hidden], m);
		expect(shownColumns(compared[0]).map((c) => c.column.id)).toEqual(['a1.limits']);
		expect(answerGroups(compared, m)).toEqual([]);
		expect(quotesText(compared)).toBe(false);
		expect(quotesText(comparedOf([of()], m))).toBe(true);
	});
});
