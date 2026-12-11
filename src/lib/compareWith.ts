// Compare with another model, from finished work (#361), as the dialog asks it: the request the
// engine reads, the documents it reads, and what the researcher is told before anything is
// sent. The engine makes and prices the comparison (`compare_job`, `compare_estimate`); this only
// reads what it answers into sentences.

import type { Catalog } from './bindings/Catalog.js';
import type { CompareEstimate } from './bindings/CompareEstimate.js';
import type { CompareRequest } from './bindings/CompareRequest.js';
import type { Job } from './bindings/Job.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { ReviewedSource } from './bindings/ReviewedSource.js';
import type { SelectionComparison } from './bindings/SelectionComparison.js';
import { modelNameOf } from './catalogText.js';
import { formatUsd, listNames, type Messages } from './i18n/index.js';
import { canonicalId } from './newJobModels.js';

/** Whether a job can be compared with another model: it is not running and has read something.
 * The job's page offers it then (a sample's in its banner), and so does the job's menu. */
export function offersComparison(job: JobSummary): boolean {
	return job.status !== 'running' && job.pieces_finished > 0;
}

/** Which of the job's documents are compared: those with a reference, or every one. */
export type Scope = 'reviewed' | 'all';

/** What the dialog chose: the new model, and its prompt and thinking (`null`: as before, and
 * the level the engine suggests). */
export interface CompareChoice {
	provider: string;
	model: string;
	presetId: string | null;
	reasoning: string | null;
}

/** The documents corrected or reviewed first, when there are any. */
export function defaultScope(reviewed: ReviewedSource[]): Scope {
	return reviewed.length > 0 ? 'reviewed' : 'all';
}

/** The prompt the earlier job asked with: its first set-up's that took one. */
export function earlierPreset(job: Job): string | null {
	return job.setups.find((s) => s.prompt.preset_id)?.prompt.preset_id ?? null;
}

/** The job's documents compared: those `fixed` (a project's selection), those of the scope, or
 * every one (`undefined`, which the engine reads as all of them). */
export function chosenSources(
	scope: Scope,
	reviewed: ReviewedSource[],
	fixed?: string[]
): string[] | undefined {
	if (fixed) return fixed;
	return scope === 'reviewed' && reviewed.length > 0 ? reviewed.map((r) => r.source_id) : undefined;
}

/**
 * What the engine is asked: the new model, its prompt only when another was chosen (and the
 * model takes one), its options only when a thinking level was chosen, the earlier first
 * set-up's otherwise kept; the documents chosen.
 */
export function compareRequest(
	job: Job,
	choice: CompareChoice,
	sources: string[] | undefined,
	name: string,
	takesPrompt: boolean
): CompareRequest {
	const preset =
		takesPrompt && choice.presetId && choice.presetId !== earlierPreset(job)
			? choice.presetId
			: undefined;
	const first = job.setups[0]?.options;
	return {
		job: job.id,
		provider: choice.provider,
		model: choice.model,
		...(preset ? { preset_id: preset } : {}),
		...(choice.reasoning !== null && first
			? { options: { ...first, reasoning: choice.reasoning } }
			: {}),
		...(sources ? { sources } : {}),
		name
	};
}

/** Whether the choice is an earlier set-up's model with nothing else changed: the engine would
 * refuse it as the same set-up unless its earlier thinking differs, so the dialog says how to
 * ask it otherwise. */
export function sameAsBefore(job: Job, choice: CompareChoice, catalog: Catalog): boolean {
	const model = canonicalId(catalog, choice.provider, choice.model);
	const unchanged =
		choice.reasoning === null && (!choice.presetId || choice.presetId === earlierPreset(job));
	return (
		unchanged &&
		job.setups.some(
			(s) => s.provider === choice.provider && canonicalId(catalog, s.provider, s.model) === model
		)
	);
}

/** Pages, or parts of a recording, counted. */
export function amountOf(n: number, audio: boolean, m: Messages): string {
	return audio ? m.jobs.compare.parts(n) : m.jobs.compare.pages(n);
}

/** What a set-up scored against the corrections is told about the documents chosen: what it is
 * scored against, or that nothing is. Nothing for tasks that are not scored. */
export function referenceNote(
	reviewed: ReviewedSource[],
	sources: string[] | undefined,
	audio: boolean,
	m: Messages
): string {
	const counted = reviewed.filter((r) => !sources || sources.includes(r.source_id));
	const pages = counted.reduce((n, r) => n + r.pages, 0);
	if (pages === 0) return m.jobs.compare.noReference;
	return m.jobs.compare.scoredOn(
		pages,
		amountOf(pages, audio, m),
		m.jobs.compare.documents(counted.length)
	);
}

/**
 * What the comparison costs, in sentences: the new model's price alone, the earlier models'
 * results at no cost, a model no longer served, and the earlier pages the cache no longer holds.
 */
export function costNotes(
	job: Job,
	choice: CompareChoice,
	estimate: CompareEstimate,
	catalog: Catalog,
	m: Messages
): string[] {
	const t = m.jobs.compare;
	const audio = job.task === 'audio_transcription';
	const model = modelNameOf(catalog, choice.provider, choice.model);
	const usd =
		job.settings.pace === 'economy'
			? (estimate.estimate.total_economy_usd ?? estimate.estimate.total_usd)
			: estimate.estimate.total_usd;
	const earlier = [...new Set(job.setups.map((s) => modelNameOf(catalog, s.provider, s.model)))];
	// Nothing to pay on this computer, as the engine decides it and New job says it (#412).
	const here =
		estimate.estimate.rows.length > 0 && estimate.estimate.rows.every((r) => r.nothing_to_pay);
	const notes = [
		here ? t.costHere(model) : usd !== null ? t.cost(formatUsd(usd), model) : t.costUnknown(model),
		t.free(listNames(earlier))
	];
	if (estimate.retired.length > 0) {
		notes.push(t.retired(listNames(estimate.retired), estimate.retired.length));
	}
	const again = estimate.read_again_pieces;
	if (again > 0) {
		const amount = amountOf(again, audio, m);
		notes.push(
			estimate.retired.length > 0 ? t.readAgainRetired(again, amount) : t.readAgain(again, amount)
		);
	}
	return notes;
}

/** Why a project's selection cannot be compared at once; `null` when it can. */
export function selectionWhyNot(found: SelectionComparison, m: Messages): string | null {
	const why = m.jobs.compare.whyNot;
	switch (found.kind) {
		case 'one_job':
			return null;
		case 'several_jobs':
			return why.several_jobs;
		case 'undecided':
			return why.undecided(listNames(found.titles), found.titles.length);
		case 'no_text':
			return why.no_text(listNames(found.titles));
	}
}
