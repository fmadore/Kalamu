import { describe, expect, it } from 'vitest';
import type { DocumentResult } from './bindings/DocumentResult.js';
import type { ResultHits } from './bindings/ResultHits.js';
import {
	choiceLabel,
	directProgress,
	fileToldApart,
	modelIdentity,
	readingOf,
	resultKey,
	resultName
} from './documentReading.js';
import { en } from './i18n/index.js';

const result = (over: Partial<DocumentResult> = {}): DocumentResult => ({
	job_id: 'job',
	job_name: 'Letters',
	job_status: 'completed',
	task: 'text_extraction',
	created_at: 1_796_000_000_000,
	source_id: 'source',
	file_name: 'recto.jpg',
	setup_id: 'setup',
	setup_label: 'reader',
	provider: 'gemini',
	model: 'reader',
	pieces: 4,
	finished: 4,
	failed: 0,
	reviewed: 0,
	corrected: 0,
	cost_usd: null,
	preferred: false,
	...over
});

describe('the reading a document opens on', () => {
	it('is the preferred one, else the reviewed one, else the only one', () => {
		const plain = result();
		const reviewed = result({ setup_id: 'b', reviewed: 2 });
		const preferred = result({ setup_id: 'c', preferred: true });
		expect(readingOf([plain, reviewed, preferred])).toEqual({
			kind: 'direct',
			basis: 'preferred',
			result: preferred
		});
		expect(readingOf([plain, reviewed])).toEqual({
			kind: 'direct',
			basis: 'reviewed',
			result: reviewed
		});
		expect(readingOf([plain])).toEqual({ kind: 'direct', basis: 'only', result: plain });
	});

	it('is a choice when several compete, and never a quick decision', () => {
		const a = result();
		const b = result({ setup_id: 'b' });
		const decision = result({ task: 'quick_decision', preferred: true });
		expect(readingOf([a, b, decision])).toEqual({
			kind: 'ambiguous',
			basis: 'unreviewed',
			choices: [a, b]
		});
		expect(readingOf([decision])).toEqual({ kind: 'unreviewable', count: 1 });
		expect(readingOf([])).toEqual({ kind: 'none' });
	});

	it('names the job only when two choices would read alike', () => {
		const a = result();
		const twin = result({ setup_id: 'b', job_name: 'Letters again' });
		const other = result({ setup_id: 'c', setup_label: 'careful' });
		expect(modelIdentity(other, en)).toBe('reader (careful)');
		expect(modelIdentity(result({ model: '', setup_label: 'imported' }), en)).toBe('no model');
		expect(choiceLabel(a, 'image', [a, twin], en)).toContain('Letters');
		expect(choiceLabel(a, 'image', [a, other], en)).not.toContain('Letters');
	});

	it('names the file of two choices one set-up read in one job, their documents merged', () => {
		const recto = result();
		const verso = result({ source_id: 'other', file_name: 'verso.jpg' });
		expect(resultKey(recto)).not.toBe(resultKey(verso));
		expect(choiceLabel(verso, 'image', [recto, verso], en)).toMatch(/Letters · verso\.jpg$/);
		// Another job's reading of the first file is told apart by its job alone.
		const again = result({ job_id: 'job 2', job_name: 'Letters again' });
		expect(choiceLabel(again, 'image', [recto, again], en)).toMatch(/Letters again$/);
	});

	it('says a preferred reading was not reviewed', () => {
		const d = en.projects.document;
		expect(directProgress(result(), 'preferred', en)).toBe(d.notReviewed);
		expect(directProgress(result(), 'only', en)).toBeNull();
		expect(directProgress(result({ reviewed: 2, corrected: 1 }), 'reviewed', en)).toBe(
			d.reviewedSummary(2, 4, 1)
		);
	});
});

describe('a result over the matches a search found in it', () => {
	const found = (over: Partial<ResultHits> = {}): ResultHits => ({
		job_id: 'job',
		job_name: 'Letters',
		setup_id: 'setup',
		setup_label: 'reader',
		source_id: 'source',
		file_name: 'recto.jpg',
		task: 'text_extraction',
		preferred: false,
		generated: false,
		stale: false,
		hits: [],
		...over
	});

	it('is named by its task, set-up and job, and by its file only beside another of its job', () => {
		const recto = found();
		const verso = found({ source_id: 'other', file_name: 'verso.jpg' });
		const careful = found({ setup_id: 'b', setup_label: 'careful' });
		expect(resultName(recto, [recto, careful], en)).toBe('Extract text · reader · Letters');
		expect(resultName(recto, [recto, verso], en)).toBe(
			'Extract text · reader · Letters · recto.jpg'
		);
		expect(resultName(found({ job_name: 'reader' }), [recto], en)).toBe('Extract text · reader');
		const imported = { task: 'audio_transcription' as const, setup_label: 'imported' };
		expect(resultName(found({ ...imported, job_name: 'Imam' }), [recto], en)).toBe(
			'Imported transcript · Imam'
		);
		// The other set-up's reading of the first file has no twin to be told from.
		expect(fileToldApart(careful, [recto, verso, careful])).toBeNull();
	});
});
