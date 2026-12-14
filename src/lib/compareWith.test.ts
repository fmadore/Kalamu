import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { CompareEstimate } from './bindings/CompareEstimate.js';
import type { EstimateRow } from './bindings/EstimateRow.js';
import type { Job } from './bindings/Job.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { ReviewedSource } from './bindings/ReviewedSource.js';
import {
	chosenSources,
	compareRequest,
	costNotes,
	defaultScope,
	offersComparison,
	referenceNote,
	sameAsBefore,
	selectionWhyNot,
	type CompareChoice
} from './compareWith.js';
import { en } from './i18n/index.js';
import { fr } from './i18n/fr/index.js';

const options = { temperature: null, diarize: false, timestamps: false, speakers: null };

const job = {
	id: 'j',
	name: 'Letters 1957',
	task: 'text_extraction',
	settings: { pace: 'fast' },
	sources: [{ id: 's1' }, { id: 's2' }, { id: 's3' }],
	setups: [
		{
			id: 'a',
			provider: 'gemini',
			model: 'gemini-old',
			prompt: { preset_id: 'text_extraction.handwritten' },
			options: { ...options, reasoning: 'high' }
		}
	]
} as unknown as Job;

const catalog = {
	providers: [],
	models: [
		{ provider: 'gemini', id: 'gemini-old', name: 'Gemini Old' },
		{ provider: 'anthropic', id: 'claude', name: 'Claude' }
	],
	aliases: [{ provider: 'gemini', id: 'gemini-old-001', model: 'gemini-old' }]
} as unknown as Catalog;

const choice = (c: Partial<CompareChoice> = {}): CompareChoice => ({
	provider: 'anthropic',
	model: 'claude',
	presetId: 'text_extraction.handwritten',
	reasoning: null,
	...c
});

const reviewed: ReviewedSource[] = [
	{ source_id: 's1', file_name: 'a.pdf', pages: 4, corrected_pages: 2, of_pages: 4 },
	{ source_id: 's3', file_name: 'c.pdf', pages: 2, corrected_pages: 0, of_pages: 5 }
];

describe('the documents compared', () => {
	it('starts from those corrected or reviewed, when there are any', () => {
		expect(defaultScope(reviewed)).toBe('reviewed');
		expect(defaultScope([])).toBe('all');
	});

	it('sends the selection, those reviewed, or nothing for every document', () => {
		expect(chosenSources('reviewed', reviewed, ['s2'])).toEqual(['s2']);
		expect(chosenSources('reviewed', reviewed)).toEqual(['s1', 's3']);
		expect(chosenSources('all', reviewed)).toBeUndefined();
		expect(chosenSources('reviewed', [])).toBeUndefined();
	});
});

describe('compareRequest', () => {
	it('leaves the prompt and options to the engine when nothing else was chosen', () => {
		expect(compareRequest(job, choice(), undefined, 'Letters (compared)', true)).toEqual({
			job: 'j',
			provider: 'anthropic',
			model: 'claude',
			name: 'Letters (compared)'
		});
	});

	it('sends another prompt, another thinking level and the documents chosen', () => {
		const request = compareRequest(
			job,
			choice({ presetId: 'text_extraction.newspaper', reasoning: 'low' }),
			['s1'],
			'n',
			true
		);
		expect(request.preset_id).toBe('text_extraction.newspaper');
		expect(request.options).toEqual({ ...options, reasoning: 'low' });
		expect(request.sources).toEqual(['s1']);
	});

	it('sends no prompt to a model that takes none', () => {
		const request = compareRequest(job, choice({ presetId: 'x' }), undefined, 'n', false);
		expect(request.preset_id).toBeUndefined();
	});
});

describe('sameAsBefore', () => {
	it('knows an earlier model by an id it once had, asked the same', () => {
		const same = choice({ provider: 'gemini', model: 'gemini-old-001' });
		expect(sameAsBefore(job, same, catalog)).toBe(true);
		expect(sameAsBefore(job, { ...same, reasoning: 'low' }, catalog)).toBe(false);
		expect(sameAsBefore(job, { ...same, presetId: 'other' }, catalog)).toBe(false);
		expect(sameAsBefore(job, choice(), catalog)).toBe(false);
	});
});

describe('what the researcher is told', () => {
	it('says what the comparison is scored against, or that nothing is', () => {
		expect(referenceNote(reviewed, undefined, false, en)).toBe(
			'Scored against the 6 pages you corrected or marked as reviewed, in 2 documents.'
		);
		expect(referenceNote(reviewed, ['s3'], true, en)).toBe(
			'Scored against the 2 parts you corrected or marked as reviewed, in 1 document.'
		);
		expect(referenceNote(reviewed, ['s2'], false, en)).toBe(en.jobs.compare.noReference);
		const onePage: ReviewedSource[] = [
			{ source_id: 's1', file_name: 'a.pdf', pages: 1, corrected_pages: 1, of_pages: 1 }
		];
		expect(referenceNote(onePage, undefined, false, fr)).toBe(
			'Évalué par rapport à la page que vous avez corrigée ou marquée comme relue, dans 1 document.'
		);
		expect(referenceNote(onePage, undefined, true, fr)).toBe(
			'Évalué par rapport à la partie que vous avez corrigée ou marquée comme relue, dans 1 document.'
		);
		expect(referenceNote(reviewed, undefined, false, fr)).toBe(
			'Évalué par rapport aux 6 pages que vous avez corrigées ou marquées comme relues, dans 2 documents.'
		);
	});

	const estimate = (c: Partial<CompareEstimate> = {}): CompareEstimate => ({
		estimate: { rows: [], total_usd: 0.52, total_economy_usd: 0.26 },
		cached_pieces: 12,
		read_again_pieces: 0,
		retired: [],
		...c
	});

	it('prices the new model alone, the earlier ones at nothing', () => {
		expect(costNotes(job, choice(), estimate(), catalog, en)).toEqual([
			'About $0.52 for Claude.',
			'The results of Gemini Old cost nothing: they come from what Kalamu kept.'
		]);
		const economy = { ...job, settings: { ...job.settings, pace: 'economy' } } as Job;
		expect(costNotes(economy, choice(), estimate(), catalog, en)[0]).toBe(
			'About $0.26 for Claude.'
		);
	});

	it('says that a model on this computer has nothing to pay, not a price of nothing', () => {
		const row = { nothing_to_pay: true } as EstimateRow;
		const here = estimate({ estimate: { rows: [row], total_usd: 0, total_economy_usd: null } });
		expect(costNotes(job, choice(), here, catalog, en)[0]).toBe(
			'Nothing to pay for Claude: it runs on this computer.'
		);
		const network = { ...row, nothing_to_pay: false };
		expect(
			costNotes(
				job,
				choice(),
				estimate({ estimate: { ...here.estimate, rows: [network] } }),
				catalog,
				en
			)[0]
		).toBe('About $0.000 for Claude.');
	});

	it('says a model is no longer served, and the pages read again', () => {
		const notes = costNotes(
			job,
			choice(),
			estimate({ retired: ['Gemini Old'], read_again_pieces: 1 }),
			catalog,
			en
		);
		expect(notes[2]).toBe(
			'Gemini Old is no longer served by its provider: its results come only from what Kalamu kept.'
		);
		expect(notes[3]).toMatch(/^1 page read before is no longer kept: a model still served/);
		expect(costNotes(job, choice(), estimate({ read_again_pieces: 3 }), catalog, en)[2]).toBe(
			'3 pages read before are no longer kept, so they will be read again with the earlier model and paid for, on top of the price above.'
		);
	});

	it('says why a project’s selection cannot be compared', () => {
		expect(selectionWhyNot({ kind: 'one_job', job_id: 'j', sources: ['s1'] }, en)).toBeNull();
		expect(selectionWhyNot({ kind: 'several_jobs' }, en)).toBe(en.jobs.compare.whyNot.several_jobs);
		expect(selectionWhyNot({ kind: 'no_text', titles: ['A', 'B'] }, en)).toBe(
			'Nothing has been read into text from A and B yet.'
		);
		expect(selectionWhyNot({ kind: 'undecided', titles: ['A'] }, en)).toMatch(/^A was read more/);
	});
});

describe('offersComparison', () => {
	const summary = (status: string, finished: number) =>
		({ status, pieces_finished: finished }) as unknown as JobSummary;

	it('offers a job that has read something and is not running', () => {
		expect(offersComparison(summary('completed', 3))).toBe(true);
		expect(offersComparison(summary('paused', 1))).toBe(true);
		expect(offersComparison(summary('completed_with_errors', 2))).toBe(true);
	});

	it('does not offer a running job, nor one that has read nothing', () => {
		expect(offersComparison(summary('running', 3))).toBe(false);
		expect(offersComparison(summary('pending', 0))).toBe(false);
		expect(offersComparison(summary('cancelled', 0))).toBe(false);
	});
});
