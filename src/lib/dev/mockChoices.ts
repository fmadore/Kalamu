// `?mock`: lightweight stand-in for Rust's `task_choices`, `resolve_setups`, `preset_pipeline`
// and `example_workflow` commands (`kalamu_catalog::choice` and `kalamu_engine::starts`), so
// browser-only `?mock` development and Playwright end-to-end tests work without Tauri.
// Never loaded in the desktop app or a production build.

import type { Catalog } from '../bindings/Catalog.js';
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
import { onThisComputer } from '../keptHere.js';
import { LAYOUT_FORMATS, rulesFor, TIMED_FORMATS } from '../newJob.js';
import {
	acceptsPrompt,
	asksQuestion,
	AUDIOS,
	findModel,
	givesTimestamps,
	IMAGES,
	labelsSpeakers,
	readsImages,
	readsInput,
	takesVocabulary,
	translates,
	VIDEOS,
	vocabularyOf
} from '../newJobModels.js';
import { YOUTUBE_LINK } from '../youtube.js';

export interface MockChoiceContext {
	catalog: () => Catalog;
	rules: () => TaskRules[];
	keys: () => KeyStatus[];
	offline: () => OfflineStatus;
	settings: () => Settings;
}

type Usable = (provider: string, model: string) => boolean;

function usableFrom(ctx: MockChoiceContext): Usable {
	const keys = ctx.keys();
	const offline = ctx.offline();
	const installedIds = new Set<string>([
		...offline.models.filter((m) => m.installed).map((m) => m.id),
		...offline.cohere_models.filter((m) => m.installed).map((m) => m.id),
		...offline.ocr_models.filter((m) => m.installed).map((m) => m.id),
		...offline.llm_models.filter((m) => m.installed).map((m) => m.id),
		...offline.decision_models.filter((m) => m.installed).map((m) => m.id)
	]);
	return (provider: string, model: string) => {
		const k = keys.find((x) => x.provider === provider);
		const keyed = k ? k.saved : false;
		if (!keyed) return false;
		if (provider === 'whisper') return installedIds.has(model);
		if (provider === 'cohere-transcribe') return offline.cohere_engine && installedIds.has(model);
		if (provider === 'local-ocr') return offline.ocr_engine && installedIds.has(model);
		if (provider === 'local-llm') return offline.llm_engine && installedIds.has(model);
		return true;
	};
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
	return catalog.models.filter((m) => allowed.has(`${m.provider}/${m.id}`) && readsInput(m, needs));
}

function mergeModelsFor(catalog: Catalog, rule: TaskRules, provider: string): ModelInfo[] {
	const allowed = new Set(
		rule.merge_models
			.filter((m) => m.provider === provider && m.replaced_by === undefined && m.retired !== true)
			.map((m) => m.model)
	);
	return catalog.models.filter((m) => m.provider === provider && allowed.has(m.id));
}

function mergeDefault(catalog: Catalog, rule: TaskRules, provider: string): string {
	const list = mergeModelsFor(catalog, rule, provider);
	const sorted = [...list].sort(
		(a, b) => (a.pricing.output_per_mtok ?? Infinity) - (b.pricing.output_per_mtok ?? Infinity)
	);
	return sorted[0]?.id ?? '';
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
		mergeModel: mergeDefault(catalog, rule, provider)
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
	const fresh = ok.filter((m) => !used.includes(`${m.provider}/${m.id}`));
	const isRec = (m: ModelInfo) =>
		rule.models.some((r) => r.provider === m.provider && r.model === m.id && r.recommended);
	const isDef = (m: ModelInfo) =>
		rule.models.some((r) => r.provider === m.provider && r.model === m.id && r.provider_default);
	const picked =
		fresh.find(isRec) ?? fresh.find(isDef) ?? fresh[0] ?? ok.find(isRec) ?? ok[0] ?? offered[0];
	return choiceOf(catalog, rule, picked?.provider ?? '', picked?.id ?? '', presetId);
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
			const usable = usableFrom(ctx);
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
						mergeModel: mergeDefault(catalog, rule, found.provider)
					};
					used_last_offline = true;
				}
			}
			const firstKey = `${chosen.provider}/${chosen.model}`;
			const first_choice_fresh =
				Boolean(chosen.model) && usable(chosen.provider, chosen.model) && !used.includes(firstKey);
			const merge_providers: string[] = [];
			const merge_offered: Record<string, string[]> = {};
			const merge_defaults: Record<string, string> = {};
			if (ask.task === 'contents') {
				for (const p of catalog.providers) {
					const list = mergeModelsFor(catalog, rule, p.id).map((m) => m.id);
					if (list.length === 0) continue;
					merge_providers.push(p.id);
					merge_offered[p.id] = list;
					const def = mergeDefault(catalog, rule, p.id);
					if (def) merge_defaults[p.id] = def;
				}
			}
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
				merge_defaults
			};
			return out;
		}
		case 'resolve_setups': {
			const ask = a.ask as ResolvedSetupsAsk;
			const full = ctx.catalog();
			const catalog = ask.kept_here ? onThisComputer(full) : full;
			const rule = rulesFor(ctx.rules(), ask.task);
			const needs = mergeNeeds(ask.task, ask.sources ?? [], ask.needs ?? []);
			const usable = usableFrom(ctx);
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
							mergeModel: mergeDefault(catalog, rule, s.provider)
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
						...(s.questions ? { questions: s.questions } : {}),
						...(s.questionSet ? { questionSet: s.questionSet } : {})
					};
				}
			}
			if (needs.length > 0) {
				for (const s of setups) {
					if (!s.model || readsInput(findModel(catalog, s.provider, s.model), needs)) continue;
					const next = providerDefault(catalog, rule, s.provider, needs, usable);
					if (next) s.model = next;
				}
			}
			const out: ResolvedSetups = {
				setups,
				requests: setups.map((s) => mockToRequest(catalog, ask.task, s)),
				offered_formats: mockOfferedFormats(catalog, rule, setups, ask.sources ?? undefined)
			};
			return out;
		}
		case 'preset_pipeline': {
			const ask = a.ask as PresetPipelineAsk;
			return buildPresetPipeline(ask, ctx.catalog(), ctx.rules(), usableFrom(ctx), ctx.settings());
		}
		case 'example_workflow': {
			const ask = a.ask as ExampleWorkflowAsk;
			const catalog = ctx.catalog();
			const rules = ctx.rules();
			const usable = usableFrom(ctx);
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
