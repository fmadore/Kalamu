import { describe, expect, it } from 'vitest';
import type { ModelLoad } from './bindings/ModelLoad.js';
import { en } from './i18n/index.js';
import { fr } from './i18n/fr/index.js';
import { loadDetails, loadSentence, memorySize, paceSentence } from './modelLoad.js';

// Ollama's documented /api/ps answer, as the providers' fixture holds it (#375).
const partly: ModelLoad = {
	model: 'gemma3:12b',
	size_bytes: 10342436864,
	graphics_bytes: 6442450944,
	context: 16384,
	until: '2026-12-10T14:38:31.83753+01:00',
	place: 'partly',
	graphics_percent: 62
};

describe('how a model runs on its server', () => {
	it('says what part is out of the graphics memory and what helps', () => {
		const said = loadSentence(en, partly);
		expect(said).toContain('Only 62% of gemma3:12b (10.3 GB)');
		expect(said).toContain('“Reads up to”');
		expect(loadSentence(fr, partly)).toContain('«\u00a0Lit jusqu’à\u00a0»');
		expect(loadSentence(fr, partly)).toMatch(/^Seuls 62\s%/);
	});

	it('says a model on the processor as what it is, not a fault', () => {
		const said = loadSentence(en, {
			...partly,
			graphics_bytes: 0,
			place: 'processor',
			graphics_percent: 0
		});
		expect(said).toContain('runs on the processor (10.3 GB)');
		expect(said).toContain('nothing is wrong');
		expect(said).not.toContain('Reads up to');
	});

	it('says a model wholly in the graphics memory plainly', () => {
		const said = loadSentence(en, {
			...partly,
			graphics_bytes: partly.size_bytes,
			place: 'graphics',
			graphics_percent: 100
		});
		expect(said).toContain('wholly in the graphics memory');
	});

	it('gives the context and the unloading time where the server said them', () => {
		const details = loadDetails(en, partly);
		expect(details[0]).toBe('reads up to 16,384 tokens');
		expect(details[1]).toMatch(/^stays loaded until /);
		expect(loadDetails(en, { ...partly, context: undefined, until: 'soon' })).toEqual([]);
	});

	it('writes sizes in the interface language', () => {
		expect(memorySize(en, 3_100_000_000)).toBe('3.1 GB');
		expect(memorySize(fr, 3_100_000_000)).toBe('3,1 Go');
		expect(memorySize(en, 640_000_000)).toBe('640 MB');
	});
});

describe('how long a page takes on a server', () => {
	it('says the seconds a page, and the loading apart where it was counted', () => {
		expect(paceSentence(en, { seconds: 4.04, pages: 3 })).toBe('about 4 s a page on this server');
		expect(paceSentence(en, { seconds: 12.6, pages: 3, loading_seconds: 9 })).toBe(
			'about 13 s a page on this server, and 9 s more for the first while the model loads'
		);
		expect(paceSentence(fr, { seconds: 4.5, pages: 3 })).toBe(
			'environ 4,5 s par page sur ce serveur'
		);
	});
});
