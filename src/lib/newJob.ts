// The New job form's logic, kept out of the components so it can be tested on its own. Which
// sources, models and formats suit a task is the engine's to say (`TaskRules`, from the
// `task_rules` command); the engine checks them again when the job is created. Model choice is
// in newJobModels.ts.

import type { ExportFormat } from './bindings/ExportFormat.js';
import type { ImageDocument } from './bindings/ImageDocument.js';
import type { InputKind } from './bindings/InputKind.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { JobSettings } from './bindings/JobSettings.js';
import type { LineBreaks } from './bindings/LineBreaks.js';
import type { OutputDestination } from './bindings/OutputDestination.js';
import type { Pace } from './bindings/Pace.js';
import type { PagesPerCall } from './bindings/PagesPerCall.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { Preset } from './bindings/Preset.js';
import type { Refused } from './bindings/Refused.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';
import type { TaskRules } from './bindings/TaskRules.js';
import lists from './coreLists.json';
import type { Draft } from './newJobModels.js';
import type { FromProject } from './state.svelte.js';
import type { Grouping } from './pageOrder.js';
import { baseName, pathParts } from './paths.js';

/**
 * What New job offers: the tasks, and YouTube videos, added by their link and read only by models
 * that take YouTube links: transcribed like a recording, or described or summarised as an
 * analysis, as `YoutubeAsk` chooses.
 */
export type Mode = Task | 'youtube';

/**
 * What *Read a YouTube video* asks of the video (#476). Each is a task whose result has the right
 * shape and a default prompt the researcher can change like any other: a transcript, with or
 * without notes of what is seen, is a transcription; a description or a summary is an analysis.
 */
export type YoutubeAsk =
	'transcript' | 'visual_notes' | 'description' | 'summary' | 'quick_decision';

/** Each thing a video can be asked for, in the order New job offers them: its task, and the
 * default prompt made for it (none for a plain transcript or a quick decision). */
export const YOUTUBE_ASKS: { ask: YoutubeAsk; task: Task; preset: string | null }[] = [
	{ ask: 'transcript', task: 'audio_transcription', preset: null },
	{
		ask: 'visual_notes',
		task: 'audio_transcription',
		preset: 'audio_transcription.video_visual_notes'
	},
	{ ask: 'description', task: 'analysis', preset: 'analysis.video_description' },
	{ ask: 'summary', task: 'analysis', preset: 'analysis.video_summary' },
	{ ask: 'quick_decision', task: 'quick_decision', preset: null }
];

/** What a video is asked for by a job of `task` with this prompt, as a saved pipeline applied to
 * videos gives them: the ask whose prompt it is, else the task's plain ask (a transcript, a
 * summary for an analysis with another prompt, or closed questions for a quick decision). */
export function askOf(task: Task, presetId: string | null | undefined): YoutubeAsk {
	if (task === 'quick_decision') return 'quick_decision';
	const made = YOUTUBE_ASKS.find((a) => a.task === task && a.preset === presetId);
	if (made) return made.ask;
	return task === 'analysis' ? 'summary' : 'transcript';
}

/** Whether a video can be asked for by a job of this task. */
export function videoTask(task: Task): boolean {
	return YOUTUBE_ASKS.some((a) => a.task === task);
}

/** The prompt an ask chooses among the task's: the one made for it, or for a plain transcript
 * the task's first not made for videos. */
export function youtubePreset(presets: Preset[], ask: YoutubeAsk): string | null {
	const wanted = YOUTUBE_ASKS.find((a) => a.ask === ask)?.preset;
	const made = wanted ? presets.find((p) => p.id === wanted) : undefined;
	return (made ?? presets.find((p) => p.made_for !== 'youtube') ?? presets[0])?.id ?? null;
}

/**
 * In the order New job shows them: reading pages, then working on texts that exist, then
 * spoken sources, and last closed questions asked of every file.
 */
export const MODES: Mode[] = [
	'text_extraction',
	'text_correction',
	'translation',
	'analysis',
	'contents',
	'audio_transcription',
	'youtube',
	'quick_decision'
];

export function taskOf(mode: Mode, ask: YoutubeAsk = 'transcript'): Task {
	return mode === 'youtube'
		? (YOUTUBE_ASKS.find((a) => a.ask === ask)?.task ?? 'audio_transcription')
		: mode;
}

/**
 * The prompt New job chooses for a task's files: a ready-made prompt made for their kind when
 * every file is of it (the image description for images, as the engine marks it), else the
 * task's first. The caller applies it only where the researcher has not chosen a prompt.
 */
export function suggestedPreset(presets: Preset[], files: InspectedFile[]): string | null {
	const kinds = files.map((f) => f.source?.kind);
	const made =
		kinds.length > 0
			? presets.find(
					(p) =>
						p.made_for !== undefined &&
						p.made_for !== 'youtube' &&
						kinds.every((k) => k === p.made_for)
				)
			: undefined;
	// A video's prompts are chosen by what it is asked for (`youtubePreset`); files never get one.
	return (made ?? presets.find((p) => p.made_for !== 'youtube') ?? presets[0])?.id ?? null;
}

/** The engine's rules for every task. */
export type Rules = TaskRules[];

/** The rules for one task; none before the engine has given them. */
export function rulesFor(rules: Rules, task: Task): TaskRules {
	return (
		rules.find((r) => r.task === task) ?? {
			task,
			sources: [],
			formats: [],
			answers_in_language: false,
			needs_language: false,
			models: [],
			merge_models: [],
			yields_text: false,
			line_breaks: false,
			samples: false,
			pages_per_call: false,
			splits_spreads: false,
			reads_text_layer: false,
			page_documents: false
		}
	);
}

/** Formats written only from a model that reports where text sits on the page, as
 * `ExportFormat::needs_layout` says (written by `cargo test`). */
export const LAYOUT_FORMATS = lists.layout_formats as ExportFormat[];

/** The extensions of each kind of file, from `InputKind::EXTENSIONS`: the table Rust reads a
 * file's kind from. */
const EXTENSIONS = lists.extensions as Partial<Record<InputKind, string[]>>;

/** The files a task reads, by extension: those of each kind of source it reads
 * (`Task::source_kinds`), so the picker offers what the engine reads and nothing else. */
export function taskExtensions(task: Task): string[] {
	const kinds = (lists.task_sources as Record<Task, InputKind[]>)[task] ?? [];
	return kinds.flatMap((kind) => EXTENSIONS[kind] ?? []);
}

/** Files of any kind some task reads, for a project's documents. */
export function documentExtensions(): string[] {
	return [...new Set((lists.tasks as Task[]).flatMap(taskExtensions))];
}

/** Subtitles: written only from text whose lines have times, as `ExportFormat::needs_times`
 * says (written by `cargo test`). */
export const TIMED_FORMATS = lists.timed_formats as ExportFormat[];

/** Whether a translation of these sources keeps a transcript's times, as `Task::writes` asks:
 * a source is a transcript sent on with its timed lines. */
export function keepsTimes(rule: TaskRules, sources: SourceFile[]): boolean {
	return rule.task !== 'translation' || sources.some((s) => s.derived_from?.timed === true);
}

/** Whether a correction of these sources keeps an extraction's text positions (#262):
 * a source is an extraction frozen with its page regions. */
export function keepsLayout(rule: TaskRules, sources: SourceFile[]): boolean {
	return rule.task === 'text_correction' && sources.some((s) => s.derived_from?.placed === true);
}

/** Whether any source has scan or PDF pages available for *with the page* correction (#262). */
export function hasPagesForCorrection(sources: SourceFile[]): boolean {
	return sources.some(
		(s) => s.kind === 'pdf' || s.derived_from?.has_pages === true || s.derived_from?.placed === true
	);
}

/** Formats written only for a PDF source, as `ExportFormat::needs_pdf_source` says (written by
 * `cargo test`): the engine skips them for an image or a document of images. */
export const PDF_FORMATS = lists.pdf_formats as ExportFormat[];

/** Which of the chosen sources a format written only for a PDF reaches: `all` of them, `some`,
 * or `none`; `all` while nothing is chosen yet, so an empty form says nothing. A placed
 * extraction frozen from a PDF counts as a PDF so a corrected extraction can write one (#262). */
export function pdfReach(sources: SourceFile[]): 'all' | 'some' | 'none' {
	const pdfs = sources.filter(
		(s) =>
			s.kind === 'pdf' ||
			(s.derived_from?.placed === true && /\.pdf$/i.test(s.derived_from.original_path))
	).length;
	return pdfs === sources.length ? 'all' : pdfs === 0 ? 'none' : 'some';
}

/** Whether a mode reads a kind of source: YouTube links in the YouTube mode, files only in
 * the others. */
export function readsKind(rules: Rules, mode: Mode, kind: string | undefined): boolean {
	if (mode === 'youtube') return kind === 'youtube';
	return kind !== 'youtube' && rulesFor(rules, mode).sources.some((k) => k === kind);
}

/**
 * The other tasks that read the files a task set aside (an interview dropped on Extract text),
 * to offer one instead. Folders and files Kalamu reads in no task are left out; none is offered
 * when nothing set aside is a file of a kind some task reads.
 */
export function readersOf(rules: Rules, refused: Refused[], current: Mode): Mode[] {
	const kinds = [...new Set(refused.flatMap((r) => (r.kind ? [r.kind] : [])))];
	if (kinds.length === 0) return [];
	return MODES.filter(
		(m) =>
			m !== current && m !== 'youtube' && kinds.every((k) => rulesFor(rules, m).sources.includes(k))
	);
}

/** A job name from what was added: the folder's name, or the first file's. */
export function suggestName(added: string[], expanded: string[]): string {
	if (added.length === 1 && expanded.length > 1) return baseName(added[0]);
	return expanded[0] ? baseName(expanded[0]) : '';
}

/** What a file is called in a job name: a video's title, or the file's name, without the
 * `.txt` or `.pdf` of a text frozen from an earlier job. */
export function nameOfFile(file: InspectedFile, frozen: boolean): string {
	if (file.source?.title) return file.source.title;
	const name = file.source?.file_name ?? baseName(file.path);
	return frozen ? name.replace(/\.(txt|pdf)$/, '') : name;
}

/** Whether a name Kalamu suggested still fits the files: it names one of them, or a folder one
 * of them is in. Once the file it came from is removed, the name is suggested again. */
export function suggestionFits(
	suggested: string,
	files: InspectedFile[],
	frozen: boolean
): boolean {
	return files.some(
		(f) => nameOfFile(f, frozen) === suggested || pathParts(f.path).slice(0, -1).includes(suggested)
	);
}

/** How many pages of a PDF go in one call, as the form offers it. */
export type Together = 'one' | 'several' | 'whole';

/** What the job sends for how pages go together: nothing for one page at a time, as before,
 * nor for a task that sends pages one by one. */
export function pagesPerCallOf(
	rule: TaskRules,
	together: Together,
	pages: number
): PagesPerCall | undefined {
	if (!rule.pages_per_call || together === 'one') return undefined;
	return together === 'whole'
		? { kind: 'whole' }
		: { kind: 'several', pages: Math.max(2, Math.round(pages)) };
}

/** The form's choice back from what a pipeline sends; `pages` only when several. */
export function togetherOf(sent: PagesPerCall | undefined): { together: Together; pages?: number } {
	if (!sent || sent.kind === 'one') return { together: 'one' };
	return sent.kind === 'several'
		? { together: 'several', pages: sent.pages }
		: { together: 'whole' };
}

/** The choices of the form that every set-up shares. */
export interface SettingsForm {
	languageMode: 'auto' | 'explicit';
	languages: string[];
	/** Whether some chosen model takes the languages: if none does, they are not sent. */
	languagesTaken: boolean;
	sample: boolean;
	samplePages: number;
	/** The sample's pages are spread through each document rather than the first ones. */
	sampleSpread?: boolean;
	/** Whether the task reads page by page, so a sample of pages applies. */
	paged: boolean;
	lineBreaks: LineBreaks;
	/** Whether line breaks apply to the task and some chosen model takes them. */
	linesTaken: boolean;
	pace: Pace;
	pagesPerCall: PagesPerCall | undefined;
}

/** The settings shared by every set-up, as a job and a pipeline store them. */
export function jobSettings(f: SettingsForm): JobSettings {
	return {
		languages:
			f.languageMode === 'explicit' && f.languages.length > 0 && f.languagesTaken
				? { mode: 'explicit', languages: [...f.languages] }
				: { mode: 'auto' },
		sample_pages: f.sample && f.paged ? f.samplePages : null,
		...(f.sample && f.paged && f.sampleSpread ? { sample_spread: true } : {}),
		line_breaks: f.linesTaken ? f.lineBreaks : null,
		pace: f.pace,
		pages_per_call: f.pagesPerCall
	};
}

/** The form as a pipeline: everything but the files. */
export interface PipelineForm {
	name: string;
	task: Task;
	setups: SetupRequest[];
	settings: JobSettings;
	formats: ExportFormat[];
	/** Formats offered for the chosen set-ups (from Rust's `resolve_setups`); used when `toRun`. */
	offeredFormats?: ExportFormat[];
	destination: OutputDestination;
}

/** The form as a pipeline. Run now (`toRun`), it keeps only the formats the chosen models can
 * write, as a job does. */
export function formPipeline(f: PipelineForm, toRun = false): Pipeline {
	return {
		id: '',
		name: f.name,
		task: f.task,
		setups: f.setups.map((r) => ({
			...(r.question_set ? { question_set: r.question_set } : {}),
			provider: r.provider,
			model: r.model,
			preset_id: r.preset_id,
			label: r.label,
			options: r.options,
			merge: r.merge
		})),
		settings: f.settings,
		formats:
			toRun && f.offeredFormats
				? f.formats.filter((x) => f.offeredFormats!.includes(x))
				: [...f.formats],
		destination: f.destination,
		updated_at: 0
	};
}

/** The analysis that follows a reading, as a pipeline: the prompt chosen, the model `setup`
 * gives, and the researcher's usual formats for text that analysis can write. */
export function followingAnalysis(
	preset: Preset,
	setup: SetupRequest,
	rule: TaskRules,
	textFormats: ExportFormat[],
	pace: Pace,
	destination: OutputDestination
): Pipeline {
	const usual = rule.formats.filter((f) => textFormats.includes(f));
	return {
		id: '',
		name: preset.name,
		task: 'analysis',
		setups: [
			{
				provider: setup.provider,
				model: setup.model,
				preset_id: preset.id,
				label: null,
				options: setup.options
			}
		],
		settings: {
			languages: { mode: 'auto' },
			sample_pages: null,
			line_breaks: null,
			pace
		},
		formats: usual.length > 0 ? usual : rule.formats.slice(0, 1),
		destination,
		updated_at: 0
	};
}

/** How many terms a set-up's glossary gives, one a line once the engine has read it (#167). */
export function glossaryTerms(request: SetupRequest | undefined): number {
	return request?.options.glossary?.split('\n').length ?? 0;
}

/** A saved pipeline's set-ups as the form edits them. A model under an id the catalogue once
 * gave it is written as it is now by Rust (`resolve_setups`), and a model replaced by a newer
 * one is kept: New job offers its replacement. */
export function draftsOf(p: Pipeline): Draft[] {
	return p.setups.map((s) => ({
		provider: s.provider,
		model: s.model,
		presetId: s.preset_id,
		label: s.label ?? '',
		diarize: s.options.diarize,
		reasoning: s.options.reasoning ?? null,
		timestamps: s.options.timestamps,
		vocabulary: s.options.vocabulary ?? '',
		translate: s.options.translate ?? false,
		...(s.options.page_before ? { pageBefore: true } : {}),
		...(s.options.with_page ? { withPage: true } : {}),
		...(s.options.glossary ? { glossary: s.options.glossary } : {}),
		...(s.options.question ? { question: s.options.question } : {}),
		...(s.options.questions ? { questions: s.options.questions } : {}),
		...(s.question_set ? { questionSet: s.question_set } : {}),
		...(s.options.resolution ? { resolution: s.options.resolution } : {}),
		mergeProvider: s.merge?.provider ?? s.provider,
		mergeModel: s.merge?.model ?? s.model
	}));
}

/**
 * The New job form as the researcher left it: kept while they step away (to Settings for a
 * key, say) and given back when they come back to New job with nothing new to start from.
 */
export interface NewJobForm {
	mode: Mode;
	/** What a YouTube video is asked for (#476). */
	youtubeAsk?: YoutubeAsk;
	files: InspectedFile[];
	/** The files were text frozen from earlier results, not files to read. */
	frozen: boolean;
	/** The project the form was opened from, which the job joins. */
	project: FromProject | undefined;
	languageMode: 'auto' | 'explicit';
	languages: string[];
	lineBreaks: LineBreaks;
	pace: Pace;
	drafts: Draft[];
	sample: boolean;
	samplePages: number;
	/** The sample's pages are spread through each document (#215). */
	sampleSpread?: boolean;
	together: Together;
	togetherPages: number;
	formats: ExportFormat[];
	destination: OutputDestination;
	name: string;
	suggested: string;
	/** The name the files suggest, while the document's name stands in for it. */
	fromFiles?: string;
	thenPreset: string | null;
	thenCheck: boolean;
	/** Several images: each its own document, or the pages of one (#52). */
	grouping?: Grouping;
	pageDoc?: ImageDocument | null;
	docName?: string;
	/** A page was moved by hand since the engine last put the pages in order. */
	byHand?: boolean;
}

let keptForm: NewJobForm | null = null;

/** Keeps the form as it stands, for the next time New job opens. */
export function keepForm(form: NewJobForm): void {
	keptForm = form;
}

/** Forgets the form kept: the job was started, or the researcher asked for a blank one. */
export function forgetForm(): void {
	keptForm = null;
}

/**
 * The form to open with: the one kept when New job opens plainly, none when it opens on
 * something to start from (a task, files, results or a project), which also forgets the one
 * kept so it cannot come back over the new start.
 */
export function formToOpen(opening: {
	task?: Task;
	paths?: string[];
	sources?: unknown[];
	project?: FromProject;
}): NewJobForm | null {
	const fresh =
		opening.task !== undefined ||
		opening.paths !== undefined ||
		opening.sources !== undefined ||
		opening.project !== undefined;
	if (fresh) keptForm = null;
	return keptForm;
}
