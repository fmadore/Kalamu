// New job's prompt step: which set-ups take a prompt, the one they share, how the choices are
// shown, and what an analysis's or a table of contents' prompt fills in. Pure, so it is tested
// without the form; `PromptStep.svelte` draws it.

import type { Catalog } from './bindings/Catalog.js';
import type { Preset } from './bindings/Preset.js';
import type { Task } from './bindings/Task.js';
import { localiseFields } from './i18n/index.js';
import { acceptsPrompt, type Draft, modelInfo } from './newJobModels.js';

/** Up to this many prompts are shown as cards, each with its description; more as a list. An
 * analysis ships nine, the task where the choice matters most, so one or two of the
 * researcher's own keep the cards. */
export const CARDS_AT_MOST = 10;

/** Whether a task's prompts are shown as cards rather than a list. */
export function shownAsCards(presets: Preset[]): boolean {
	return presets.length <= CARDS_AT_MOST;
}

/** The places of the set-ups whose model takes a prompt. */
export function promptTakers(catalog: Catalog, drafts: Draft[]): number[] {
	return drafts.flatMap((d, i) => (acceptsPrompt(modelInfo(catalog, d)) ? [i] : []));
}

/**
 * The prompt shared by every set-up whose model takes one: `null` when none takes a prompt,
 * `undefined` when they differ.
 */
export function sharedPrompt(catalog: Catalog, drafts: Draft[]): string | null | undefined {
	const ids = new Set(promptTakers(catalog, drafts).map((i) => drafts[i].presetId));
	if (ids.size === 0) return null;
	return ids.size === 1 ? [...ids][0] : undefined;
}

/** Gives every set-up the prompt, those whose model takes none too: nothing is sent for them
 * (`toRequest`), and a model chosen for them later starts on it. */
export function chooseForAll(drafts: Draft[], presetId: string): void {
	for (const d of drafts) d.presetId = presetId;
}

/** Which of the task's words names the prompt: the analysis made, the kind of document, or the
 * prompt itself. */
export function promptWord(task: Task): 'analysis' | 'contents' | 'prompt' {
	return task === 'analysis' ? 'analysis' : task === 'contents' ? 'contents' : 'prompt';
}

/**
 * What an analysis's or a table of contents' prompt fills in, in the interface's language: an
 * analysis's fields, or an entry's title, pages and fields.
 * Nothing for the other tasks.
 */
export function fieldsFilled(
	task: Task,
	preset: Preset | undefined,
	words: { title: string; pages: string }
): string[] {
	if (task !== 'analysis' && task !== 'contents') return [];
	const schema = localiseFields(preset?.id, preset?.schema);
	const fields = (schema?.fields ?? []).map((f) => f.label);
	if (fields.length === 0) return [];
	return task === 'contents' ? [words.title, words.pages, ...fields] : fields;
}
