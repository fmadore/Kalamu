import { describe, expect, it } from 'vitest';
import { en } from './i18n/en.js';
import { pullWords, suggestionWords } from './ollamaPull.js';

describe('a model suggested for Ollama on this computer', () => {
	it('says what it is for, its download size, the memory it ran on, and that it thinks', () => {
		const words = suggestionWords(en, {
			id: 'qwen3:4b',
			tasks: ['analyse'],
			download_bytes: 2_497_293_931,
			seen_on_memory_gb: 16,
			thinks: true
		});
		expect(words).toBe(
			`Suggested for analyses, corrections and translations · a ${en.settings.size(2_497_293_931)} download · ran on a computer with 16 GB of memory · thinks before it answers, so it is slower`
		);
	});

	it('leaves out what is not known rather than guessing it', () => {
		const words = suggestionWords(en, {
			id: 'embeddinggemma:latest',
			tasks: ['search_by_meaning'],
			download_bytes: null,
			seen_on_memory_gb: null,
			thinks: false
		});
		expect(words).toBe('Suggested for the search by meaning');
	});

	it('names every task it is suggested for', () => {
		const words = suggestionWords(en, {
			id: 'gemma3:4b',
			tasks: ['read_pages', 'analyse'],
			download_bytes: null,
			seen_on_memory_gb: null,
			thinks: false
		});
		expect(words).toBe('Suggested for reading pages and analyses, corrections and translations');
	});
});

describe('where a download stands', () => {
	const at = (stage: 'starting' | 'downloading' | 'checking' | 'finishing' | 'done', total = 0) =>
		pullWords(en, { model: 'gemma3:4b', stage, total, completed: total / 2 });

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
