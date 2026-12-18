// A quick decision's set-up in New job's copy of the rules (#498), checked against the fixture
// Rust's `Catalog::new_choice` and `Catalog::request` are checked against too
// (crates/catalog/tests/choice_contract.rs), on the bundled catalogue as the app hands it to the
// interface (`Catalog::for_interface`: its decision models, src/lib/dev/decisionModels.json, among
// the others). And a saved pipeline's quick decision read back into the form as it was.

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Catalog } from './bindings/Catalog.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { TaskRules } from './bindings/TaskRules.js';
import decisionModels from './dev/decisionModels.json';
import rulesJson from './dev/taskRules.json';
import { draftsOf, formPipeline, rulesFor } from './newJob.js';
import { type Draft, newDraft, offeredCount, toRequest } from './newJobModels.js';

const bundled = JSON.parse(readFileSync('crates/catalog/catalog.json', 'utf8')) as Catalog;
const catalog: Catalog = {
	...bundled,
	models: [...bundled.models, ...(decisionModels as unknown as Catalog['models'])],
	decision_models: []
};
const rule = rulesFor(rulesJson as TaskRules[], 'quick_decision');

interface Fixture {
	drafts: { needs: string[]; model: [string, string] }[];
	requests: { choice: Draft; request: SetupRequest }[];
}
const fixture = JSON.parse(
	readFileSync('crates/catalog/fixtures/decision_choices.json', 'utf8')
) as Fixture;

/** As serde reads it: a field left out and one set to nothing are the same. */
const plain = (value: unknown) =>
	JSON.parse(JSON.stringify(value, (_, v: unknown) => (v === null ? undefined : v))) as unknown;

describe('a quick decision in New job', () => {
	it('starts on the model Rust starts on, Gemini Decision 2 and d1-2B both offered', () => {
		for (const c of fixture.drafts) {
			const draft = newDraft(catalog, rule, null, () => true, [], c.needs);
			expect([draft.provider, draft.model]).toEqual(c.model);
		}
		// Pictures and texts: Google's model and the one run on this computer.
		expect(offeredCount(catalog, rule, ['image/*'])).toBe(2);
		expect(offeredCount(catalog, rule, ['text/plain'])).toBe(2);
	});

	it('sends what Rust sends for the same choice', () => {
		expect(fixture.requests.length).toBeGreaterThan(2);
		for (const c of fixture.requests) {
			expect(plain(toRequest(catalog, 'quick_decision', c.choice))).toEqual(plain(c.request));
		}
	});

	it('keeps its questions, their set and its level of detail in a saved pipeline', () => {
		const draft = { ...fixture.requests[0].choice };
		const pipeline = formPipeline({
			name: 'Sorting',
			task: 'quick_decision',
			catalog,
			rule,
			drafts: [draft],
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
		expect(back.questions).toEqual(draft.questions);
		expect(back.questionSet).toBe('Archive pages');
		expect(back.resolution).toBe('high');
	});
});
