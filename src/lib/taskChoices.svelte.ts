// Display helpers around Rust's `TaskChoices` (#498): maps offered model IDs returned by
// `task_choices` onto catalogue entries for `ModelPicker`, keeping a currently chosen replaced
// or retired model visible in its dropdown. Model selection, defaults, request resolution and
// whether a model can run now live exclusively in Rust (`kalamu_catalog::choice` and
// `kalamu_engine::starts`): a form reads the answer here, and asks again when this computer
// changes (`onReadinessChange`).

import { untrack } from 'svelte';
import type { CannotRun } from './bindings/CannotRun.js';

import type { Catalog } from './bindings/Catalog.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { SetupChoice } from './bindings/SetupChoice.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import type { ResolvedSetups } from './bindings/ResolvedSetups.js';
import { findModel } from './newJobModels.js';
import { app } from './state.svelte.js';

/** Blank set-up placeholder while `task_choices` has not yet replied. */
export function emptyDraft(presetId: string | null = null): SetupChoice {
	return {
		provider: '',
		model: '',
		presetId,
		label: '',
		diarize: true,
		timestamps: true,
		vocabulary: '',
		translate: false,
		reasoning: null,
		mergeProvider: '',
		mergeModel: ''
	};
}

/** Empty choices placeholder while `task_choices` has not yet replied. */
export function emptyChoices(presetId: string | null = null): TaskChoices {
	return {
		needs: [],
		providers: [],
		offered: {},
		offered_count: 0,
		provider_defaults: {},
		first_choice: emptyDraft(presetId),
		first_choice_fresh: false,
		used_last_offline: false,
		merge_providers: [],
		merge_offered: {},
		merge_defaults: {},
		cannot_run: {}
	};
}

/** Nothing resolved yet: no set-up, so nothing ready. */
export function emptyResolved(): ResolvedSetups {
	return {
		setups: [],
		requests: [],
		offered_formats: [],
		unplaced: [],
		paged: [],
		ready: false,
		blockers: []
	};
}

/** Why a model `choices` offers (a table of contents' combining model too) cannot run now, as
 * Rust said; `null` for one that can, and for a model `choices` does not list. */
export function whyNot(choices: TaskChoices, provider: string, model: string): CannotRun | null {
	return choices.cannot_run[provider]?.[model] ?? null;
}

/** Whether `choices` offers the model and it can run now: false until Rust has answered. */
export function runsNow(choices: TaskChoices, provider: string, model: string): boolean {
	return (
		(choices.offered[provider] ?? []).includes(model) && whyNot(choices, provider, model) === null
	);
}

/** Whether an offered model is an offline one still to download, which its name then says. */
export function toDownload(choices: TaskChoices, provider: string, model: string): boolean {
	return whyNot(choices, provider, model) === 'not_downloaded';
}

/**
 * Calls `ask` again whenever what this computer can run may have changed: a key saved or
 * removed, an offline model downloaded or removed, the list of models replaced. The app reads
 * the three again on the shell's events (`state-changed`, `offline-download`, a job's
 * progress), so a form that asks Rust for its choices here never keeps a stale answer. Not
 * called for the first reading: the form asks that itself. For a component's set-up.
 */
export function onReadinessChange(ask: () => void): void {
	let first = true;
	$effect(() => {
		void [app.keys, app.offline, app.catalog];
		if (first) {
			first = false;
			return;
		}
		untrack(ask);
	});
}

/** Offered models of `provider` from `choices`, resolved to catalogue metadata. */
export function offeredModels(
	catalog: Catalog,
	choices: TaskChoices,
	provider: string
): ModelInfo[] {
	const ids = choices.offered[provider] ?? [];
	const out: ModelInfo[] = [];
	for (const id of ids) {
		const found = findModel(catalog, provider, id);
		if (found) out.push(found);
	}
	return out;
}

/** Every model offered, whatever its provider. */
export function everyOffered(catalog: Catalog, choices: TaskChoices): ModelInfo[] {
	return choices.providers.flatMap((provider) => offeredModels(catalog, choices, provider));
}

/** Models to show in a set-up's picker: those offered for its provider, plus its currently
 * chosen model prepended if it was replaced or retired (e.g. from a saved pipeline). */
export function pickerModelsOf(
	catalog: Catalog,
	choices: TaskChoices,
	d: SetupChoice
): ModelInfo[] {
	const offered = offeredModels(catalog, choices, d.provider);
	const chosen = findModel(catalog, d.provider, d.model);
	if (chosen && !offered.some((m) => m.id === chosen.id)) return [chosen, ...offered];
	return offered;
}

/** Offered table-of-contents merge models of `provider` from `choices`. */
export function mergeModelsOf(
	catalog: Catalog,
	choices: TaskChoices,
	provider: string
): ModelInfo[] {
	const ids = choices.merge_offered[provider] ?? [];
	const out: ModelInfo[] = [];
	for (const id of ids) {
		const found = findModel(catalog, provider, id);
		if (found) out.push(found);
	}
	return out;
}

/** Merge models to show in a set-up's picker: those offered, plus its currently chosen merge
 * model if it was replaced or retired. */
export function mergePickerModelsOf(
	catalog: Catalog,
	choices: TaskChoices,
	d: SetupChoice
): ModelInfo[] {
	const offered = mergeModelsOf(catalog, choices, d.mergeProvider);
	const chosen = findModel(catalog, d.mergeProvider, d.mergeModel);
	if (chosen && !offered.some((m) => m.id === chosen.id)) return [chosen, ...offered];
	return offered;
}

/** Default model ID for `provider` from `choices`, or `''` if none. */
export function defaultForProvider(choices: TaskChoices, provider: string): string {
	return choices.provider_defaults[provider] ?? choices.offered[provider]?.[0] ?? '';
}

/** Default table-of-contents merge model ID for `provider` from `choices`, or `''` if none. */
export function mergeDefaultForProvider(choices: TaskChoices, provider: string): string {
	return choices.merge_defaults[provider] ?? choices.merge_offered[provider]?.[0] ?? '';
}
