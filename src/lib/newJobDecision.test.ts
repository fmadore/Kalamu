// A saved pipeline's quick decision read back into the form as it was (#494, #498).
// Quick-decision model selection (`Catalog::new_choice`) and request building (`Catalog::request`)
// live exclusively in Rust and are verified by `crates/catalog/tests/choice_contract.rs`.

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import decisionModels from './dev/decisionModels.json';
import { draftsOf, formPipeline } from './newJob.js';
import type { Draft } from './newJobModels.js';

const bundled = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
const catalog: Catalog = {
	...bundled,
	models: [...bundled.models, ...(decisionModels as unknown as Catalog['models'])],
	decision_models: []
};

interface Fixture {
	requests: { choice: Draft; request: SetupRequest }[];
}
const fixture = JSON.parse(
	readFileSync('crates/catalog/fixtures/decision_choices.json', 'utf8')
) as Fixture;

describe('a quick decision in New job', () => {
	it('keeps its questions, their set and its level of detail in a saved pipeline', () => {
		const { choice, request } = fixture.requests[0];
		const pipeline = formPipeline({
			name: 'Sorting',
			task: 'quick_decision',
			setups: [request],
			settings: {
				languages: { mode: 'auto' },
				sample_pages: null,
				line_breaks: null,
				pace: 'fast'
			},
			formats: ['csv'],
			destination: { kind: 'beside_sources' }
		});
		expect(pipeline.setups[0].question_set).toBe('Archive pages');
		expect(pipeline.setups[0].options.resolution).toBe('high');
		const [back] = draftsOf(pipeline, catalog);
		expect(back.questions).toEqual(choice.questions);
		expect(back.questionSet).toBe('Archive pages');
		expect(back.resolution).toBe('high');
	});
});
