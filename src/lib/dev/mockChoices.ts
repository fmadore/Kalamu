// `?mock`: lightweight stand-in for Rust's `task_choices`, `resolve_setups`, `preset_pipeline`
// and `example_workflow` commands (`kalamu_catalog::choice` and `kalamu_engine::starts`), so
// browser-only `?mock` development and Playwright end-to-end tests work without Tauri.
// Never loaded in the desktop app or a production build.
//
// `task_choices` and `resolve_setups` are held to Rust's answers: `cargo test` writes them to
// `choiceAnswers.json` (`crates/catalog/src/choice/tests.rs`) and `mockChoices.test.ts` asks the
// same of this file, so a rule changed in Rust and not here fails the interface's tests. What a
// stand-in computer has (`readinessOf`: which keys, which downloads) is the sample data's own.

import type { AnalysisSchema } from '../bindings/AnalysisSchema.js';
import type { Blocker } from '../bindings/Blocker.js';
import type { CannotRun } from '../bindings/CannotRun.js';
import type { Catalog } from '../bindings/Catalog.js';
import type { EngineName } from '../bindings/EngineName.js';
import type { ExampleWorkflowAsk } from '../bindings/ExampleWorkflowAsk.js';
import type { ExportFormat } from '../bindings/ExportFormat.js';
import type { KeyStatus } from '../bindings/KeyStatus.js';
import type { ModelInfo } from '../bindings/ModelInfo.js';
import type { OfflineStatus } from '../bindings/OfflineStatus.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import type { PresetPipelineAsk } from '../bindings/PresetPipelineAsk.js';
import type { QuestionSet } from '../bindings/QuestionSet.js';
import type { ResolvedSetups } from '../bindings/ResolvedSetups.js';
import type { ResolvedSetupsAsk } from '../bindings/ResolvedSetupsAsk.js';
import type { Settings } from '../bindings/Settings.js';
import type { SetupBlocker } from '../bindings/SetupBlocker.js';
import type { SetupChoice } from '../bindings/SetupChoice.js';
import type { SetupRequest } from '../bindings/SetupRequest.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import type { Task } from '../bindings/Task.js';
import type { TaskChoices } from '../bindings/TaskChoices.js';
import type { TaskChoicesAsk } from '../bindings/TaskChoicesAsk.js';
import type { TaskRules } from '../bindings/TaskRules.js';
import type { Workflow } from '../bindings/Workflow.js';
import type { WorkflowExample } from '../bindings/WorkflowExample.js';
import type { WorkflowStep } from '../bindings/WorkflowStep.js';
import { staysHere } from '../catalogText.js';
import { LAYOUT_FORMATS, rulesFor, TIMED_FORMATS } from '../newJob.js';
import { allOf, engineOf, modelsOf } from '../offlineList.js';
import {
	acceptsPrompt,
	asksQuestion,
	AUDIOS,
	findModel,
	givesTimestamps,
	IMAGES,
	inputsFor,
	labelsSpeakers,
	readsImages,
	takesVocabulary,
	translates,
	VIDEOS,
	vocabularyOf
} from '../newJobModels.js';
import { columnsOf, isBibliography, REFERENCE_FORMATS } from '../records.js';
import { YOUTUBE_LINK } from '../youtube.js';

/** What a stand-in computer can run: why a model cannot, and whether a transcription waits for
 * the models that tell speakers apart. */
export interface MockReadiness {
	whyNot: (provider: string, model: string) => CannotRun | null;
	speakersMissing: (request: SetupRequest) => boolean;
}

export interface MockChoiceContext extends MockReadiness {
	catalog: () => Catalog;
	rules: () => TaskRules[];
	settings: () => Settings;
	/** A prompt's fields, which the engine reads and the catalogue does not. */
	schema?: (presetId: string) => AnalysisSchema | null | undefined;
}

/** Whether a prompt's fields quote the text they are read from. */
const quotes = (schema: AnalysisSchema | null | undefined) =>
	schema?.fields.some((f) => f.kind.type === 'cited') === true;

/** The sources whose pages can be chosen (`Engine::paged`): those read page by page, and for a
 * bibliography a text's own pages. */
function pagedOf(
	task: Task,
	sources: SourceFile[],
	schemas: (AnalysisSchema | null | undefined)[]
): number[] {
	const byPage = schemas.length > 0 && schemas.every((s) => columnsOf(s).length > 0);
	const bibliography = schemas.some(isBibliography);
	return sources.flatMap((s, at) => {
		const hasPages =
			s.kind === 'pdf' || s.kind === 'image'
				? task !== 'analysis' || byPage
				: s.kind === 'text' &&
					(bibliography ||
						task === 'text_correction' ||
						(task === 'translation' && !s.derived_from?.timed));
		return hasPages ? [at] : [];
	});
}

type Usable = (provider: string, model: string) => boolean;

/** The sample data's computer, read from its keys and downloads as the engine reads its
 * providers: a provider it does not have, a key not saved, an engine this copy lacks, a model
 * not downloaded. */
export function readinessOf(
	catalog: Catalog,
	keys: KeyStatus[],
	offline: OfflineStatus
): MockReadiness {
	const installed = new Set<string>(
		allOf(offline)
			.filter((m) => m.installed)
			.map((m) => m.id)
	);
	const carries = (name: EngineName) => engineOf(offline, name)?.available ?? false;
	const engines: Record<string, boolean> = {
		whisper: carries('whisper'),
		'cohere-transcribe': carries('cohere'),
		gigaam: carries('gigaam'),
		omnilingual: carries('omnilingual'),
		'local-ocr': carries('ocr'),
		'local-llm': carries('language')
	};
	const local = (provider: string) => catalog.providers.some((p) => p.id === provider && p.local);
	return {
		whyNot: (provider, model) => {
			const key = keys.find((k) => k.provider === provider);
			if (!key) return 'unavailable';
			if (!key.saved) return 'key_missing';
			if (!(provider in engines)) return null;
			if (!engines[provider]) return 'unavailable';
			return installed.has(model) ? null : 'not_downloaded';
		},
		speakersMissing: (request) =>
			local(request.provider) && !modelsOf(offline, 'diarisation').some((m) => m.installed)
	};
}

/** The catalogue with only the providers on this computer and their models, as
 * `Catalog::on_this_computer` keeps them for a project kept here. */
function onThisComputer(catalog: Catalog): Catalog {
	const kept = new Set(catalog.providers.filter((p) => staysHere(catalog, p.id)).map((p) => p.id));
	return {
		...catalog,
		providers: catalog.providers.filter((p) => kept.has(p.id)),
		models: catalog.models.filter((m) => kept.has(m.provider))
	};
}

/** Whether a model reads every format in `needs` for a task, as `reads_input` says. */
function readsInput(model: ModelInfo | undefined, task: Task, needs: string[]): boolean {
	const inputs = inputsFor(model, task);
	return needs.every((need) => {
		if (need === IMAGES) return inputs.some((i) => i.startsWith('image/'));
		if (need === AUDIOS) return inputs.some((i) => i.startsWith('audio/'));
		if (need === VIDEOS) return inputs.some((i) => i.startsWith('video/') && i !== YOUTUBE_LINK);
		return inputs.includes(need);
	});
}

/** What keeps each set-up from starting, as `Catalog::blockers` lists it. */
function blockersOf(
	catalog: Catalog,
	task: Task,
	setups: SetupChoice[],
	requests: SetupRequest[],
	needs: string[],
	ready: MockReadiness
): SetupBlocker[] {
	const found: SetupBlocker[] = [];
	setups.forEach((s, setup) => {
		const block = (merge: boolean, reason: Blocker) => found.push({ setup, merge, reason });
		if (!s.model) {
			block(false, 'no_model');
		} else {
			const cannot = ready.whyNot(s.provider, s.model);
			if (cannot) block(false, cannot);
			if (needs.length > 0 && !readsInput(findModel(catalog, s.provider, s.model), task, needs)) {
				block(false, 'cannot_read');
			}
			const request = requests[setup];
			if (
				!cannot &&
				task === 'audio_transcription' &&
				request.options.diarize &&
				ready.speakersMissing(request)
			) {
				block(false, 'speakers_not_downloaded');
			}
		}
		if (task !== 'contents') return;
		if (!s.mergeModel) {
			block(true, 'no_model');
		} else {
			const cannot = ready.whyNot(s.mergeProvider, s.mergeModel);
			if (cannot) block(true, cannot);
		}
	});
	return found;
}

function mergeNeeds(task: Task, sources: SourceFile[], extra: string[]): string[] {
	if (extra.includes(YOUTUBE_LINK)) return [YOUTUBE_LINK];
	if (sources.length > 0 && sources.every((s) => s.kind === 'youtube')) return [YOUTUBE_LINK];
	const out: string[] = [];
	const push = (v: string) => {
		if (!out.includes(v)) out.push(v);
	};
	if (sources.some((s) => s.kind === 'youtube')) push(YOUTUBE_LINK);
	if (sources.some((s) => s.kind === 'image')) push(IMAGES);
	if (task === 'quick_decision' && sources.some((s) => s.kind === 'audio')) push(AUDIOS);
	if (task === 'quick_decision' && sources.some((s) => s.kind === 'video')) push(VIDEOS);
	if (task === 'analysis' && sources.some((s) => s.kind === 'pdf')) push('application/pdf');
	for (const v of extra) push(v);
	return out;
}

function offeredFor(catalog: Catalog, rule: TaskRules, needs: string[]): ModelInfo[] {
	const allowed = new Set(
		rule.models
			.filter((m) => m.replaced_by === undefined && m.retired !== true)
			.map((m) => `${m.provider}/${m.model}`)
	);
	return catalog.models.filter(
		(m) => allowed.has(`${m.provider}/${m.id}`) && readsInput(m, rule.task, needs)
	);
}

function mergeModelsFor(catalog: Catalog, rule: TaskRules, provider: string): ModelInfo[] {
	const allowed = new Set(
		rule.merge_models
			.filter((m) => m.provider === provider && m.replaced_by === undefined && m.retired !== true)
			.map((m) => m.model)
	);
	return catalog.models.filter((m) => m.provider === provider && allowed.has(m.id));
}

function mergeDefault(
	catalog: Catalog,
	rule: TaskRules,
	provider: string,
	usable?: Usable
): string {
	const list = mergeModelsFor(catalog, rule, provider);
	const ready = usable ? list.filter((m) => usable(m.provider, m.id)) : [];
	const pool = ready.length > 0 ? ready : list;
	const sorted = [...pool].sort(
		(a, b) => (a.pricing.output_per_mtok ?? Infinity) - (b.pricing.output_per_mtok ?? Infinity)
	);
	return sorted[0]?.id ?? '';
}

function mergeDefaultFor(
	catalog: Catalog,
	rule: TaskRules,
	provider: string,
	model: string,
	usable?: Usable
): string {
	const p = catalog.providers.find((x) => x.id === provider);
	if (p && (p.local || p.own)) {
		const same = mergeModelsFor(catalog, rule, provider).find((m) => m.id === model);
		if (same) return same.id;
	}
	return mergeDefault(catalog, rule, provider, usable);
}

function providerDefault(
	catalog: Catalog,
	rule: TaskRules,
	provider: string,
	needs: string[],
	usable: Usable
): string {
	const list = offeredFor(catalog, rule, needs).filter((m) => m.provider === provider);
	const ready = list.filter((m) => usable(m.provider, m.id));
	const isDef = (m: ModelInfo) =>
		rule.models.some((r) => r.provider === m.provider && r.model === m.id && r.provider_default);
	const pick = (items: ModelInfo[]) => items.find(isDef) ?? items[0];
	return (pick(ready) ?? pick(list))?.id ?? '';
}

function choiceOf(
	catalog: Catalog,
	rule: TaskRules,
	provider: string,
	model: string,
	presetId: string | null
): SetupChoice {
	return {
		provider,
		model,
		presetId,
		label: '',
		diarize: true,
		timestamps: true,
		vocabulary: '',
		translate: false,
		reasoning: null,
		mergeProvider: provider,
		mergeModel: mergeDefaultFor(catalog, rule, provider, model)
	};
}

function firstChoice(
	catalog: Catalog,
	rule: TaskRules,
	needs: string[],
	usable: Usable,
	used: string[],
	presetId: string | null
): SetupChoice {
	const offered = offeredFor(catalog, rule, needs);
	const ok = offered.filter((m) => usable(m.provider, m.id));
	const fresh = ok.filter((m) => !isUsed(catalog, m, used));
	const isRec = (m: ModelInfo) =>
		rule.models.some((r) => r.provider === m.provider && r.model === m.id && r.recommended);
	const picked = suggestedOf(rule, fresh) ?? ok.find(isRec) ?? ok[0] ?? offered[0];
	return choiceOf(catalog, rule, picked?.provider ?? '', picked?.id ?? '', presetId);
}

/** Of `models`, the one suggested for the task (`suggested`). */
function suggestedOf(rule: TaskRules, models: ModelInfo[]): ModelInfo | undefined {
	const is = (m: ModelInfo, what: 'recommended' | 'provider_default') =>
		rule.models.some((r) => r.provider === m.provider && r.model === m.id && r[what]);
	return (
		models.find((m) => is(m, 'recommended')) ??
		models.find((m) => is(m, 'provider_default')) ??
		models[0]
	);
}

/** Whether a model is among those `used`, under its id now or a former one (`is_used`). */
function isUsed(catalog: Catalog, model: ModelInfo, used: string[]): boolean {
	return used.some((u) => {
		const at = u.indexOf('/');
		return (
			u.slice(0, at) === model.provider &&
			findModel(catalog, model.provider, u.slice(at + 1))?.id === model.id
		);
	});
}

/** The model finished work is compared with when every one that can run now is in the job
 * (`unused_model`). */
function unusedModel(
	catalog: Catalog,
	rule: TaskRules,
	needs: string[],
	whyNot: MockChoiceContext['whyNot'],
	used: string[]
): ModelInfo | undefined {
	const fresh = offeredFor(catalog, rule, needs).filter((m) => !isUsed(catalog, m, used));
	const withinReach = fresh.filter((m) => whyNot(m.provider, m.id) !== 'unavailable');
	return suggestedOf(rule, withinReach) ?? suggestedOf(rule, fresh);
}

/** A glossary as the core reads it, simplified: lines with a term and its translation. */
function glossaryOf(text: string | undefined): string | undefined {
	const lines = (text ?? '')
		.split('\n')
		.map((l) => l.split('=').map((s) => s.trim()))
		.filter((l) => l.length > 1 && l[0] && l[1])
		.map(([a, ...b]) => `${a} = ${b.join('=')}`);
	return lines.length > 0 ? lines.join('\n') : undefined;
}

export function mockToRequest(catalog: Catalog, task: Task, d: SetupChoice): SetupRequest {
	const model = findModel(catalog, d.provider, d.model);
	const vocabulary = takesVocabulary(model, task) ? vocabularyOf(d.vocabulary) : '';
	return {
		...(task === 'quick_decision' && d.questionSet?.trim()
			? { question_set: d.questionSet.trim() }
			: {}),
		provider: d.provider,
		model: d.model,
		preset_id: acceptsPrompt(model) ? d.presetId : null,
		label: d.label.trim() || null,
		options: {
			temperature: null,
			diarize: task === 'audio_transcription' && d.diarize && labelsSpeakers(model),
			timestamps: task === 'audio_transcription' && d.timestamps && givesTimestamps(model),
			speakers: null,
			reasoning: d.reasoning ?? undefined,
			...(vocabulary ? { vocabulary } : {}),
			...(translates(model, task) && d.translate ? { translate: true } : {}),
			...(task === 'translation' && glossaryOf(d.glossary)
				? { glossary: glossaryOf(d.glossary) }
				: {}),
			...(task === 'analysis' && d.pageBefore ? { page_before: true } : {}),
			...(task === 'text_correction' && d.withPage && readsImages(model)
				? { with_page: true }
				: {}),
			...(asksQuestion(catalog, task, d) && d.question?.trim()
				? { question: d.question.trim() }
				: {}),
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

function mockOfferedFormats(
	catalog: Catalog,
	rule: TaskRules,
	setups: SetupChoice[],
	sources?: SourceFile[]
): ExportFormat[] {
	const layout =
		setups.some((d) => findModel(catalog, d.provider, d.model)?.layout === true) ||
		(rule.task === 'text_correction' &&
			(sources === undefined || sources.some((s) => s.derived_from?.placed === true)));
	const times =
		sources === undefined ||
		rule.task !== 'translation' ||
		sources.some((s) => s.derived_from?.timed === true);
	return rule.formats.filter(
		(f) => (!LAYOUT_FORMATS.includes(f) || layout) && (!TIMED_FORMATS.includes(f) || times)
	);
}

/** The set-ups whose model does not report where its text sits, when others' do
 * (`Catalog::unplaced`). */
function unplacedOf(catalog: Catalog, rule: TaskRules, setups: SetupChoice[]): number[] {
	const placed = (d: SetupChoice) => findModel(catalog, d.provider, d.model)?.layout === true;
	if (
		rule.task === 'text_correction' ||
		!rule.formats.some((f) => LAYOUT_FORMATS.includes(f)) ||
		!setups.some(placed)
	) {
		return [];
	}
	return setups.flatMap((d, i) => (d.model && !placed(d) ? [i] : []));
}

function formatsFor(rule: TaskRules, settings: Settings): ExportFormat[] {
	const usual = (
		rule.task === 'audio_transcription' ? settings.audio_formats : settings.text_formats
	).filter((f) => rule.formats.includes(f));
	return usual.length > 0 ? usual : rule.formats.slice(0, 1);
}

interface ExampleSpec {
	task: Task;
	preset: string;
	provider?: string;
	withPage?: boolean;
	extraFormats?: ExportFormat[];
}

const EXAMPLES: Record<WorkflowExample, ExampleSpec[]> = {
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

function buildPresetPipeline(
	ask: PresetPipelineAsk,
	catalog: Catalog,
	rules: TaskRules[],
	usable: Usable,
	settings: Settings
): Pipeline {
	const rule = rulesFor(rules, ask.task);
	const draft = firstChoice(catalog, rule, ask.needs ?? [], usable, [], ask.preset_id);
	const req = mockToRequest(catalog, ask.task, draft);
	return {
		id: '',
		name: ask.name,
		task: ask.task,
		setups: [
			{
				provider: req.provider,
				model: req.model,
				preset_id: req.preset_id,
				label: null,
				options: req.options
			}
		],
		settings: {
			languages: { mode: 'auto' },
			sample_pages: null,
			line_breaks: rule.line_breaks ? 'running_text' : null,
			pace: 'fast'
		},
		formats: formatsFor(rule, settings),
		destination: { kind: 'beside_sources' },
		updated_at: 0
	};
}

/** The commands `choicesCommand` answers. */
export const CHOICE_COMMANDS = [
	'task_choices',
	'resolve_setups',
	'preset_pipeline',
	'example_workflow'
];

/** Answers `task_choices`, `resolve_setups`, `preset_pipeline` and `example_workflow`. */
export function choicesCommand(
	cmd: string,
	a: Record<string, unknown>,
	ctx: MockChoiceContext
): unknown {
	switch (cmd) {
		case 'task_choices': {
			const ask = a.ask as TaskChoicesAsk;
			const full = ctx.catalog();
			const catalog = ask.kept_here ? onThisComputer(full) : full;
			const rule = rulesFor(ctx.rules(), ask.task);
			const needs = mergeNeeds(ask.task, ask.sources ?? [], ask.needs ?? []);
			const usable: Usable = (provider, model) => ctx.whyNot(provider, model) === null;
			const used = ask.used ?? [];
			const allOffered = offeredFor(catalog, rule, needs);
			const providers: string[] = [];
			const offered: Record<string, string[]> = {};
			const provider_defaults: Record<string, string> = {};
			for (const p of catalog.providers) {
				const list = allOffered.filter((m) => m.provider === p.id).map((m) => m.id);
				if (list.length === 0) continue;
				providers.push(p.id);
				offered[p.id] = list;
				const def = providerDefault(catalog, rule, p.id, needs, usable);
				if (def) provider_defaults[p.id] = def;
			}
			const base = firstChoice(catalog, rule, needs, usable, used, ask.preset_id ?? null);
			let chosen = base;
			let used_last_offline = false;
			if (ask.last_offline) {
				const found = allOffered.find(
					(m) => m.provider === ask.last_offline!.provider && m.id === ask.last_offline!.model
				);
				if (found && usable(found.provider, found.id)) {
					chosen = {
						...base,
						provider: found.provider,
						model: found.id,
						mergeProvider: found.provider,
						mergeModel: mergeDefaultFor(catalog, rule, found.provider, found.id)
					};
					used_last_offline = true;
				}
			}
			const first = findModel(catalog, chosen.provider, chosen.model);
			const first_choice_fresh =
				first !== undefined &&
				usable(chosen.provider, chosen.model) &&
				!isUsed(catalog, first, used);
			if (ask.another_model && !first_choice_fresh) {
				const other = unusedModel(catalog, rule, needs, ctx.whyNot, used);
				if (other) {
					chosen = choiceOf(catalog, rule, other.provider, other.id, ask.preset_id ?? null);
					used_last_offline = false;
				}
			}
			const merge_providers: string[] = [];
			const merge_offered: Record<string, string[]> = {};
			const merge_defaults: Record<string, string> = {};
			if (ask.task === 'contents') {
				for (const p of catalog.providers) {
					const list = mergeModelsFor(catalog, rule, p.id).map((m) => m.id);
					if (list.length === 0) continue;
					merge_providers.push(p.id);
					merge_offered[p.id] = list;
					const def = mergeDefault(catalog, rule, p.id, usable);
					if (def) merge_defaults[p.id] = def;
				}
			}
			const cannot_run: TaskChoices['cannot_run'] = {};
			const note = (m: ModelInfo) => {
				const reason = ctx.whyNot(m.provider, m.id);
				if (reason) (cannot_run[m.provider] ??= {})[m.id] = reason;
			};
			allOffered.forEach(note);
			for (const id of merge_providers) mergeModelsFor(catalog, rule, id).forEach(note);
			const out: TaskChoices = {
				needs,
				providers,
				offered,
				offered_count: allOffered.length,
				provider_defaults,
				first_choice: chosen,
				first_choice_fresh,
				used_last_offline,
				merge_providers,
				merge_offered,
				merge_defaults,
				cannot_run
			};
			return out;
		}
		case 'resolve_setups': {
			const ask = a.ask as ResolvedSetupsAsk;
			const full = ctx.catalog();
			const catalog = ask.kept_here ? onThisComputer(full) : full;
			const rule = rulesFor(ctx.rules(), ask.task);
			const needs = mergeNeeds(ask.task, ask.sources ?? [], ask.needs ?? []);
			const usable: Usable = (provider, model) => ctx.whyNot(provider, model) === null;
			const setups: SetupChoice[] = ask.setups.map((s) => ({ ...s }));
			if (ask.kept_here) {
				const listed = (p: string) => p === '' || catalog.providers.some((x) => x.id === p);
				for (let i = 0; i < setups.length; i++) {
					const s = setups[i];
					if (listed(s.provider) && (!s.mergeModel || listed(s.mergeProvider))) continue;
					if (listed(s.provider)) {
						setups[i] = {
							...s,
							mergeProvider: s.provider,
							mergeModel: mergeDefaultFor(catalog, rule, s.provider, s.model, usable)
						};
						continue;
					}
					const used = setups.filter((_, j) => j !== i).map((o) => `${o.provider}/${o.model}`);
					const next = firstChoice(catalog, rule, needs, usable, used, s.presetId);
					setups[i] = {
						...next,
						label: s.label,
						vocabulary: s.vocabulary,
						...(s.question ? { question: s.question } : {}),
						...(s.glossary ? { glossary: s.glossary } : {}),
						...(s.questions ? { questions: s.questions } : {}),
						...(s.questionSet ? { questionSet: s.questionSet } : {})
					};
				}
			}
			for (const s of setups) {
				// A model under an id the catalogue once gave it is written as it is now.
				s.model = findModel(catalog, s.provider, s.model)?.id ?? s.model;
				s.mergeModel = findModel(catalog, s.mergeProvider, s.mergeModel)?.id ?? s.mergeModel;
				if (needs.length === 0 || !s.model) continue;
				if (readsInput(findModel(catalog, s.provider, s.model), ask.task, needs)) continue;
				const next = providerDefault(catalog, rule, s.provider, needs, usable);
				if (next) s.model = next;
			}
			const requests = setups.map((s) => mockToRequest(catalog, ask.task, s));
			const blockers = blockersOf(catalog, ask.task, setups, requests, needs, ctx);
			const sources = ask.sources ?? [];
			const schemas = setups.map((s) => (s.presetId ? ctx.schema?.(s.presetId) : undefined));
			// As the engine adds to them: nothing to quote yet in a scan, a PDF or a recording.
			if (ask.task === 'analysis' && sources.some((s) => s.kind !== 'text')) {
				schemas.forEach((schema, setup) => {
					if (quotes(schema)) blockers.push({ setup, merge: false, reason: 'needs_text' });
				});
				blockers.sort((a, b) => a.setup - b.setup);
			}
			// A bibliography is written for reference managers too, and only it.
			const bibliography = schemas.some(isBibliography);
			const offered = mockOfferedFormats(catalog, rule, setups, ask.sources ?? undefined);
			const out: ResolvedSetups = {
				setups,
				requests,
				offered_formats: offered.filter((f) => bibliography || !REFERENCE_FORMATS.includes(f)),
				unplaced: unplacedOf(catalog, rule, setups),
				paged: ctx.schema ? pagedOf(ask.task, sources, schemas) : [],
				ready: setups.length > 0 && blockers.length === 0,
				blockers
			};
			return out;
		}
		case 'preset_pipeline': {
			const ask = a.ask as PresetPipelineAsk;
			return buildPresetPipeline(
				ask,
				ctx.catalog(),
				ctx.rules(),
				(provider, model) => ctx.whyNot(provider, model) === null,
				ctx.settings()
			);
		}
		case 'example_workflow': {
			const ask = a.ask as ExampleWorkflowAsk;
			const catalog = ctx.catalog();
			const rules = ctx.rules();
			const usable: Usable = (provider, model) => ctx.whyNot(provider, model) === null;
			const settings = ctx.settings();
			const specs = EXAMPLES[ask.kind];
			const steps: WorkflowStep[] = specs.map((spec, i) => {
				const stepName = ask.steps?.[i] || spec.preset;
				let p = buildPresetPipeline(
					{
						task: spec.task,
						preset_id: spec.preset,
						name: stepName,
						needs: spec.withPage ? [IMAGES] : []
					},
					catalog,
					rules,
					usable,
					settings
				);
				if (
					spec.withPage &&
					(!p.setups[0]?.model || !usable(p.setups[0].provider, p.setups[0].model))
				) {
					const fallback = buildPresetPipeline(
						{ task: spec.task, preset_id: spec.preset, name: stepName, needs: [] },
						catalog,
						rules,
						usable,
						settings
					);
					if (
						fallback.setups[0]?.model &&
						usable(fallback.setups[0].provider, fallback.setups[0].model)
					) {
						p = fallback;
					}
				}
				if (spec.provider) {
					const rule = rulesFor(rules, spec.task);
					const chosen = catalog.models.find(
						(m) =>
							m.provider === spec.provider &&
							rule.models.some((r) => r.provider === spec.provider && r.model === m.id)
					);
					if (chosen) {
						p.setups = p.setups.map((s) => ({
							...s,
							provider: chosen.provider,
							model: chosen.id,
							preset_id: chosen.accepts_prompt === false ? null : s.preset_id
						}));
						if (chosen.detects_language === false && ask.default_language) {
							p.settings = {
								...p.settings,
								languages: { mode: 'explicit', languages: [ask.default_language] }
							};
						}
					}
				}
				if (spec.withPage) {
					p.setups = p.setups.map((s) => {
						const model = findModel(catalog, s.provider, s.model);
						return readsImages(model) ? { ...s, options: { ...s.options, with_page: true } } : s;
					});
				}
				if (spec.extraFormats?.length) {
					p.formats = [...new Set([...p.formats, ...spec.extraFormats])];
				}
				return {
					pipeline: p,
					input: i === 0 ? { kind: 'sources' } : { kind: 'step', step: i - 1 },
					review: i === 0
				};
			});
			const workflow: Workflow = {
				id: '',
				name: ask.name,
				version: 0,
				steps,
				updated_at: 0
			};
			return workflow;
		}
		default:
			return undefined;
	}
}
