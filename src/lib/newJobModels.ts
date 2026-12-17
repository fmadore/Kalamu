// New job's model choice, kept out of the components so it can be tested on its own: which
// models a set-up is offered for a task and its files, which one it starts with, and what a
// set-up sends. Which models suit a task is the engine's to say (`TaskRules`).

import type { Catalog } from './bindings/Catalog.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { QuestionSet } from './bindings/QuestionSet.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { Task } from './bindings/Task.js';
import type { TaskRules } from './bindings/TaskRules.js';
import { SCREENING_PRESET } from './screening.js';

/** Any image format, as `inputOf` asks it: the engine converts an image into one the model reads. */
export const IMAGES = 'image/*';

/** What every chosen model must read, each of the inputs listed; anything the task takes when
 * absent. */
export type Needs = string[] | undefined;

/** Whether a model reads every input in `needs`: a format it lists, or any image for `IMAGES`. */
export function readsInput(model: ModelInfo | undefined, needs: Needs): boolean {
	return (needs ?? []).every((input) =>
		input === IMAGES
			? (model?.inputs.some((i) => i.startsWith('image/')) ?? false)
			: (model?.inputs.includes(input) ?? false)
	);
}

/** One model set-up as edited in the form. */
export interface Draft {
	provider: string;
	model: string;
	presetId: string | null;
	label: string;
	diarize: boolean;
	timestamps: boolean;
	/** Names and words to spell as written, one per line, for a model that takes them. */
	vocabulary: string;
	/** Write the speech in English, for a model that can. */
	translate: boolean;
	/** How much the model thinks; `null` for the level suggested for the task. */
	reasoning: string | null;
	/** For a table of contents, the model that combines the pages: any provider's. */
	mergeProvider: string;
	mergeModel: string;
	/** For records, each page read with the last entry of the page before (#54); the engine
	 * keeps it for records alone. */
	pageBefore?: boolean;
	/** For *Does it speak of my question?* (#51), the researcher's question, the same for every
	 * set-up that follows that prompt; sent only with it. */
	question?: string;
	/** For text correction, send each page's image alongside its OCR text (#262). */
	withPage?: boolean;
	/** For a quick decision, the questions asked of each file; sent only with it. */
	questions?: QuestionSet;
	/** For a quick decision, the name of the saved set they came from, for provenance. */
	questionSet?: string;
	/** For a quick decision, how finely pictures and pages are read; the model's usual when
	 * none. */
	resolution?: string;
}

/** The engine's entry for a model in a task's rules. */
const refOf = (refs: TaskRules['models'], m: ModelInfo) =>
	refs.find((r) => r.provider === m.provider && r.model === m.id);
const listed = (refs: TaskRules['models'], m: ModelInfo) => refOf(refs, m) !== undefined;
/** Listed and offered for new work: neither replaced by a newer model nor retired. */
const offered = (refs: TaskRules['models'], m: ModelInfo) => {
	const ref = refOf(refs, m);
	return ref !== undefined && ref.replaced_by === undefined && ref.retired !== true;
};
/** The app's choice for the task, and each provider's, as the engine reads the catalogue. */
const recommended = (rule: TaskRules, m: ModelInfo) => refOf(rule.models, m)?.recommended === true;
const providerChoice = (rule: TaskRules, m: ModelInfo) =>
	refOf(rule.models, m)?.provider_default === true;

/** Whether a model can do the task. */
export function doesTask(rule: TaskRules, model: ModelInfo): boolean {
	return listed(rule.models, model);
}

/** Models that can combine a table of contents' pages, for one provider. */
export function mergeModelsFor(catalog: Catalog, rule: TaskRules, provider: string): ModelInfo[] {
	return catalog.models.filter((m) => m.provider === provider && offered(rule.merge_models, m));
}

/** The models the merge picker lists: those offered, and the one the set-up names when that one
 * was replaced, so a pipeline that names it shows it as it is. */
export function mergePickerModels(catalog: Catalog, rule: TaskRules, d: Draft): ModelInfo[] {
	const models = mergeModelsFor(catalog, rule, d.mergeProvider);
	const chosen = mergeInfo(catalog, d);
	return chosen && !models.includes(chosen) && listed(rule.merge_models, chosen)
		? [...models, chosen]
		: models;
}

/** Providers with a model that can combine the pages. */
export function mergeProviders(catalog: Catalog, rule: TaskRules): string[] {
	return catalog.providers
		.map((p) => p.id)
		.filter((id) => mergeModelsFor(catalog, rule, id).length > 0);
}

/** The model offered to combine the pages when the user switches provider: its smallest
 * listed, the cheapest per output token. */
export function mergeDefault(catalog: Catalog, rule: TaskRules, provider: string): string {
	const models = mergeModelsFor(catalog, rule, provider);
	const price = (m: ModelInfo) => m.pricing.output_per_mtok ?? Number.POSITIVE_INFINITY;
	return [...models].sort((a, b) => price(a) - price(b))[0]?.id ?? '';
}

/** Models that can do a task and, when `input` is given, read it. */
export function modelsFor(
	catalog: Catalog,
	rule: TaskRules,
	provider: string,
	input?: Needs
): ModelInfo[] {
	return forTask(catalog, rule, input).filter((m) => m.provider === provider);
}

/** How many models are offered for the task and `input`: with one, New job shows the model a
 * quick decision is answered by rather than asking for it. */
export function offeredCount(catalog: Catalog, rule: TaskRules, input?: Needs): number {
	return forTask(catalog, rule, input).length;
}

/** Models offered for new work that can do a task and read `input`: a model replaced by a newer
 * one or retired is not offered, though a set-up that names it keeps it. */
function forTask(catalog: Catalog, rule: TaskRules, input?: Needs): ModelInfo[] {
	return catalog.models.filter((m) => offered(rule.models, m) && readsInput(m, input));
}

/** The models the picker lists for a set-up: those offered, and the one it names when that one
 * was replaced or retired, so a pipeline or comparison that names it shows it as it is. */
export function pickerModels(
	catalog: Catalog,
	rule: TaskRules,
	d: Draft,
	input?: Needs
): ModelInfo[] {
	const models = modelsFor(catalog, rule, d.provider, input);
	const chosen = modelInfo(catalog, d);
	return chosen && !models.includes(chosen) && doesTask(rule, chosen)
		? [...models, chosen]
		: models;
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
	const ref = model && refOf(refs, model);
	if (!model || !ref || (ref.replaced_by === undefined && ref.retired !== true)) return undefined;
	const replacement = catalog.models.find(
		(m) => m.provider === model.provider && m.id === ref.replaced_by
	);
	return { model, retired: ref.retired === true, replacement };
}

/** The catalogue's entry for a model, by its id or by an id the catalogue once gave it. */
export function findModel(catalog: Catalog, provider: string, id: string): ModelInfo | undefined {
	const of = (id: string) => catalog.models.find((m) => m.provider === provider && m.id === id);
	const alias = catalog.aliases?.find((a) => a.provider === provider && a.id === id);
	return of(id) ?? (alias ? of(alias.model) : undefined);
}

/** A model's id as the catalogue writes it now; an id it does not know, as it is. */
export function canonicalId(catalog: Catalog, provider: string, id: string): string {
	return findModel(catalog, provider, id)?.id ?? id;
}

export function modelInfo(catalog: Catalog, d: Draft): ModelInfo | undefined {
	return findModel(catalog, d.provider, d.model);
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
 * The names and words typed, one a line, without blank lines or repeats; the engine reads
 * commas and semicolons as separators too.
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

/** Whether a model can be chosen to run now: its key saved and, offline, it is downloaded. */
export type Usable = (provider: string, model: string) => boolean;

/**
 * The model chosen when the user switches to a provider: its default for the task in the
 * catalogue (Claude Sonnet, not the costlier Fable listed first), else its first model. With
 * `usable`, a model that can run comes first: for an offline engine, one already downloaded
 * rather than its default not yet on this computer (#379).
 */
export function providerDefault(
	catalog: Catalog,
	rule: TaskRules,
	provider: string,
	input?: Needs,
	usable: Usable = () => true
): string {
	const models = modelsFor(catalog, rule, provider, input);
	const ready = models.filter((m) => usable(m.provider, m.id));
	const pick = (list: ModelInfo[]) => list.find((m) => providerChoice(rule, m)) ?? list[0];
	return (pick(ready) ?? pick(models))?.id ?? '';
}

/**
 * A set-up for a usable model (its key saved and, offline, downloaded): the recommended one
 * first, then each provider's default, then any usable model, avoiding
 * models already in `used` so a second set-up compares against something different. With
 * `input`, only models that read it are considered.
 */
export function newDraft(
	catalog: Catalog,
	rule: TaskRules,
	presetId: string | null,
	canUse: Usable,
	used: string[] = [],
	input?: Needs
): Draft {
	const offered = forTask(catalog, rule, input);
	const usable = offered.filter((m) => canUse(m.provider, m.id));
	const fresh = usable.filter((m) => !used.includes(`${m.provider}/${m.id}`));
	const pick =
		fresh.find((m) => recommended(rule, m)) ??
		fresh.find((m) => providerChoice(rule, m)) ??
		fresh[0] ??
		usable.find((m) => recommended(rule, m)) ??
		usable[0] ??
		offered[0];
	const provider = pick?.provider ?? '';
	return {
		provider,
		model: pick?.id ?? '',
		presetId,
		label: '',
		diarize: true,
		timestamps: true,
		vocabulary: '',
		translate: false,
		reasoning: null,
		// The pages' provider combines them, with its cheapest model: one key is enough.
		mergeProvider: provider,
		mergeModel: mergeDefault(catalog, rule, provider)
	};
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

/**
 * `d` moved onto the offline model last started for the task, when that one is still offered
 * for these files and can run (downloaded); `d` as it is otherwise.
 */
export function onLastOffline(
	catalog: Catalog,
	rule: TaskRules,
	d: Draft,
	last: LastOffline | null,
	canUse: Usable,
	input?: Needs
): Draft {
	const model =
		last && modelsFor(catalog, rule, last.provider, input).find((m) => m.id === last.model);
	if (!model || !canUse(model.provider, model.id)) return d;
	return {
		...d,
		provider: model.provider,
		model: model.id,
		mergeProvider: model.provider,
		mergeModel: mergeDefault(catalog, rule, model.provider)
	};
}

/**
 * A set-up moved onto the catalogue it may choose from, when it names a provider the catalogue
 * does not list (a cloud model carried from a saved pipeline or the form last left, in New job
 * opened from a project kept on this computer, #282): another model, as `newDraft` picks it,
 * with the set-up's prompt and name kept; the pages' combining model likewise. `null` when the
 * set-up already stands within it.
 */
export function withinCatalog(
	catalog: Catalog,
	rule: TaskRules,
	d: Draft,
	canUse: Usable,
	used: string[] = [],
	input?: Needs
): Draft | null {
	// No provider at all is no engine chosen: nothing to move, and nothing to move it to.
	const listed = (provider: string) =>
		provider === '' || catalog.providers.some((p) => p.id === provider);
	if (listed(d.provider) && (!d.mergeModel || listed(d.mergeProvider))) return null;
	if (listed(d.provider)) {
		return { ...d, mergeProvider: d.provider, mergeModel: mergeDefault(catalog, rule, d.provider) };
	}
	const next = newDraft(catalog, rule, d.presetId, canUse, used, input);
	return {
		...next,
		label: d.label,
		vocabulary: d.vocabulary,
		...(d.question ? { question: d.question } : {})
	};
}

/** Whether a set-up follows the prompt that asks for the researcher's question: an analysis on
 * *Does it speak of my question?*, with a model that takes a prompt. */
export function asksQuestion(catalog: Catalog, task: Task, d: Draft): boolean {
	return (
		task === 'analysis' && d.presetId === SCREENING_PRESET && acceptsPrompt(modelInfo(catalog, d))
	);
}

export function toRequest(catalog: Catalog, task: Task, d: Draft): SetupRequest {
	const model = modelInfo(catalog, d);
	const vocabulary = takesVocabulary(model, task) ? vocabularyOf(d.vocabulary) : '';
	return {
		...(task === 'quick_decision' && d.questionSet?.trim()
			? { question_set: d.questionSet.trim() }
			: {}),
		provider: d.provider,
		model: d.model,
		preset_id: acceptsPrompt(modelInfo(catalog, d)) ? d.presetId : null,
		label: d.label.trim() || null,
		options: {
			temperature: null,
			diarize: task === 'audio_transcription' && d.diarize && labelsSpeakers(modelInfo(catalog, d)),
			timestamps:
				task === 'audio_transcription' && d.timestamps && givesTimestamps(modelInfo(catalog, d)),
			speakers: null,
			reasoning: d.reasoning ?? undefined,
			...(vocabulary ? { vocabulary } : {}),
			...(translates(model, task) && d.translate ? { translate: true } : {}),
			...(task === 'analysis' && d.pageBefore ? { page_before: true } : {}),
			...(task === 'text_correction' && d.withPage && readsImages(model)
				? { with_page: true }
				: {}),
			...(asksQuestion(catalog, task, d) && d.question?.trim()
				? { question: d.question.trim() }
				: {}),
			// A plain copy: the form's draft is reactive state, which cannot be cloned as it is.
			...(task === 'quick_decision' && d.questions
				? { questions: JSON.parse(JSON.stringify(d.questions)) as QuestionSet }
				: {}),
			...(task === 'quick_decision' && d.resolution ? { resolution: d.resolution } : {})
		},
		merge:
			task === 'contents' && d.mergeModel
				? { provider: d.mergeProvider, model: d.mergeModel }
				: undefined
	};
}

/** The draft's merge model, for the catalogue's name. */
export function mergeInfo(catalog: Catalog, d: Draft): ModelInfo | undefined {
	return findModel(catalog, d.mergeProvider, d.mergeModel);
}

/** The reasoning level the engine suggests for a draft's model and the task; none for a model
 * that does not reason. */
export function suggestedReasoning(rule: TaskRules, d: Draft): string | undefined {
	return rule.models.find((r) => r.provider === d.provider && r.model === d.model)
		?.suggested_reasoning;
}
