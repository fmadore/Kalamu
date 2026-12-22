import { describe, expect, it } from 'vitest';
import { en } from './i18n/en/index.js';
import { pullWords, suggestionWords } from './ollamaPull.js';

describe('a model suggested for Ollama on this computer', () => {
	it('says what it is for, its download size, the memory it is suggested for, and that it thinks', () => {
		const words = suggestionWords(en, {
			id: 'qwen3:4b',
			tasks: ['analyse'],
			download_bytes: 2_497_293_931,
			for_memory_gb: 8,
			thinks: true
		});
		expect(words).toBe(
			`Suggested for analyses, corrections and translations · ${en.settings.size(2_497_293_931)} to download · for a computer with 8 GB of memory or more · thinks before it answers, so it is slower`
		);
	});

	it('says the memory of a computer an embedding model is suggested for', () => {
		const words = suggestionWords(en, {
			id: 'embeddinggemma-2:270m',
			tasks: ['search_by_meaning'],
			download_bytes: 303_957_280,
			for_memory_gb: 8,
			thinks: false
		});
		expect(words).toBe(
			`Suggested for the search by meaning · ${en.settings.size(303_957_280)} to download · for a computer with 8 GB of memory or more`
		);
	});

	it('names quick decisions for a decision model', () => {
		const words = suggestionWords(en, {
			id: 'nemotron-3.5-decision:8b',
			tasks: ['quick_decision'],
			download_bytes: 8_860_081_141,
			for_memory_gb: 16,
			thinks: false
		});
		expect(words).toBe(
			`Suggested for quick decisions · ${en.settings.size(8_860_081_141)} to download · for a computer with 16 GB of memory or more`
		);
	});

	it('names analyses, memory tier, and thinking for mistral-5-nano:95b-a7b', () => {
		const words = suggestionWords(en, {
			id: 'mistral-5-nano:95b-a7b',
			tasks: ['analyse'],
			download_bytes: 53_016_193_764,
			for_memory_gb: 96,
			thinks: true
		});
		expect(words).toBe(
			`Suggested for analyses, corrections and translations · ${en.settings.size(53_016_193_764)} to download · for a computer with 96 GB of memory or more · thinks before it answers, so it is slower`
		);
	});

	it('says whether it fits a server’s memory, when the shell knows it', () => {
		const model = {
			id: 'gemma4:26b',
			tasks: ['read_pages' as const],
			download_bytes: null,
			for_memory_gb: 32,
			thinks: false
		};
		expect(suggestionWords(en, model, true)).toContain(en.ollamaHere.fits);
		expect(suggestionWords(en, model, false)).toContain(en.ollamaHere.tooBig);
		const unknown = suggestionWords(en, model, null);
		expect(unknown).not.toContain(en.ollamaHere.fits);
		expect(unknown).not.toContain(en.ollamaHere.tooBig);
	});

	it('names every task it is suggested for, and leaves out what is not known', () => {
		const words = suggestionWords(en, {
			id: 'gemma4:e2b',
			tasks: ['read_pages', 'analyse'],
			download_bytes: null,
			for_memory_gb: null,
			thinks: false
		});
		expect(words).toBe('Suggested for reading pages and analyses, corrections and translations');
	});
});

describe('where a download stands', () => {
	const at = (stage: 'starting' | 'downloading' | 'checking' | 'finishing' | 'done', total = 0) =>
		pullWords(en, { model: 'gemma4:e2b', stage, total, completed: total / 2 });

	it('says each stage in words', () => {
		expect(at('starting')).toBe(en.ollamaHere.stage.starting);
		expect(at('checking')).toBe(en.ollamaHere.stage.checking);
		expect(at('finishing')).toBe(en.ollamaHere.stage.finishing);
		expect(at('done')).toBe(en.ollamaHere.stage.done);
	});

	it('gives the bytes while the files come down, and only once their size is known', () => {
		expect(at('downloading', 2_000_000_000)).toBe(
			`Downloading… ${en.settings.size(1_000_000_000)} of ${en.settings.size(2_000_000_000)}`
		);
		expect(at('downloading')).toBe(en.ollamaHere.stage.starting);
	});
});
