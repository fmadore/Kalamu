// Workflows in the interface: whether a workflow suits the files it is started on, a status's
// chip, and the list of ready-made example kinds. Building a prompt step (`preset_pipeline`),
// building an example workflow (`example_workflow`), and editing steps (`edit_workflow`) all
// live in Rust so the app and `kalamu-cli` share one implementation (#498).

import type { InputKind } from './bindings/InputKind.js';
import type { RunStatus } from './bindings/RunStatus.js';
import type { StepInput } from './bindings/StepInput.js';
import type { StepState } from './bindings/StepState.js';
import type { Task } from './bindings/Task.js';
import type { Workflow } from './bindings/Workflow.js';
import type { WorkflowExample } from './bindings/WorkflowExample.js';
import { type Rules, rulesFor } from './newJob.js';

export const SOURCES: StepInput = { kind: 'sources' };

export type Example = WorkflowExample;

/** Ready-made example workflows in the order Workflows lists them, with each example's step
 * tasks so the list can filter examples and draw their preview diagrams without building them. */
export const EXAMPLE_TASKS: Record<Example, Task[]> = {
	letters: ['text_extraction', 'analysis'],
	interviews: ['audio_transcription', 'analysis'],
	library: ['text_correction', 'analysis'],
	translated: ['text_extraction', 'translation', 'analysis'],
	ocr_keep_layout: ['text_extraction', 'text_correction']
};

export const EXAMPLES = Object.keys(EXAMPLE_TASKS) as Example[];

export function blankWorkflow(): Workflow {
	return { id: '', name: '', version: 0, steps: [], updated_at: 0 };
}

/** Whether a ready-made example can start on sources of `kinds`. */
export function exampleFits(kind: Example, kinds: InputKind[], rules: Rules): boolean {
	const first = rulesFor(rules, EXAMPLE_TASKS[kind][0]);
	return kinds.every((k) => first.sources.includes(k));
}

/**
 * Whether a workflow can start on sources of these kinds: every step that works on the files
 * reads them. Text frozen from an earlier job suits a workflow that starts by correcting or
 * analysing, not one that starts by reading scans. The engine checks it again at the start.
 */
export function startsOn(workflow: Workflow, kinds: InputKind[], rules: Rules): boolean {
	return workflow.steps.every(
		(s) =>
			s.input.kind !== 'sources' ||
			kinds.every((k) => rulesFor(rules, s.pipeline.task).sources.includes(k))
	);
}

/** The chip class for a run's or a step's status. */
export function tone(status: RunStatus | StepState): string {
	switch (status) {
		case 'needs_you':
		case 'review':
		case 'attention':
		case 'paused':
			return 'warn';
		case 'stopped':
		case 'cancelled':
		case 'blocked':
		case 'failed':
			return 'danger';
		case 'finished':
		case 'done':
			return 'ok';
		case 'running':
		case 'waiting':
		case 'done_with_errors':
			return '';
	}
}
