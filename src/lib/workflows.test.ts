// Workflow display and source-compatibility helpers in the interface (#498).
// Building prompt steps (`preset_pipeline`) and example workflows (`example_workflow`) live in
// Rust and are tested in `crates/engine/src/starts.rs`.

import { describe, expect, it } from 'vitest';
import type { Task } from './bindings/Task.js';
import type { Workflow } from './bindings/Workflow.js';
import rulesJson from './dev/taskRules.json';
import type { Rules } from './newJob.js';
import { en } from './i18n/index.js';
import {
	blankWorkflow,
	EXAMPLE_TASKS,
	EXAMPLES,
	exampleFits,
	SOURCES,
	startsOn,
	tone
} from './workflows.js';

const rules = rulesJson as Rules;

function workflowOf(tasks: Task[]): Workflow {
	return {
		...blankWorkflow(),
		steps: tasks.map((task, i) => ({
			pipeline: {
				id: '',
				name: task,
				task,
				setups: [],
				settings: {
					languages: { mode: 'auto' },
					sample_pages: null,
					line_breaks: null,
					pace: 'fast'
				},
				formats: [],
				destination: { kind: 'beside_sources' },
				updated_at: 0
			},
			input: i === 0 ? SOURCES : { kind: 'step', step: i - 1 },
			review: i === 0
		}))
	};
}

describe('example workflows and source compatibility', () => {
	it('lists every ready-made example with English labels', () => {
		for (const kind of EXAMPLES) {
			expect(en.workflows.examples[kind].name).toBeTruthy();
			expect(en.workflows.examples[kind].steps.length).toBeGreaterThanOrEqual(2);
			expect(EXAMPLE_TASKS[kind]).toHaveLength(en.workflows.examples[kind].steps.length);
		}
	});

	it('checks whether an example or workflow can start on sources of given kinds', () => {
		expect(exampleFits('library', ['text'], rules)).toBe(true);
		expect(exampleFits('letters', ['text'], rules)).toBe(false);
		expect(exampleFits('letters', ['pdf', 'image'], rules)).toBe(true);
		expect(exampleFits('interviews', ['text'], rules)).toBe(false);
		expect(exampleFits('ocr_keep_layout', ['pdf', 'image'], rules)).toBe(true);

		expect(startsOn(workflowOf(['text_correction', 'analysis']), ['text'], rules)).toBe(true);
		expect(startsOn(workflowOf(['text_extraction', 'analysis']), ['text'], rules)).toBe(false);
		expect(startsOn(workflowOf(['text_extraction', 'analysis']), ['pdf', 'image'], rules)).toBe(
			true
		);
	});

	it('maps run and step statuses to chip tones', () => {
		expect(tone('finished')).toBe('ok');
		expect(tone('needs_you')).toBe('warn');
		expect(tone('failed')).toBe('danger');
		expect(tone('running')).toBe('');
	});
});
