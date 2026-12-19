// Display and capability helpers for models, and `TaskChoices` picker projections (#498).
// Model selection, provider defaults, kept-here filtering, offered formats and request building
// are tested directly in Rust (`crates/catalog/tests/choice_contract.rs` and
// `crates/engine/src/starts.rs`).

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { Task } from './bindings/Task.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import rulesJson from './dev/taskRules.json';
import { type Rules, rulesFor } from './newJob.js';
import {
	acceptsPrompt,
	asksQuestion,
	canonicalId,
	dictionaryNames,
	findModel,
	IMAGES,
	lastOfflineOf,
	readLastOffline,
	readsImages,
	readsInput,
	replacedModel,
	vocabularyOf
} from './newJobModels.js';
import {
	defaultForProvider,
	emptyChoices,
	emptyDraft,
	mergeDefaultForProvider,
	mergePickerModelsOf,
	offeredModels,
	pickerModelsOf
} from './taskChoices.svelte.js';

const catalog = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
const rules = rulesJson as Rules;
const rule = (task: Task) => rulesFor(rules, task);

describe('model display and capability helpers', () => {
	it('keeps only offline models in lastOfflineOf, with languages when detection is absent', () => {
		const tesseract = { ...emptyDraft(), provider: 'tesseract', model: 'tesseract-5' };
		const last = lastOfflineOf(catalog, tesseract, ['fr', 'en']);
		expect(last).toEqual({ provider: 'tesseract', model: 'tesseract-5', languages: ['fr', 'en'] });
		expect(readLastOffline(JSON.parse(JSON.stringify(last)))).toEqual(last);
		expect(readLastOffline({ provider: 'x' })).toBeNull();

		const whisper = { ...emptyDraft(), provider: 'whisper', model: 'whisper-base' };
		expect(lastOfflineOf(catalog, whisper, ['fr'])?.languages).toEqual([]);

		const cloud = { ...emptyDraft(), provider: 'gemini', model: 'gemini-helium' };
		expect(lastOfflineOf(catalog, cloud, ['fr'])).toBeNull();
	});

	it('resolves aliases and detects replaced or retired models', () => {
		const old = findModel(catalog, 'gemini', 'gemini-4-argon');
		expect(old).toBeDefined();
		const rep = replacedModel(catalog, rule('analysis').models, old);
		expect(rep?.retired).toBe(false);
		expect(rep?.replacement?.id).toBe('gemini-4-carbon');
		expect(canonicalId(catalog, 'gemini', 'gemini-helium')).toBe('gemini-helium');
	});

	it('checks input capabilities, prompts, screening questions and vocabulary deduplication', () => {
		const helium = findModel(catalog, 'gemini', 'gemini-helium');
		expect(readsInput(helium, [IMAGES])).toBe(true);
		expect(readsImages(helium)).toBe(true);
		expect(acceptsPrompt(helium)).toBe(true);

		const tesseract = findModel(catalog, 'tesseract', 'tesseract-5');
		expect(acceptsPrompt(tesseract)).toBe(false);

		const screeningDraft = {
			...emptyDraft('analysis.screening'),
			provider: 'gemini',
			model: 'gemini-helium'
		};
		expect(asksQuestion(catalog, 'analysis', screeningDraft)).toBe(true);
		expect(asksQuestion(catalog, 'text_extraction', screeningDraft)).toBe(false);

		expect(vocabularyOf('Bobo-Dioulasso, Ouagadougou\nbobo-dioulasso; \nKoudougou')).toBe(
			'Bobo-Dioulasso\nOuagadougou\nKoudougou'
		);
		expect(
			dictionaryNames([
				{ label: 'B', documents: 1 },
				{ label: 'A', documents: 5 },
				{ label: 'A', documents: 2 }
			])
		).toEqual(['A', 'B']);
	});

	it('projects Rust TaskChoices onto picker model lists and prepends replaced chosen models', () => {
		const choices: TaskChoices = {
			...emptyChoices(),
			providers: ['gemini'],
			offered: { gemini: ['gemini-helium', 'gemini-4-carbon'] },
			provider_defaults: { gemini: 'gemini-helium' },
			merge_providers: ['gemini'],
			merge_offered: { gemini: ['gemini-helium'] },
			merge_defaults: { gemini: 'gemini-helium' }
		};
		expect(offeredModels(catalog, choices, 'gemini').map((m) => m.id)).toEqual([
			'gemini-helium',
			'gemini-4-carbon'
		]);
		expect(defaultForProvider(choices, 'gemini')).toBe('gemini-helium');
		expect(mergeDefaultForProvider(choices, 'gemini')).toBe('gemini-helium');

		// A set-up naming a replaced model still shows it first in its picker.
		const oldDraft = {
			...emptyDraft(),
			provider: 'gemini',
			model: 'gemini-4-argon',
			mergeProvider: 'gemini',
			mergeModel: 'gemini-4-argon'
		};
		expect(pickerModelsOf(catalog, choices, oldDraft).map((m) => m.id)).toEqual([
			'gemini-4-argon',
			'gemini-helium',
			'gemini-4-carbon'
		]);
		expect(mergePickerModelsOf(catalog, choices, oldDraft).map((m) => m.id)).toEqual([
			'gemini-4-argon',
			'gemini-helium'
		]);
	});
});
