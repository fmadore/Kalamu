import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { Preset } from './bindings/Preset.js';
import type { Task } from './bindings/Task.js';
import rulesJson from './dev/taskRules.json';
import { messages, setLocale } from './i18n/index.js';
import { type Rules, rulesFor } from './newJob.js';
import { type Draft, newDraft, toRequest } from './newJobModels.js';
import {
	CARDS_AT_MOST,
	chooseForAll,
	fieldsFilled,
	promptTakers,
	promptWord,
	sharedPrompt,
	shownAsCards
} from './promptStep.js';

const catalog = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
const rules = rulesJson as Rules;
const rule = (task: Task) => rulesFor(rules, task);

/** A draft on a provider's model, the prompt given. */
function on(provider: string, model: string, presetId: string): Draft {
	return { ...newDraft(catalog, rule('text_extraction'), presetId, () => true), provider, model };
}
const gemini = (p = 'text_extraction.printed') => on('gemini', 'gemini-4-hydrogen', p);
const claude = (p = 'text_extraction.printed') => on('anthropic', 'claude-sonnet-5-5', p);
const tesseract = (p = 'text_extraction.printed') => on('tesseract', 'tesseract-5', p);

const preset = (id: string, extra: Partial<Preset> = {}): Preset => ({
	id,
	task: 'analysis',
	name: id,
	description: '',
	instructions: '',
	user_prompt: '',
	builtin: false,
	modified: false,
	...extra
});

afterEach(() => setLocale('en'));

describe('the prompt step', () => {
	it('shows up to ten prompts as cards, more as a list', () => {
		const some = (n: number) => Array.from({ length: n }, (_, i) => preset(`p${i}`));
		expect(CARDS_AT_MOST).toBe(10);
		expect(shownAsCards(some(2))).toBe(true);
		// An analysis ships nine: one of the researcher's own keeps the cards.
		expect(shownAsCards(some(10))).toBe(true);
		expect(shownAsCards(some(11))).toBe(false);
	});

	it('knows the set-ups whose model takes a prompt', () => {
		expect(tesseract().model).toBe('tesseract-5');
		expect(promptTakers(catalog, [gemini(), tesseract(), claude()])).toEqual([0, 2]);
		expect(promptTakers(catalog, [tesseract()])).toEqual([]);
	});

	it('finds the prompt the set-ups share, leaving out models that take none', () => {
		expect(sharedPrompt(catalog, [gemini()])).toBe('text_extraction.printed');
		expect(sharedPrompt(catalog, [gemini(), claude()])).toBe('text_extraction.printed');
		// Tesseract keeps whatever prompt it was given: it is not sent, so it does not split them.
		expect(sharedPrompt(catalog, [gemini(), tesseract('text_extraction.newspaper')])).toBe(
			'text_extraction.printed'
		);
		expect(sharedPrompt(catalog, [gemini(), claude('text_extraction.newspaper')])).toBe(undefined);
		expect(sharedPrompt(catalog, [tesseract()])).toBe(null);
	});

	it('gives every set-up the prompt chosen once, and sends none to a model that takes none', () => {
		const drafts = [gemini(), claude('text_extraction.newspaper'), tesseract()];
		chooseForAll(drafts, 'text_extraction.handwritten');
		expect(drafts.map((d) => d.presetId)).toEqual([
			'text_extraction.handwritten',
			'text_extraction.handwritten',
			'text_extraction.handwritten'
		]);
		expect(drafts.map((d) => toRequest(catalog, 'text_extraction', d).preset_id)).toEqual([
			'text_extraction.handwritten',
			'text_extraction.handwritten',
			null
		]);
	});

	it('names the prompt in the task’s word, in English and French', () => {
		expect(promptWord('analysis')).toBe('analysis');
		expect(promptWord('contents')).toBe('contents');
		expect(promptWord('text_extraction')).toBe('prompt');
		expect(promptWord('audio_transcription')).toBe('prompt');
		const m = messages();
		expect(m.newJob.promptStep.title.analysis).toBe('Which analysis should the model make?');
		setLocale('fr');
		expect(messages().newJob.promptStep.title.analysis).toBe(
			'Quelle analyse le modèle doit-il faire ?'
		);
	});

	it('lists what an analysis or an entry fills in, in the interface’s language', () => {
		const words = { title: 'Title', pages: 'Pages' };
		const fields = {
			fields: [
				{
					key: 'people',
					label: 'People',
					instructions: '',
					kind: { type: 'list' as const, max: 30 },
					reason: false
				}
			]
		};
		expect(fieldsFilled('text_extraction', preset('x', { schema: fields }), words)).toEqual([]);
		expect(fieldsFilled('analysis', preset('x', { schema: fields }), words)).toEqual(['People']);
		expect(fieldsFilled('contents', preset('x', { schema: fields }), words)).toEqual([
			'Title',
			'Pages',
			'People'
		]);
		expect(fieldsFilled('analysis', preset('x'), words)).toEqual([]);
		expect(fieldsFilled('analysis', undefined, words)).toEqual([]);
	});
});
