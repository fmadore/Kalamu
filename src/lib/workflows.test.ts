import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { WorkflowStep } from './bindings/WorkflowStep.js';
import rulesJson from './dev/taskRules.json';
import type { Rules } from './newJob.js';
import { en } from './i18n/index.js';
import { EXAMPLES, type Example, exampleWorkflow, presetPipeline, startsOn } from './workflows.js';

const rules = rulesJson as Rules;

const inputs = (steps: WorkflowStep[]) =>
	steps.map((s) => (s.input.kind === 'sources' ? 'files' : s.input.step));

const catalog = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
const presets = readFileSync('crates/prompts/src/defaults.rs', 'utf8');

describe('example workflows', () => {
	it('check the text read before the analysis reads it, with presets that exist', () => {
		for (const kind of Object.keys(EXAMPLES) as Example[]) {
			const w = exampleWorkflow(
				kind,
				en.workflows.examples[kind],
				catalog,
				rules,
				() => true,
				() => ['txt']
			);
			expect(w.name).toBe(en.workflows.examples[kind].name);
			expect(en.workflows.examples[kind].steps).toHaveLength(w.steps.length);
			// Each later step reads the one before it, and only the first is checked.
			expect(inputs(w.steps)).toEqual(['files', ...w.steps.slice(1).map((_, i) => i)]);
			expect(w.steps.map((s) => s.review)).toEqual(w.steps.map((_, i) => i === 0));
			for (const s of w.steps) {
				expect(s.pipeline.setups[0].model).not.toBe('');
				// A model that takes no prompt (Voxtral's transcription) has none, as in New job.
				const preset = s.pipeline.setups[0].preset_id;
				if (preset !== null) expect(presets).toContain(`"${preset}"`);
			}
		}
	});

	it('translates into a language left for the researcher to choose', () => {
		const w = exampleWorkflow(
			'translated',
			en.workflows.examples.translated,
			catalog,
			rules,
			() => true,
			() => ['txt']
		);
		expect(w.steps.map((s) => s.pipeline.task)).toEqual([
			'text_extraction',
			'translation',
			'analysis'
		]);
		// No language chosen: the engine refuses to save it until one is.
		expect(w.steps[1].pipeline.settings.languages).toEqual({ mode: 'auto' });
		// The analysis reads the translation.
		expect(w.steps[2].input).toEqual({ kind: 'step', step: 1 });
	});
});

describe('steps made from prompts', () => {
	const entities = { id: 'analysis.entities', name: 'People and places' };

	it('runs a prompt on the model New job would offer, as a step to add', () => {
		const p = presetPipeline(
			'analysis',
			entities.id,
			entities.name,
			catalog,
			rules,
			() => true,
			() => ['txt']
		);
		expect(p.name).toBe('People and places');
		expect(p.setups).toHaveLength(1);
		expect(p.setups[0].model).not.toBe('');
		expect(p.setups[0].preset_id).toBe('analysis.entities');
		expect(p.formats).toEqual(['txt']);
	});
});

describe('starting a workflow on text already read', () => {
	it('suits workflows that start by correcting or analysing, not by reading scans', () => {
		const words = en.workflows.examples;
		const make = (kind: Example) =>
			exampleWorkflow(
				kind,
				words[kind],
				catalog,
				rules,
				() => true,
				() => []
			);
		expect(startsOn(make('library'), ['text'], rules)).toBe(true);
		expect(startsOn(make('letters'), ['text'], rules)).toBe(false);
		expect(startsOn(make('letters'), ['pdf', 'image'], rules)).toBe(true);
		expect(startsOn(make('interviews'), ['text'], rules)).toBe(false);
		const ocrKeep = make('ocr_keep_layout');
		expect(startsOn(ocrKeep, ['pdf', 'image'], rules)).toBe(true);
		expect(ocrKeep.steps).toHaveLength(2);
		expect(ocrKeep.steps[0].pipeline.setups[0].provider).toBe('tesseract');
		expect(ocrKeep.steps[1].pipeline.task).toBe('text_correction');
		expect(ocrKeep.steps[1].pipeline.setups[0].preset_id).toBe('text_correction.keep_layout');
		expect(ocrKeep.steps[1].pipeline.setups[0].options.with_page).toBe(true);
		expect(ocrKeep.steps[1].pipeline.formats).toEqual(
			expect.arrayContaining(['alto', 'page_xml', 'searchable_pdf'])
		);

		// Explicit default language is applied to Step 1 (Tesseract cannot auto-detect).
		const ocrKeepFr = exampleWorkflow(
			'ocr_keep_layout',
			words.ocr_keep_layout,
			catalog,
			rules,
			() => true,
			() => [],
			'fr'
		);
		expect(ocrKeepFr.steps[0].pipeline.settings.languages).toEqual({
			mode: 'explicit',
			languages: ['fr']
		});

		// When only a text-only own-server model is available for text_correction, Step 2 does
		// not force `with_page: true` onto a model that cannot read images.
		const template = catalog.models.find((m) => m.tasks.includes('analysis'))!;
		const ownTextOnly = {
			...template,
			provider: 'own-local',
			id: 'qwen3:4b',
			name: 'qwen3:4b',
			inputs: ['text/plain']
		};
		const ownCatalog: Catalog = {
			...catalog,
			providers: [
				...catalog.providers,
				{ ...catalog.providers[0], id: 'own-local', name: 'Ollama' }
			],
			models: [...catalog.models, ownTextOnly]
		};
		const ownRules: Rules = rules.map((r) =>
			r.task === 'text_correction'
				? {
						...r,
						models: [
							...r.models,
							{
								provider: 'own-local',
								model: 'qwen3:4b',
								recommended: false,
								provider_default: true
							}
						]
					}
				: r
		);
		const ocrTextOnly = exampleWorkflow(
			'ocr_keep_layout',
			words.ocr_keep_layout,
			ownCatalog,
			ownRules,
			(provider, model) =>
				provider === 'tesseract' || (provider === 'own-local' && model === 'qwen3:4b'),
			() => [],
			'en'
		);
		expect(ocrTextOnly.steps[1].pipeline.setups[0].provider).toBe('own-local');
		expect(ocrTextOnly.steps[1].pipeline.setups[0].model).toBe('qwen3:4b');
		expect(ocrTextOnly.steps[1].pipeline.setups[0].options.with_page).toBeUndefined();
	});
});
