// Display and capability helpers for chosen models and set-ups in the interface.
// Model selection, provider defaults, offered lists, kept-here filtering and request building
// live in Rust (`kalamu_catalog::choice` and `kalamu_engine::starts`, #498).

import type { Catalog } from './bindings/Catalog.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { SetupChoice } from './bindings/SetupChoice.js';
import type { Task } from './bindings/Task.js';
import type { TaskRules } from './bindings/TaskRules.js';
import { SCREENING_PRESET } from './screening.js';
import { YOUTUBE_LINK } from './youtube.js';

/** One model set-up as edited in the New job form; its shape is Rust's `SetupChoice`. */
export type Draft = SetupChoice;

/** Any image format: the engine converts an image into one the model reads. */
export const IMAGES = 'image/*';
/** Any audio format: the engine converts a recording into one the model reads. */
export const AUDIOS = 'audio/*';
/** Any video file format (not a YouTube link): sent whole to a model that reads video. */
export const VIDEOS = 'video/*';

/** What every chosen model must read: one format, several, or nothing beyond the task. */
export type Needs = string | string[] | undefined;

/** Whether a model reads every format in `input`: a listed format, or any image/audio/video for
 * `IMAGES`, `AUDIOS` and `VIDEOS` (excluding YouTube links from `VIDEOS`). */
export function readsInput(model: ModelInfo | undefined, input: Needs): boolean {
	if (!input) return true;
	const needs = typeof input === 'string' ? [input] : input;
	return needs.every((need) => {
		if (need === IMAGES) return model?.inputs.some((i) => i.startsWith('image/')) ?? false;
		if (need === AUDIOS) return model?.inputs.some((i) => i.startsWith('audio/')) ?? false;
		if (need === VIDEOS)
			return model?.inputs.some((i) => i.startsWith('video/') && i !== YOUTUBE_LINK) ?? false;
		return model?.inputs.includes(need) ?? false;
	});
}

/** A model replaced by a newer one or retired, as New job shows it, with the model offered in
 * its place. */
export interface Replaced {
	model: ModelInfo;
	retired: boolean;
	replacement: ModelInfo | undefined;
}

/** How a model was replaced; nothing for a model still offered or one the rules do not list. */
export function replacedModel(
	catalog: Catalog,
	refs: TaskRules['models'],
	model: ModelInfo | undefined
): Replaced | undefined {
	const ref = model && refs.find((r) => r.provider === model.provider && r.model === model.id);
	if (!model || !ref || (ref.replaced_by === undefined && ref.retired !== true)) return undefined;
	const replacement = catalog.models.find(
		(m) => m.provider === model.provider && m.id === ref.replaced_by
	);
	return { model, retired: ref.retired === true, replacement };
}

/** The catalogue's entry for a model, by its id or by an id the catalogue once gave it. */
export function findModel(catalog: Catalog, provider: string, id: string): ModelInfo | undefined {
	const of = (mid: string) => catalog.models.find((m) => m.provider === provider && m.id === mid);
	const alias = catalog.aliases?.find((a) => a.provider === provider && a.id === id);
	return of(id) ?? (alias ? of(alias.model) : undefined);
}

/** The id the catalogue writes now for `id`, resolving any alias. */
export function canonicalId(catalog: Catalog, provider: string, id: string): string {
	return findModel(catalog, provider, id)?.id ?? id;
}

export function modelInfo(catalog: Catalog, d: Draft): ModelInfo | undefined {
	return findModel(catalog, d.provider, d.model);
}

/** The draft's merge model, for the catalogue's name. */
export function mergeInfo(catalog: Catalog, d: Draft): ModelInfo | undefined {
	return findModel(catalog, d.mergeProvider, d.mergeModel);
}

/** Whether a transcription model takes a list of names and words to spell (Whisper). */
export function takesVocabulary(model: ModelInfo | undefined, task: Task): boolean {
	return task === 'audio_transcription' && model?.vocabulary === true;
}

/** Whether a transcription model can write the speech in English instead (Whisper but Turbo). */
export function translates(model: ModelInfo | undefined, task: Task): boolean {
	return task === 'audio_transcription' && model?.translates === true;
}

/**
 * Deduplicates names and words typed in the vocabulary box (one per line, without blank lines
 * or case-insensitive repeats); used when appending project dictionary names into the textarea.
 */
export function vocabularyOf(text: string): string {
	const seen = new Set<string>();
	return text
		.split(/[\n,;]/)
		.map((t) => t.trim())
		.filter((t) => t && !seen.has(t.toLowerCase()) && seen.add(t.toLowerCase()))
		.join('\n');
}

/**
 * The names a project's dictionary holds, most found first, to spell in a transcription: as
 * many as Whisper keeps in its prompt.
 */
export function dictionaryNames(rows: { label: string; documents: number }[], max = 60): string[] {
	return [...rows]
		.sort((a, b) => b.documents - a.documents)
		.map((r) => r.label.trim())
		.filter((label, i, all) => label && all.indexOf(label) === i)
		.slice(0, max);
}

/** Whisper cannot tell speakers apart; a missing flag means the model can. */
export function labelsSpeakers(model: ModelInfo | undefined): boolean {
	return model?.speakers !== false;
}

/** Whether a transcription model says when each passage is spoken; a missing flag means it
 * does. GPT Transcribe answers in plain text. */
export function givesTimestamps(model: ModelInfo | undefined): boolean {
	return model?.timestamps !== false;
}

/** Dedicated OCR and speech models take no prompt; a missing flag means they do. */
export function acceptsPrompt(model: ModelInfo | undefined): boolean {
	return model?.accepts_prompt !== false;
}

/** Whether a model accepts page images (for *with the page* text correction, #262). */
export function readsImages(model: ModelInfo | undefined): boolean {
	return model?.inputs.some((i) => i.startsWith('image/')) ?? false;
}

/** Whether a set-up follows the prompt that asks for the researcher's question: an analysis on
 * *Does it speak of my question?*, with a model that takes a prompt. */
export function asksQuestion(catalog: Catalog, task: Task, d: Draft): boolean {
	return (
		task === 'analysis' && d.presetId === SCREENING_PRESET && acceptsPrompt(modelInfo(catalog, d))
	);
}

/** The reasoning level the engine suggests for a draft's model and the task; none for a model
 * that does not reason. */
export function suggestedReasoning(rule: TaskRules, d: Draft): string | undefined {
	return rule.models.find((r) => r.provider === d.provider && r.model === d.model)
		?.suggested_reasoning;
}

/** The offline model a job of a task was last started with, and the languages chosen for it
 * when it cannot detect them (Tesseract), so New job starts from them again (#379). */
export interface LastOffline {
	provider: string;
	model: string;
	languages: string[];
}

/** A `LastOffline` as kept on this computer, if it reads as one. */
export function readLastOffline(v: unknown): LastOffline | null {
	const s = v as Partial<LastOffline> | null;
	return typeof s?.provider === 'string' && typeof s.model === 'string'
		? {
				provider: s.provider,
				model: s.model,
				languages: Array.isArray(s.languages)
					? s.languages.filter((l): l is string => typeof l === 'string')
					: []
			}
		: null;
}

/**
 * What New job keeps of a job started: its first set-up when it runs on this computer, with the
 * languages chosen for a model that cannot detect them; `null` for a cloud one, so the next job
 * starts from the recommended model again.
 */
export function lastOfflineOf(
	catalog: Catalog,
	d: Draft | undefined,
	languages: string[]
): LastOffline | null {
	if (!d?.model || !catalog.providers.some((p) => p.id === d.provider && p.local)) return null;
	const model = modelInfo(catalog, d);
	const needs = model?.takes_language !== false && model?.detects_language === false;
	return { provider: d.provider, model: d.model, languages: needs ? [...languages] : [] };
}
