import { describe, expect, it } from 'vitest';
import type { DecisionView } from './bindings/DecisionView.js';
import type { PieceRead } from './bindings/PieceRead.js';
import type { Question } from './bindings/Question.js';
import type { SetupDecisions } from './bindings/SetupDecisions.js';
import {
	breakdown,
	decisionForSource,
	findPiecePlace,
	orderedSetups,
	pieceOffsetMs,
	pieceStripItems,
	samePieceRef,
	setupSiglum,
	sourceKindOf
} from './decisionReview.js';
import { en } from './i18n/en/index.js';

const setup = (id: string): SetupDecisions => ({
	setup_id: id,
	label: id,
	question_set: 'Sorting pages',
	questions: [],
	sources: [],
	models: []
});

describe('orderedSetups', () => {
	it('puts the requested lead set-up first while preserving the remaining order', () => {
		const list = [setup('a'), setup('b'), setup('c')];
		expect(orderedSetups(list, 'b').map((s) => s.setup_id)).toEqual(['b', 'a', 'c']);
		expect(orderedSetups(list, undefined).map((s) => s.setup_id)).toEqual(['a', 'b', 'c']);
		expect(orderedSetups(list, 'missing').map((s) => s.setup_id)).toEqual(['a', 'b', 'c']);
	});
});

describe('sourceKindOf', () => {
	it('maps input kinds to ReviewFrame source modes', () => {
		expect(sourceKindOf('pdf')).toBe('scan');
		expect(sourceKindOf('image')).toBe('scan');
		expect(sourceKindOf('text')).toBe('text');
		expect(sourceKindOf('captions')).toBe('text');
		expect(sourceKindOf('audio')).toBe('player');
		expect(sourceKindOf('video')).toBe('player');
		expect(sourceKindOf('youtube')).toBe('player');
		expect(sourceKindOf(undefined)).toBe('scan');
	});
});

describe('breakdown', () => {
	it('expands yes/no answers with chosen flag and complementary probabilities', () => {
		const rows = breakdown(
			{ type: 'yes_no', answer: true, yes: 0.88, sure: 0.88 },
			{ key: 'handwritten', instructions: 'Handwritten?', kind: { type: 'yes_no' } },
			en.decisions
		);
		expect(rows).toEqual([
			{ label: 'Yes', probability: 0.88, chosen: true },
			{ label: 'No', probability: expect.closeTo(0.12, 6), chosen: false }
		]);
	});

	it('expands choice answers across all options', () => {
		const rows = breakdown(
			{
				type: 'choice',
				option: 'report',
				probability: 0.7,
				options: [
					{ option: 'letter', probability: 0.2 },
					{ option: 'report', probability: 0.7 },
					{ option: 'form', probability: 0.1 }
				]
			},
			undefined,
			en.decisions
		);
		expect(rows).toEqual([
			{ label: 'letter', probability: 0.2, chosen: false },
			{ label: 'report', probability: 0.7, chosen: true },
			{ label: 'form', probability: 0.1, chosen: false }
		]);
	});

	it('expands scale answers using the question level names and falls back to numbers', () => {
		const q: Question = {
			key: 'legible',
			instructions: 'How legible?',
			kind: { type: 'scale', levels: ['Illegible', 'Hard', 'Easy'] }
		};
		const said = {
			type: 'scale' as const,
			level: 3,
			description: 'Easy',
			probability: 0.65,
			mean: 2.55,
			levels: [0.1, 0.25, 0.65]
		};
		expect(breakdown(said, q, en.decisions)).toEqual([
			{ label: 'Illegible', probability: 0.1, chosen: false },
			{ label: 'Hard', probability: 0.25, chosen: false },
			{ label: 'Easy', probability: 0.65, chosen: true }
		]);
		expect(breakdown(said, undefined, en.decisions).map((r) => r.label)).toEqual(['1', '2', '3']);
	});
});

describe('piece matching and strip items', () => {
	const pieces: PieceRead[] = [
		{ index: 0, piece: { kind: 'page', number: 1 }, standing: 'read', answers: [] },
		{
			index: 1,
			piece: { kind: 'page', number: 2, half: 'left' },
			standing: 'read',
			answers: []
		},
		{
			index: 2,
			piece: { kind: 'page', number: 2, half: 'right' },
			standing: 'blocked',
			answers: []
		}
	];

	it('matches pages including halves and returns -1 when absent', () => {
		expect(findPiecePlace(pieces, { kind: 'page', number: 1 })).toBe(0);
		expect(findPiecePlace(pieces, { kind: 'page', number: 2, half: 'right' })).toBe(2);
		expect(findPiecePlace(pieces, { kind: 'page', number: 2 })).toBe(-1);
		expect(samePieceRef({ kind: 'whole' }, { kind: 'whole' })).toBe(true);
		expect(
			samePieceRef(
				{ kind: 'segment', index: 1, start_ms: 1000, end_ms: 2000 },
				{ kind: 'segment', index: 1, start_ms: 0, end_ms: 0 }
			)
		).toBe(true);
	});

	it('builds unreviewed strip items with page labels', () => {
		const items = pieceStripItems(pieces, en, false, ['Cover', undefined, 'Back']);
		expect(items.map((i) => ({ index: i.index, number: i.number, done: i.done }))).toEqual([
			{ index: 0, number: '1', done: false },
			{ index: 1, number: '2l', done: false },
			{ index: 2, number: '2r', done: false }
		]);
		expect(items[0].label).toContain('Cover');
	});

	it('reads segment offset milliseconds and returns 0 otherwise', () => {
		expect(pieceOffsetMs({ kind: 'segment', index: 0, start_ms: 45_000, end_ms: 90_000 })).toBe(
			45_000
		);
		expect(pieceOffsetMs({ kind: 'whole' })).toBe(0);
		expect(pieceOffsetMs(undefined)).toBe(0);
	});
});

describe('decisionForSource and setupSiglum', () => {
	it('finds the matching FileDecision by source_id', () => {
		const view = {
			sort: { files: [{ source_id: 's1' }, { source_id: 's2' }] },
			decisions: [
				{ documents: [], decision: null, by_hand: false },
				{ documents: [{ project_id: 'p1', document_id: 'd1' }], decision: 'keep', by_hand: true }
			],
			projects: [{ id: 'p1', name: 'Archive' }]
		} as unknown as DecisionView;

		expect(decisionForSource(view, 's2')).toEqual({
			documents: [{ project_id: 'p1', document_id: 'd1' }],
			decision: 'keep',
			by_hand: true
		});
		expect(decisionForSource(view, 'missing')).toBeNull();
		expect(decisionForSource(null, 's2')).toBeNull();
	});

	it('formats alphabetic sigla', () => {
		expect(setupSiglum(0)).toBe('A');
		expect(setupSiglum(1)).toBe('B');
	});
});
