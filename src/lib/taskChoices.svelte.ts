// Display helpers around Rust's `TaskChoices` (#498): maps offered model IDs returned by
// `task_choices` onto catalogue entries for `ModelPicker`, keeping a currently chosen replaced
// or retired model visible in its dropdown. Model selection, defaults and request resolution
// live exclusively in Rust (`kalamu_catalog::choice` and `kalamu_engine::starts`).

import type { Catalog } from './bindings/Catalog.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { SetupChoice } from './bindings/SetupChoice.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import { findModel } from './newJobModels.js';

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
		merge_defaults: {}
	};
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
