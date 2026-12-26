import { describe, expect, it } from 'vitest';
import type { Job } from './bindings/Job.js';
import type { QdaLeftOut } from './bindings/QdaLeftOut.js';
import { en } from './i18n/index.js';
import { fr } from './i18n/fr/index.js';
import { leftOutLines, quotingSetups } from './qda.js';

const setup = (id: string, type: string) => ({
	id,
	prompt: { schema: { fields: [{ key: 'f', label: 'F', kind: { type } }] } }
});

describe('quotingSetups', () => {
	it('keeps an analysis’s set-ups whose fields quote the text', () => {
		const job = {
			task: 'analysis',
			setups: [setup('a', 'text'), setup('b', 'cited'), { id: 'c', prompt: { schema: null } }]
		} as unknown as Job;
		expect(quotingSetups(job).map((s) => s.id)).toEqual(['b']);
	});

	it('offers nothing for another task', () => {
		const job = { task: 'audio_transcription', setups: [setup('b', 'cited')] } as unknown as Job;
		expect(quotingSetups(job)).toEqual([]);
	});
});

describe('the documents a QDA export leaves out', () => {
	const left: QdaLeftOut[] = [
		{ name: 'Awa', why: 'changed' },
		{ name: 'Registre', why: 'no_text' },
		{ name: 'Moussa', why: 'changed' }
	];

	it('are said a reason at a time, in the order the reasons come', () => {
		expect(leftOutLines(left, en)).toEqual([
			'Their files have changed since they were read: “Awa” and “Moussa”. Start a new job with them to read them as they are now.',
			'Not read into text yet: “Registre”. Read it first with New job.'
		]);
		expect(leftOutLines(left, fr)[1]).toBe(
			'Pas encore lu en texte : « Registre ». Lisez-le d’abord avec Nouveau traitement.'
		);
	});

	it('are none when the file holds them all', () => {
		expect(leftOutLines([], en)).toEqual([]);
	});
});
