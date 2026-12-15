// Editing a workflow in the form: which inputs a step may read, and steps added, moved and
// removed with what they read kept pointing at the same steps. Whether a workflow can run is
// the engine's to say (`check_steps`, again when a run starts); this only offers what fits.

import type { Catalog } from './bindings/Catalog.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { InputKind } from './bindings/InputKind.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { Preset } from './bindings/Preset.js';
import type { RunStatus } from './bindings/RunStatus.js';
import type { StepInput } from './bindings/StepInput.js';
import type { StepState } from './bindings/StepState.js';
import type { Task } from './bindings/Task.js';
import type { Workflow } from './bindings/Workflow.js';
import type { WorkflowStep } from './bindings/WorkflowStep.js';
import { type Rules, rulesFor } from './newJob.js';
import {
	findModel,
	IMAGES,
	newDraft,
	readsImages,
	toRequest,
	type Usable
} from './newJobModels.js';

export const SOURCES: StepInput = { kind: 'sources' };

export function blankWorkflow(): Workflow {
	return { id: '', name: '', version: 0, steps: [], updated_at: 0 };
}

/**
 * A saved pipeline as a step. One that can read text, added after a step that yields it (an
 * analysis after an extraction, a correction after a transcription), reads the latest such
 * step; any other reads the files.
 */
export function stepFrom(pipeline: Pipeline, steps: WorkflowStep[], rules: Rules): WorkflowStep {
	const step: WorkflowStep = { pipeline: { ...pipeline }, input: SOURCES, review: false };
	const readable = textInputs([...steps, step], steps.length, rules);
	return { ...step, input: readable[readable.length - 1] ?? SOURCES };
}

/** The earlier steps whose text step `index` can read. */
export function textInputs(steps: WorkflowStep[], index: number, rules: Rules): StepInput[] {
	const step = steps[index];
	if (!step || !rulesFor(rules, step.pipeline.task).sources.includes('text')) return [];
	return steps
		.slice(0, index)
		.flatMap((s, i) =>
			rulesFor(rules, s.pipeline.task).yields_text ? [{ kind: 'step', step: i } as StepInput] : []
		);
}

/** Every input step `index` can read: the files, then the earlier steps' text. */
export function inputChoices(steps: WorkflowStep[], index: number, rules: Rules): StepInput[] {
	return [SOURCES, ...textInputs(steps, index, rules)];
}

export function sameInput(a: StepInput, b: StepInput): boolean {
	return a.kind === b.kind && (a.kind === 'sources' || (b.kind === 'step' && a.step === b.step));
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

/** Whether a later step reads step `index`, so a review after it holds something. */
export function isRead(steps: WorkflowStep[], index: number): boolean {
	return steps.some((s) => s.input.kind === 'step' && s.input.step === index);
}

/**
 * The steps with one moved from `from` to `to`. What each step reads follows the step it read;
 * a step that would now read one after it reads the files instead.
 */
export function moveStep(steps: WorkflowStep[], from: number, to: number): WorkflowStep[] {
	if (from === to || to < 0 || to >= steps.length) return steps;
	const order = steps.map((_, i) => i);
	const [moved] = order.splice(from, 1);
	order.splice(to, 0, moved);
	const at = new Map(order.map((old, i) => [old, i]));
	return order.map((old, i) => remap(steps[old], (read) => at.get(read), i));
}

/** The steps without step `index`; a step that read it reads the files instead. */
export function removeStep(steps: WorkflowStep[], index: number): WorkflowStep[] {
	return steps
		.filter((_, i) => i !== index)
		.map((s, i) =>
			remap(s, (read) => (read === index ? undefined : read - Number(read > index)), i)
		);
}

function remap(
	step: WorkflowStep,
	to: (read: number) => number | undefined,
	position: number
): WorkflowStep {
	if (step.input.kind === 'sources') return step;
	const read = to(step.input.step);
	const input: StepInput =
		read === undefined || read >= position ? SOURCES : { kind: 'step', step: read };
	return { ...step, input };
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

/**
 * Ready-made workflows for colleagues new to them: read, check, then analyse. The translating
 * one leaves the language to translate into for the researcher to choose: it cannot be saved,
 * so cannot run, until they have (`check_languages`).
 */
export type Example = 'letters' | 'interviews' | 'library' | 'translated' | 'ocr_keep_layout';

export interface ExampleStep {
	task: Task;
	preset: string;
	/** Preferred provider for the step when available in the catalogue (e.g. Tesseract for word boxes). */
	provider?: string;
	/** Whether to send each page's image alongside the OCR text (#262). */
	withPage?: boolean;
	/** Extra formats to add on top of the researcher's usual ones for this task. */
	extraFormats?: ExportFormat[];
}

export const EXAMPLES: Record<Example, ExampleStep[]> = {
	letters: [
		{ task: 'text_extraction', preset: 'text_extraction.printed' },
		{ task: 'analysis', preset: 'analysis.entities' }
	],
	interviews: [
		{ task: 'audio_transcription', preset: 'audio_transcription.interview' },
		{ task: 'analysis', preset: 'analysis.summary_research' }
	],
	library: [
		{ task: 'text_correction', preset: 'text_correction.general' },
		{ task: 'analysis', preset: 'analysis.summary_research' }
	],
	translated: [
		{ task: 'text_extraction', preset: 'text_extraction.printed' },
		{ task: 'translation', preset: 'translation.research' },
		{ task: 'analysis', preset: 'analysis.summary_research' }
	],
	ocr_keep_layout: [
		{ task: 'text_extraction', preset: 'text_extraction.printed', provider: 'tesseract' },
		{
			task: 'text_correction',
			preset: 'text_correction.keep_layout',
			withPage: true,
			extraFormats: ['alto', 'page_xml', 'searchable_pdf']
		}
	]
};

/**
 * A prompt as a step's pipeline, on the model New job would offer for it (the recommended one
 * the researcher has a key for), reading the languages itself, in the researcher's usual
 * formats, its results beside the sources.
 */
export function presetPipeline(
	task: Task,
	presetId: string,
	name: string,
	catalog: Catalog,
	rules: Rules,
	canUse: Usable,
	formatsFor: (task: Task) => ExportFormat[],
	needs?: string[]
): Pipeline {
	const r = toRequest(
		catalog,
		task,
		newDraft(catalog, rulesFor(rules, task), presetId, canUse, [], needs)
	);
	return {
		id: '',
		name,
		task,
		setups: [
			{
				provider: r.provider,
				model: r.model,
				preset_id: r.preset_id,
				label: null,
				options: r.options
			}
		],
		settings: {
			languages: { mode: 'auto' },
			sample_pages: null,
			line_breaks: rulesFor(rules, task).line_breaks ? 'running_text' : null,
			pace: 'fast'
		},
		formats: formatsFor(task),
		destination: { kind: 'beside_sources' },
		updated_at: 0
	};
}

/**
 * The step with another prompt. A step still named after its prompt takes the new prompt's
 * name; one the researcher renamed keeps theirs. Only a step of one set-up has a prompt to
 * change: a comparison's prompts are its own.
 */
export function withPreset(step: WorkflowStep, preset: Preset, previous?: Preset): WorkflowStep {
	if (step.pipeline.setups.length !== 1) return step;
	const named = !step.pipeline.name.trim() || step.pipeline.name === previous?.name;
	return {
		...step,
		pipeline: {
			...step.pipeline,
			name: named ? preset.name : step.pipeline.name,
			setups: [{ ...step.pipeline.setups[0], preset_id: preset.id }]
		}
	};
}

/**
 * An example as a workflow to edit and save: each step on the model New job would offer, the
 * first checked before the second reads it.
 */
export function exampleWorkflow(
	kind: Example,
	words: { name: string; steps: string[] },
	catalog: Catalog,
	rules: Rules,
	canUse: Usable,
	formatsFor: (task: Task) => ExportFormat[],
	defaultLanguage?: string
): Workflow {
	const steps = EXAMPLES[kind].map(
		({ task, preset, provider, withPage, extraFormats }, i): WorkflowStep => {
			// When the step wants page images (*with the page*), prefer an image-capable model;
			// if none can run, fall back to any model for the task without forcing `with_page`.
			let p = presetPipeline(
				task,
				preset,
				words.steps[i] ?? preset,
				catalog,
				rules,
				canUse,
				formatsFor,
				withPage ? [IMAGES] : undefined
			);
			if (withPage && (!p.setups[0]?.model || !canUse(p.setups[0].provider, p.setups[0].model))) {
				const fallback = presetPipeline(
					task,
					preset,
					words.steps[i] ?? preset,
					catalog,
					rules,
					canUse,
					formatsFor
				);
				if (
					fallback.setups[0]?.model &&
					canUse(fallback.setups[0].provider, fallback.setups[0].model)
				) {
					p = fallback;
				}
			}
			if (provider) {
				const chosen = catalog.models.find(
					(m) =>
						m.provider === provider &&
						rulesFor(rules, task).models.some((r) => r.provider === provider && r.model === m.id)
				);
				if (chosen) {
					p.setups = p.setups.map((s) => ({
						...s,
						provider: chosen.provider,
						model: chosen.id,
						preset_id: chosen.accepts_prompt === false ? null : s.preset_id
					}));
					if (chosen.detects_language === false && defaultLanguage) {
						p.settings = {
							...p.settings,
							languages: { mode: 'explicit', languages: [defaultLanguage] }
						};
					}
				}
			}
			if (withPage) {
				p.setups = p.setups.map((s) => {
					const model = findModel(catalog, s.provider, s.model);
					return readsImages(model) ? { ...s, options: { ...s.options, with_page: true } } : s;
				});
			}
			if (extraFormats?.length) {
				p.formats = [...new Set([...p.formats, ...extraFormats])];
			}
			return {
				pipeline: p,
				input: i === 0 ? SOURCES : { kind: 'step', step: i - 1 },
				review: i === 0
			};
		}
	);
	return { ...blankWorkflow(), name: words.name, steps };
}
