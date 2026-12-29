import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { HandoffDocument } from './bindings/HandoffDocument.js';
import type { HandoffInput } from './bindings/HandoffInput.js';
import type { HandoffPipeline } from './bindings/HandoffPipeline.js';
import type { HandoffPreview } from './bindings/HandoffPreview.js';
import type { HandoffQuestion } from './bindings/HandoffQuestion.js';
import type { InputFrom } from './bindings/InputFrom.js';
import type { Outcome } from './bindings/Outcome.js';
import {
	answerWords,
	blockerWords,
	costWords,
	decisionWords,
	fromWords,
	grouped,
	leftBehind,
	marksOf,
	missingWords,
	pickedOf,
	questionKey,
	sendsTo,
	sinceWords
} from './handoff.js';
import { en } from './i18n/en/index.js';
import type { Messages } from './i18n/index.js';

const m = en as unknown as Messages;
const catalog = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;

const reading = (model: string): InputFrom => ({
	kind: 'reading',
	job_id: 'j1',
	setup_id: 's1',
	source_id: 'f1',
	job_name: 'Letters',
	task: 'text_extraction',
	model
});
const input = (extra: Partial<HandoffInput> = {}): HandoffInput => ({
	from: reading('gemini-3.8-flash'),
	file_name: 'letter.txt',
	sha256: 'a',
	...extra
});
const reads: Outcome = { kind: 'reads', source_id: 'x', input: input() };

function document(
	id: string,
	outcome: Outcome,
	extra: Partial<HandoffDocument> = {}
): HandoffDocument {
	return { document_id: id, title: id, file_name: `${id}.pdf`, sha256: 'f', outcome, ...extra };
}
const undecided = (id: string, extra: Partial<HandoffDocument> = {}) =>
	document(id, { kind: 'undecided' }, extra);

const question = (extra: Partial<HandoffQuestion> = {}): HandoffQuestion => ({
	job_id: 'j2',
	setup_id: 's2',
	key: 'relevance',
	job_name: 'Screening',
	task: 'analysis',
	text: 'Associations and the administration',
	provider: 'gemini',
	model: 'gemini-4-carbon',
	version: 'v',
	first_asked: 0,
	...extra
});

describe('the lists of a selection', () => {
	it('come in one order, what goes on first, and only when they hold something', () => {
		const lists = grouped([
			document('a', { kind: 'set_aside' }),
			undecided('b'),
			document('c', { kind: 'cannot_read', why: 'no_text' }),
			document('d', reads),
			document('e', { kind: 'no_reading_chosen', readings: [] }),
			document('f', reads)
		]);
		expect(lists.map((l) => [l.group, l.of.map((d) => d.document_id)])).toEqual([
			['reads', ['d', 'f']],
			['not_chosen', ['e']],
			['cannot_read', ['c']],
			['undecided', ['b']],
			['set_aside', ['a']]
		]);
		expect(grouped([])).toEqual([]);
	});

	it('show first the undecided ones that wait for the researcher, a model’s answer never a decision', () => {
		const answered = { kind: 'answer', job_id: 'j2', value: 'Relevant' } as const;
		const [list] = grouped([
			undecided('never asked'),
			undecided('waiting', { asked: { kind: 'waiting', job_id: 'j2' } }),
			undecided('failed', { asked: { kind: 'failed', job_id: 'j2' } }),
			undecided('answered', { asked: answered }),
			undecided('both tags', { decision: 'both' })
		]);
		expect(list.group).toBe('undecided');
		expect(list.of.map((d) => d.document_id)).toEqual([
			'both tags',
			'answered',
			'failed',
			'waiting',
			'never asked'
		]);
		// The answer is said in its own column; the decision's stays empty.
		expect(decisionWords(list.of[1], m)).toBe('');
	});
});

describe('whose decision it is', () => {
	it('is told from the thresholds’, and two that contradict each other are said', () => {
		const kept = (decided_by: HandoffDocument['decided_by']) =>
			document('a', reads, { decision: 'keep', decided_by });
		expect(decisionWords(kept({ kind: 'hand' }), m)).toBe('Kept, by hand');
		expect(decisionWords(kept({ kind: 'sort', memo_id: 'x' }), m)).toBe('Kept, by the thresholds');
		expect(decisionWords(undecided('a', { decision: 'both' }), m)).toBe('Kept and set aside');
		// One going on for having been chosen, with no decision, is not said to be kept.
		expect(decisionWords(document('a', reads, { decided_by: { kind: 'named' } }), m)).toBe(
			'No decision: chosen in the comparison table'
		);
	});
});

describe('what the model answered', () => {
	const words = (asked: HandoffDocument['asked'], q: HandoffQuestion | null = question()) =>
		answerWords(undecided('a', { asked }), q, m);

	it('is said, a failure or a wait told from a question never asked', () => {
		expect(words({ kind: 'answer', job_id: 'j2', value: 'Relevant' })).toBe('Relevant');
		expect(words({ kind: 'failed', job_id: 'j2' })).toBe('Could not be answered');
		expect(words({ kind: 'waiting', job_id: 'j2' })).toBe('Not answered yet');
		expect(words(undefined)).toBe('Not asked');
		expect(words(undefined, null)).toBe('');
	});

	it('is a quick decision’s answer with how sure the model was', () => {
		const said = { type: 'yes_no', answer: true, yes: 0.97, sure: 0.97 } as const;
		expect(words({ kind: 'decision', job_id: 'j2', said })).toBe('Yes 0.97');
	});
});

describe('what is read of a document', () => {
	it('names the reading by its job and its model, or says it is the file', () => {
		expect(fromWords(reading('gemini-3.8-flash'), catalog, m)).toBe(
			'The text of “Letters” (Gemini 3.8 Flash)'
		);
		// A model the list no longer names keeps its own name.
		expect(fromWords(reading('gone-1'), catalog, m)).toBe('The text of “Letters” (gone-1)');
		expect(fromWords({ kind: 'file' }, catalog, m)).toBe('Its own file');
	});

	it('says which pages were never read', () => {
		expect(missingWords(input(), m)).toBe('');
		expect(missingWords(input({ missing: [2] }), m)).toBe('Page or part 2 not read');
		expect(missingWords(input({ missing: [2, 5] }), m)).toBe('Pages or parts 2 and 5 not read');
	});
});

describe('what stays behind', () => {
	it('is the documents kept with no reading chosen or none to read, never those undecided', () => {
		const some = [
			document('a', reads),
			document('b', { kind: 'no_reading_chosen', readings: [] }),
			document('c', { kind: 'cannot_read', why: 'file_missing' }),
			undecided('d'),
			document('e', { kind: 'set_aside' })
		];
		expect(leftBehind(some)).toBe('b c');
		expect(leftBehind([document('a', reads)])).toBe('');
	});
});

describe('since the last selection', () => {
	const since = {
		handoff_id: 'h',
		approved_at: 0,
		job_id: 'j',
		job_name: 'n',
		pipeline_changed: false,
		added: ['a'],
		changed: ['b', 'c'],
		unchanged: [],
		unread: ['d'],
		removed: [{ document_id: 'e', title: 'e', why: 'set_aside' as const }]
	};

	it('marks each document, and says only what happened', () => {
		expect([...marksOf(since)]).toEqual([
			['a', 'added'],
			['b', 'changed'],
			['c', 'changed'],
			['d', 'unread']
		]);
		expect(marksOf(undefined).size).toBe(0);
		expect(sinceWords(since, m)).toEqual([
			'1 added',
			'2 changed',
			'1 given then and never read',
			'1 no longer goes on'
		]);
	});
});

describe('the question whose answers are shown', () => {
	it('is asked for by its job, its set-up and its key, or not at all', () => {
		const asked = [question(), question({ job_id: 'j3' })];
		expect(pickedOf(questionKey(asked[1]), asked)).toEqual({
			kind: 'named',
			job_id: 'j3',
			setup_id: 's2',
			key: 'relevance'
		});
		expect(pickedOf('', asked)).toEqual({ kind: 'none' });
	});
});

describe('before it starts', () => {
	const setup = (provider: string, model: string, leaves: boolean) => ({
		provider,
		model,
		prompt_name: 'p',
		prompt: 'h',
		leaves
	});
	const pipeline = (...setups: HandoffPipeline['setups']): HandoffPipeline => ({
		id: 'p',
		name: 'People',
		task: 'analysis',
		saved_at: 0,
		version: 'v',
		setups
	});
	const preview = (extra: Partial<HandoffPreview>) => extra as HandoffPreview;

	it('says once each provider the documents leave for, none when nothing leaves', () => {
		expect(
			sendsTo(
				pipeline(
					setup('gemini', 'gemini-3.8-flash', true),
					setup('gemini', 'gemini-4-carbon', true),
					setup('llamacpp', 'x', false)
				),
				catalog
			)
		).toEqual(['Google Gemini']);
		expect(sendsTo(pipeline(setup('llamacpp', 'x', false)), catalog)).toEqual([]);
	});

	it('says a price, that there is none to pay, or that it is not known', () => {
		const rows = (nothing_to_pay: boolean) =>
			({ rows: [{ nothing_to_pay }] }) as unknown as HandoffPreview['estimate'];
		expect(costWords(preview({ estimate: rows(false), total_usd: 0.5 }), m)).toContain('0.5');
		expect(costWords(preview({ estimate: rows(true), total_usd: 0 }), m)).toBe(
			m.newJob.summary.freeHere
		);
		expect(costWords(preview({ estimate: rows(false), total_usd: null }), m)).toBeNull();
	});

	it('says what keeps it from starting, and where in Settings it is put right', () => {
		const model = (why: 'key_missing' | 'not_downloaded' | 'unavailable') =>
			blockerWords(
				{ kind: 'model', provider: 'gemini', model: 'gemini-3.8-flash', why },
				catalog,
				m
			);
		expect(model('key_missing').settings?.tab).toBe('keys');
		expect(model('key_missing').text).toContain('Google Gemini');
		expect(model('not_downloaded').settings?.tab).toBe('offline');
		expect(model('unavailable').settings).toBeNull();
		const kept = blockerWords(
			{ kind: 'kept_here', project: 'Letters', provider: 'gemini' },
			catalog,
			m
		);
		expect(kept.text).toContain('Letters');
		expect(kept.text).toContain('Google Gemini');
	});
});
