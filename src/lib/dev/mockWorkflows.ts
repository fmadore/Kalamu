// Sample workflows for the browser preview (`?mock&view=workflows`, `view=workflow`,
// `view=run`): extraction then analysis of the sample bulletin, its run waiting for the
// extraction's review. Development builds only.

import type { JobSummary } from '../bindings/JobSummary.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import type { RunStep } from '../bindings/RunStep.js';
import type { RunView } from '../bindings/RunView.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import type { StartRun } from '../bindings/StartRun.js';
import type { StepEdit } from '../bindings/StepEdit.js';
import type { StepInput } from '../bindings/StepInput.js';
import type { Workflow } from '../bindings/Workflow.js';
import { freeName } from './freeName.js';
import { WORKFLOW_NAME, say } from './mockNames.js';

export const WORKFLOW_ID = 'workflow-00000000-0000-0000-0000-0000000000w1';
export const RUN_ID = '00000000-0000-0000-0000-0000000000r1';

let workflows: Workflow[] = [];
let runs: RunView[] = [];

function frozen(pipeline: Pipeline, input: RunStep['input'], review: boolean): RunStep {
	return {
		name: pipeline.name,
		task: pipeline.task,
		input,
		review,
		setups: [],
		settings: pipeline.settings,
		output: {
			formats: pipeline.formats,
			destination: pipeline.destination,
			options: { piece_markers: true, speaker_labels: true, timestamps: true }
		},
		progress: { job_id: null, approval: null, error: null }
	};
}

/** One workflow from the sample pipelines, and a run of it on the sample bulletin. */
export function seedWorkflows(
	extract: Pipeline,
	analyse: Pipeline,
	extraction: JobSummary,
	source: SourceFile
): void {
	workflows = [
		{
			id: WORKFLOW_ID,
			name: WORKFLOW_NAME,
			version: 3,
			steps: [
				{ pipeline: extract, input: { kind: 'sources' }, review: true },
				{ pipeline: analyse, input: { kind: 'step', step: 0 }, review: false }
			],
			updated_at: Date.now() - 86_400_000
		}
	];
	const first = frozen(extract, { kind: 'sources' }, true);
	first.progress.job_id = extraction.id;
	runs = [
		{
			run: {
				id: RUN_ID,
				name: say('Bulletin, June 1957', 'Bulletin, juin 1957'),
				workflow_id: WORKFLOW_ID,
				workflow_name: workflows[0].name,
				version: 3,
				created_at: Date.now() - 3_600_000,
				sources: [source],
				steps: [first, frozen(analyse, { kind: 'step', step: 0 }, false)],
				project: null,
				collection: null,
				cancelled: false
			},
			status: 'needs_you',
			steps: [
				{ state: 'review', needs_you: true, job: extraction },
				{ state: 'waiting', needs_you: false, job: null }
			]
		}
	];
}

/**
 * A stand-in for the app's step rules (`prompts`), good enough to click through the editor: a
 * step added or moved reads the files, one removed is no longer read, and every step is offered
 * the files and each step before it. The app's own rules are tested in Rust.
 */
function edited(workflow: Workflow, edit: StepEdit | null) {
	const files: StepInput = { kind: 'sources' };
	let steps = [...workflow.steps];
	let name = workflow.name;
	switch (edit?.kind) {
		case 'add':
			steps.push({ pipeline: edit.pipeline, input: files, review: false });
			name = name.trim() ? name : edit.pipeline.name;
			break;
		case 'input':
			steps[edit.step] = { ...steps[edit.step], input: edit.input };
			break;
		case 'move': {
			const [moved] = steps.splice(edit.from, 1);
			steps.splice(edit.to, 0, moved);
			steps = steps.map((s) => ({ ...s, input: files }));
			break;
		}
		case 'remove':
			steps = steps.filter((_, i) => i !== edit.step).map((s) => ({ ...s, input: files }));
			break;
		case 'prompt':
			steps[edit.step] = {
				...steps[edit.step],
				pipeline: {
					...steps[edit.step].pipeline,
					setups: steps[edit.step].pipeline.setups.map((x) => ({ ...x, preset_id: edit.preset_id }))
				}
			};
			break;
		case undefined:
			break;
	}
	return {
		workflow: { ...workflow, name, steps },
		steps: steps.map((_, i) => ({
			inputs: [files, ...steps.slice(0, i).map((_, j): StepInput => ({ kind: 'step', step: j }))],
			read: steps.some((s) => s.input.kind === 'step' && s.input.step === i)
		}))
	};
}

/** Answers a workflow command, or `undefined` for any other. */
export function workflowCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'list_workflows':
			return workflows;
		case 'save_workflow': {
			const w = a.workflow as Workflow;
			const id = w.id || `workflow-${workflows.length + 1}`;
			const name = freeName(workflows, w.id, w.name);
			const saved = { ...w, id, name, version: w.version + 1, updated_at: Date.now() };
			workflows = [...workflows.filter((x) => x.id !== id), saved];
			return saved;
		}
		case 'edit_workflow':
			return edited(a.workflow as Workflow, (a.edit ?? null) as StepEdit | null);
		case 'duplicate_workflow': {
			const original = workflows.find((x) => x.id === a.id);
			if (!original) return null;
			const copy = {
				...original,
				id: `workflow-${workflows.length + 1}`,
				name: freeName(workflows, '', a.name as string),
				version: 1
			};
			workflows = [...workflows, copy];
			return copy;
		}
		case 'delete_workflow':
			workflows = workflows.filter((x) => x.id !== a.id);
			return null;
		case 'export_workflow':
			return String(a.path).replace(/\.json$/i, '.md');
		case 'list_runs':
			return runs;
		case 'get_run':
			return runs.find((r) => r.run.id === a.id) ?? null;
		case 'job_step': {
			for (const view of runs) {
				const step = view.steps.findIndex((s) => s.job?.id === a.id);
				if (step >= 0) return { view, step };
			}
			return null;
		}
		case 'approve_step': {
			const view = runs.find((r) => r.run.id === a.id);
			if (view) {
				const step = a.step as number;
				view.run.steps[step].progress.approval = { at: Date.now(), partial: false };
				view.steps[step] = { ...view.steps[step], state: 'done', needs_you: false };
				view.steps[step + 1] = { state: 'running', needs_you: false, job: null };
				view.status = 'running';
			}
			return null;
		}
		case 'cancel_run': {
			const view = runs.find((r) => r.run.id === a.id);
			if (view) {
				view.run.cancelled = true;
				view.status = 'stopped';
				view.steps = view.steps.map((s) =>
					s.state === 'waiting' ? { ...s, state: 'cancelled' } : s
				);
			}
			return null;
		}
		case 'delete_run':
			runs = runs.filter((r) => r.run.id !== a.id);
			return null;
		case 'start_run': {
			const start = a.start as StartRun;
			const view: RunView = {
				run: {
					id: `00000000-0000-0000-0000-0000000000r${runs.length + 2}`,
					name: start.name,
					workflow_id: start.workflow.id,
					workflow_name: start.workflow.name,
					version: start.workflow.version,
					created_at: Date.now(),
					sources: start.sources,
					steps: start.workflow.steps.map((s) => frozen(s.pipeline, s.input, s.review)),
					project: start.project,
					collection: start.collection,
					cancelled: false
				},
				status: 'running',
				steps: start.workflow.steps.map((s, i) => ({
					state: i === 0 || s.input.kind === 'sources' ? 'running' : 'waiting',
					needs_you: false,
					job: null
				}))
			};
			runs = [view, ...runs];
			return view;
		}
		default:
			return undefined;
	}
}
