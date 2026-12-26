import { describe, expect, it } from 'vitest';
import type { SetupScore } from './bindings/SetupScore.js';
import type { Task } from './bindings/Task.js';
import { en, type Messages } from './i18n/index.js';
import { fr } from './i18n/fr/index.js';
import { againstText, describeAgainst, describeScore, oneIn, scoreNotes } from './scores.js';

const score = (cer: number | null, wer: number | null, pages: number): SetupScore => ({
	setup_id: 'a',
	label: 'gemini',
	cer,
	wer,
	scored_pages: pages,
	cost_usd: null
});

describe('describeScore', () => {
	it('gives both rates, the plain words and the pages counted', () => {
		expect(describeScore(score(0.014, 0.052, 12), 'text_extraction', en)).toBe(
			'1.4% of characters and 5.2% of words wrong (about 1 character in 71), on 12 reviewed pages'
		);
	});

	it('counts parts of a recording, not pages', () => {
		expect(describeScore(score(0.1, 0.2, 1), 'audio_transcription', en)).toBe(
			'10% of characters and 20% of words wrong (about 1 character in 10), on 1 reviewed part'
		);
	});

	it('says a rate past 100% as more than 100%, not as a percentage that reads as a fault', () => {
		expect(describeScore(score(11.702, 1.4, 1), 'text_extraction', en)).toBe(
			'More than 100% of characters and more than 100% of words wrong (half the characters or more), on 1 reviewed page'
		);
		expect(describeScore(score(0.9, 1.2, 1), 'text_extraction', en)).toBe(
			'90% of characters and more than 100% of words wrong (half the characters or more), on 1 reviewed page'
		);
	});

	it('says when nothing was wrong, and when nothing was reviewed', () => {
		expect(describeScore(score(0, 0, 3), 'text_extraction', en)).toBe(
			'No errors, on 3 reviewed pages'
		);
		expect(describeScore(score(null, null, 0), 'text_extraction', en)).toBeNull();
	});
});

describe('oneIn', () => {
	it('says how many characters there are for each error, as people round it', () => {
		expect(oneIn(0.014)).toBe(71);
		expect(oneIn(0.0012)).toBe(830);
		expect(oneIn(0.1)).toBe(10);
		expect(oneIn(0.4)).toBe(3);
	});

	it('has words for no errors and for very many', () => {
		expect(oneIn(0)).toBe('none');
		expect(oneIn(0.5)).toBe(2);
		expect(oneIn(0.6)).toBe('many');
		expect(oneIn(1.4)).toBe('many');
	});
});

describe('a comparison made from finished work', () => {
	const letters = {
		job_id: 'j',
		job_name: 'Letters 1957' as string | null,
		frozen_at: new Date(2026, 2, 12).getTime(),
		pages: 31,
		corrected_pages: 18,
		documents: 12
	};
	/** A reference that one job gave. */
	const one = (change: Partial<typeof letters> = {}) => {
		const from = { ...letters, ...change };
		return { ...from, from: [from] };
	};

	it('says what its scores are measured against, the job’s place kept for its link', () => {
		expect(describeAgainst(one(), 'text_extraction', en)).toEqual([
			{
				text: 'Measured against the text you corrected or marked as reviewed in “{job}”, as it stood on Mar 12, 2026: 31 pages of 12 documents, 18 of them corrected.',
				job: letters
			}
		]);
		const said = (change: Partial<typeof letters>, task: Task, m: Messages) =>
			describeAgainst(one(change), task, m)[0].text;
		expect(said({ job_name: null, pages: 1 }, 'audio_transcription', en)).toBe(
			'Measured against the text you corrected or marked as reviewed in a job since deleted, as it stood on Mar 12, 2026: 1 part of 12 documents, 18 of them corrected.'
		);
		expect(said({ pages: 1, corrected_pages: 1 }, 'text_extraction', fr)).toContain(
			'dont 1 corrigée.'
		);
		expect(said({ job_name: null, pages: 1, corrected_pages: 0 }, 'text_extraction', fr)).toContain(
			'dont 0 corrigée.'
		);
		expect(said({ pages: 3, corrected_pages: 2 }, 'text_extraction', fr)).toContain(
			'dont 2 corrigées.'
		);
	});

	it('names each job that gave the reference, with its own day, when there are several', () => {
		const since = {
			job_id: 'k',
			job_name: 'Letters $& (compared)',
			frozen_at: new Date(2026, 4, 2).getTime(),
			pages: 1,
			corrected_pages: 1,
			documents: 1
		};
		const both = { ...letters, pages: 32, corrected_pages: 19, from: [letters, since] };
		expect(describeAgainst(both, 'text_extraction', en).map((line) => line.job)).toEqual([
			null,
			letters,
			since
		]);
		expect(againstText(both, 'text_extraction', en).split('\n')).toEqual([
			'Measured against the text you corrected or marked as reviewed in 2 jobs: 32 pages of 12 documents, 19 of them corrected.',
			'“Letters 1957”, as it stood on Mar 12, 2026: 31 pages of 12 documents, 18 of them corrected.',
			'“Letters $& (compared)”, as it stood on May 2, 2026: 1 page of 1 document, 1 of them corrected.'
		]);

		// The first job deleted since: the second is still named.
		const gone = { ...both, job_name: null, from: [{ ...letters, job_name: null }, since] };
		const words = againstText(gone, 'text_extraction', fr).split('\n');
		expect(words[0]).toContain('dans 2 traitements');
		expect(words[1]).toMatch(/^Un traitement supprimé depuis, tel qu’il était le /);
		expect(words[2]).toMatch(/^«\u00a0Letters \$& \(compared\)\u00a0», tel qu’il était le /);
	});

	it('says what a set-up could not be scored on, and what it scored whole', () => {
		expect(
			scoreNotes(
				{ ...score(0.1, 0.2, 3), unscored_pages: 2, whole_documents: 1 },
				'text_extraction',
				en
			)
		).toEqual([
			'2 pages of the text you corrected or marked as reviewed could not be scored: not read, or cut otherwise in a document only partly reviewed.',
			'This model cut 1 document otherwise, so it was scored over the whole document.'
		]);
		expect(scoreNotes(score(0.1, 0.2, 3), 'text_extraction', en)).toEqual([]);
	});
});
