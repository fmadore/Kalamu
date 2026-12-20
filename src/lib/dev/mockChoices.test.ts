import { describe, expect, it } from 'vitest';
import catalogJson from '../../../crates/catalog/catalog.json';
import type { CannotRun } from '../bindings/CannotRun.js';
import type { Catalog } from '../bindings/Catalog.js';
import type { ResolvedSetups } from '../bindings/ResolvedSetups.js';
import type { ResolvedSetupsAsk } from '../bindings/ResolvedSetupsAsk.js';
import type { Settings } from '../bindings/Settings.js';
import type { SetupRequest } from '../bindings/SetupRequest.js';
import type { TaskChoices } from '../bindings/TaskChoices.js';
import type { TaskChoicesAsk } from '../bindings/TaskChoicesAsk.js';
import type { TaskRules } from '../bindings/TaskRules.js';
import answersJson from './choiceAnswers.json';
import decisionModelsJson from './decisionModels.json';
import { choicesCommand, type MockChoiceContext } from './mockChoices.js';
import taskRulesJson from './taskRules.json';

// Rust's answers to what the forms ask, written by `cargo test`
// (`crates/catalog/src/choice/tests.rs`): the stand-in behind `?mock` and the end-to-end tests
// must answer each the same, so what those tests see chosen is what the app chooses.

interface Computer {
	name: string;
	keyless: string[];
	not_downloaded: string[];
	speakers_missing: boolean;
}

interface Scenario {
	computer: Computer;
	choices: { ask: TaskChoicesAsk; answer: TaskChoices }[];
	setups: { ask: ResolvedSetupsAsk; answer: ResolvedSetups }[];
}

const scenarios = answersJson as unknown as Scenario[];

/** The bundled catalogue as the app hands it to the interface, as `mock.ts` builds it. */
const catalog = {
	...(catalogJson as unknown as Catalog),
	models: [
		...(catalogJson as unknown as Catalog).models,
		...(decisionModelsJson as unknown as Catalog['models'])
	],
	decision_models: []
} as Catalog;

function contextOf(computer: Computer): MockChoiceContext {
	return {
		catalog: () => catalog,
		rules: () => taskRulesJson as TaskRules[],
		settings: () => ({}) as Settings,
		whyNot: (provider: string, model: string): CannotRun | null =>
			computer.keyless.includes(provider)
				? 'key_missing'
				: computer.not_downloaded.includes(`${provider}/${model}`)
					? 'not_downloaded'
					: null,
		speakersMissing: (request: SetupRequest) =>
			computer.speakers_missing &&
			catalog.providers.some((p) => p.id === request.provider && p.local)
	};
}

/** An answer as it crosses the bridge: what is undefined is not sent. */
const sent = (value: unknown) => JSON.parse(JSON.stringify(value)) as unknown;

describe("the stand-in's model choices", () => {
	it('has answers to hold to', () => {
		expect(scenarios.length).toBeGreaterThan(0);
		for (const s of scenarios) {
			expect(s.choices.length).toBeGreaterThan(0);
			expect(s.setups.length).toBeGreaterThan(0);
		}
	});

	for (const scenario of scenarios) {
		const ctx = contextOf(scenario.computer);
		it(`offers what Rust offers (${scenario.computer.name})`, () => {
			for (const { ask, answer } of scenario.choices) {
				expect(
					sent(choicesCommand('task_choices', { ask: structuredClone(ask) }, ctx)),
					JSON.stringify(ask)
				).toEqual(answer);
			}
		});
		it(`resolves set-ups as Rust resolves them (${scenario.computer.name})`, () => {
			for (const { ask, answer } of scenario.setups) {
				expect(
					sent(choicesCommand('resolve_setups', { ask: structuredClone(ask) }, ctx)),
					JSON.stringify(ask)
				).toEqual(answer);
			}
		});
	}
});
