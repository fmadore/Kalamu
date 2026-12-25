import { afterEach, describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { Job } from './bindings/Job.js';
import { messages, setLocale } from './i18n/index.js';
import { unplacedModels, unplacedWords } from './unplaced.js';

const catalog = {
	models: [
		{ provider: 'gemini', id: 'carbon', name: 'Gemini 4 Carbon' },
		{ provider: 'anthropic', id: 'opus', name: 'Claude Opus 5.5' }
	]
} as unknown as Catalog;
const job = {
	setups: [
		{ id: 'a', provider: 'mistral', model: 'ocr' },
		{ id: 'b', provider: 'gemini', model: 'carbon' },
		{ id: 'c', provider: 'anthropic', model: 'opus' }
	]
} as unknown as Job;

describe('formats left out for want of positions', () => {
	afterEach(() => setLocale('en'));

	it('names the formats chosen that need them, and the models that give none', () => {
		const m = messages();
		expect(unplacedModels(['txt', 'alto', 'page_xml'], ['Gemini 4 Carbon'], m)).toBe(
			'No ALTO XML or PAGE XML from Gemini 4 Carbon: this model does not report where its text sits on the page.'
		);
		// The same model asked twice is named once.
		expect(
			unplacedModels(['searchable_pdf'], ['Gemini 4 Carbon', 'Opus', 'Gemini 4 Carbon'], m)
		).toBe(
			'No searchable PDF from Gemini 4 Carbon and Opus: these models do not report where their text sits on the page.'
		);
	});

	it('says nothing when no such format is chosen or every model gives them', () => {
		const m = messages();
		expect(unplacedModels(['txt', 'docx'], ['Gemini 4 Carbon'], m)).toBeNull();
		expect(unplacedModels(['alto'], [], m)).toBeNull();
	});

	it('says what a job left out, for its models or for its files', () => {
		const m = messages();
		const formats = ['alto' as const];
		expect(unplacedWords({ formats, setups: ['b', 'c'], files: [] }, job, catalog, m)).toBe(
			'No ALTO XML from Gemini 4 Carbon and Claude Opus 5.5: these models do not report where their text sits on the page.'
		);
		expect(unplacedWords({ formats, setups: [], files: ['1'] }, job, catalog, m)).toBe(
			'No ALTO XML for 1 file: its text came without its place on the page.'
		);
		expect(unplacedWords({ formats, setups: [], files: ['1', '2'] }, job, catalog, m)).toBe(
			'No ALTO XML for 2 files: their text came without its place on the page.'
		);
	});

	it('says it in French, with French spacing', () => {
		setLocale('fr');
		const m = messages();
		expect(unplacedModels(['alto', 'page_xml'], ['Gemini 4 Carbon'], m)).toBe(
			'Pas de fichier ALTO XML ou PAGE XML pour Gemini 4 Carbon\u00a0: ce modèle n’indique pas l’emplacement de son texte sur la page.'
		);
	});
});
