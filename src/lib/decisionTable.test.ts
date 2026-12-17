import { describe, expect, it } from 'vitest';
import type { Question } from './bindings/Question.js';
import type { SourceDecisions } from './bindings/SourceDecisions.js';
import {
	ariaSort,
	meanLevel,
	nextSorting,
	probability,
	sortRows,
	sortValues,
	unreadPieces
} from './decisionTable.js';

const QUESTIONS: Question[] = [
	{ key: 'handwritten', instructions: 'Is this page handwritten?', kind: { type: 'yes_no' } },
	{
		key: 'kind',
		instructions: 'What kind of document is this page?',
		kind: {
			type: 'choice',
			options: [
				{ id: 'letter', description: '' },
				{ id: 'report', description: '' }
			]
		}
	}
];

function row(name: string, yes: number | null, option?: string, p = 0.6): SourceDecisions {
	return {
		source_id: name,
		file_name: name,
		read: {
			answers: [
				{
					key: 'handwritten',
					said:
						yes === null
							? null
							: { type: 'yes_no', answer: yes >= 0.5, yes, sure: Math.max(yes, 1 - yes) }
				},
				{
					key: 'kind',
					said: option ? { type: 'choice', option, probability: p, options: [] } : null
				}
			],
			pieces: []
		}
	};
}

const names = (rows: SourceDecisions[]) => rows.map((r) => r.file_name);

describe('sorting a quick decision table', () => {
	const rows = [
		row('b.jpg', 0.9, 'report'),
		row('a.jpg', 0.1, 'letter', 0.9),
		row('c.jpg', null),
		row('d.jpg', 0.5, 'letter', 0.7)
	];

	it('keeps the job order until a header is chosen', () => {
		expect(names(sortRows(rows, QUESTIONS, null))).toEqual(['b.jpg', 'a.jpg', 'c.jpg', 'd.jpg']);
	});

	it('sorts a yes or no by the probability of yes, a file not answered last either way', () => {
		const key = { by: 'question' as const, key: 'handwritten' };
		const up = nextSorting(null, key);
		expect(up.direction).toBe('ascending');
		expect(names(sortRows(rows, QUESTIONS, up))).toEqual(['a.jpg', 'd.jpg', 'b.jpg', 'c.jpg']);
		const down = nextSorting(up, key);
		expect(down.direction).toBe('descending');
		expect(names(sortRows(rows, QUESTIONS, down))).toEqual(['b.jpg', 'd.jpg', 'a.jpg', 'c.jpg']);
		expect(ariaSort(down, key)).toBe('descending');
		expect(ariaSort(down, { by: 'file' })).toBe('none');
		expect(nextSorting(down, key).direction).toBe('ascending');
	});

	it('sorts a choice by its option in the question’s order, then by its probability', () => {
		const sorted = sortRows(rows, QUESTIONS, {
			key: { by: 'question', key: 'kind' },
			direction: 'ascending'
		});
		expect(names(sorted)).toEqual(['d.jpg', 'a.jpg', 'b.jpg', 'c.jpg']);
		expect(
			sortValues({ type: 'choice', option: 'report', probability: 0.4, options: [] }, QUESTIONS[1])
		).toEqual([1, 0.4]);
	});

	it('sorts by the file’s name, numbers as numbers', () => {
		const files = [row('page 10.jpg', 0.1), row('page 9.jpg', 0.1)];
		expect(
			names(sortRows(files, QUESTIONS, { key: { by: 'file' }, direction: 'ascending' }))
		).toEqual(['page 9.jpg', 'page 10.jpg']);
	});
});

describe('writing the numbers', () => {
	it('writes two decimals for a probability and one for a mean level, as the language does', () => {
		expect(probability(0.934, 'en')).toBe('0.93');
		expect(probability(0.9, 'fr')).toBe('0,90');
		expect(meanLevel(2.55, 'en')).toBe('2.6');
	});

	it('counts a file’s pages refused and failed apart', () => {
		const r = row('x.pdf', 0.2);
		r.read.pieces = [
			{ index: 0, piece: { kind: 'page', number: 1 }, standing: 'read', answers: [] },
			{ index: 1, piece: { kind: 'page', number: 2 }, standing: 'blocked', answers: [] },
			{ index: 2, piece: { kind: 'page', number: 3 }, standing: 'failed', answers: [] }
		];
		expect(unreadPieces(r)).toEqual({ blocked: 1, failed: 1 });
	});
});
