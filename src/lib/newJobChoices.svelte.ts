// New job's choices: the task and the engine's rules for it, the set-ups (model and prompt),
// the languages, how the text is read, the pace, the sample and the formats, as the researcher
// leaves them; filled from a task picked or a saved pipeline, and given as the settings a job
// and a pipeline store. A set-up follows the files while the researcher has not chosen for it.

import { untrack } from 'svelte';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { LineBreaks } from './bindings/LineBreaks.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { OutputDestination } from './bindings/OutputDestination.js';
import type { Pace } from './bindings/Pace.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { Preset } from './bindings/Preset.js';
import type { SavedQuestions } from './bindings/SavedQuestions.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';
import { messages } from './i18n/index.js';
import { catalogFor, isKept } from './keptHere.js';
import { languageBlocker, takesLanguage } from './languages.js';
import {
	askOf,
	draftsOf,
	formPipeline,
	hasPagesForCorrection,
	inputOf,
	jobSettings,
	type Mode,
	type NewJobForm,
	pagesPerCallOf,
	readsKind,
	rulesFor,
	suggestedPreset,
	taskOf,
	togetherOf,
	type Together,
	videoTask,
	type YoutubeAsk,
	youtubePreset
} from './newJob.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import {
	acceptsPrompt,
	type Draft,
	type LastOffline,
	lastOfflineOf,
	modelInfo,
	newDraft,
	onLastOffline,
	providerDefault,
	readLastOffline,
	readsImages,
	readsInput,
	withinCatalog
} from './newJobModels.js';
import { asking, askingAsFirst, startingFormats } from './newJobQuestions.js';
import { SAMPLE_PAGES } from './newJobSample.js';
import { allRecords, readingRule } from './records.js';
import {
	app,
	canRun,
	missingLanguageData,
	refreshKeys,
	refreshOffline,
	toast
} from './state.svelte.js';
import { keep, recall } from './stored.js';
import { api } from './tauri.js';

/** Where the offline set-up last started for each task is kept on this computer (#379). */
const LAST_OFFLINE_KEY = 'kalamu.newJob.offline';

/** The offline set-ups last started, by task, as kept. */
function keptOffline(): Record<string, unknown> {
	return recall(
		LAST_OFFLINE_KEY,
		(v) =>
			v && typeof v === 'object' && !Array.isArray(v) ? (v as Record<string, unknown>) : null,
		{}
	);
}

/** The offline set-up a job of `task` was last started with, if one was. */
function lastOffline(task: Task): LastOffline | null {
	return readLastOffline(keptOffline()[task]);
}

export class JobChoices {
	readonly #files: JobFiles;
	/** The project New job was opened from. */
	readonly #projectId: string | undefined = undefined;
	readonly #m = messages();
	mode = $state<Mode>('text_extraction');
	/** What a YouTube video is asked for, which decides the task (#476). */
	youtubeAsk = $state<YoutubeAsk>('transcript');
	readonly task = $derived(taskOf(this.mode, this.youtubeAsk));
	/** The engine's rules for the task: which files, models and formats suit it. */
	readonly taskRule = $derived(rulesFor(app.rules, this.task));
	/** What every model must read: YouTube links for videos, images when there are images,
	 * else anything the task takes. */
	readonly input = $derived.by(() => inputOf(this.mode, this.#files.list));
	languageMode = $state<'auto' | 'explicit'>('auto');
	languages = $state<string[]>([]);
	lineBreaks = $state<LineBreaks>('running_text');
	pace = $state<Pace>('fast');
	drafts = $state<Draft[]>([]);
	presets = $state<Preset[]>([]);
	/** For a quick decision, the question sets saved in Prompts › Question sets. */
	questionSets = $state<SavedQuestions[]>([]);
	/** The saved set the set-ups ask, found by its name; none when they ask none, or questions
	 * no saved set holds now (a pipeline's, since changed). */
	readonly questionSet = $derived.by(() => {
		const name = this.drafts[0]?.questionSet;
		return name === undefined ? undefined : this.questionSets.find((q) => q.name === name);
	});
	/** A quick decision without questions: Start waits for a set to be chosen. */
	readonly needsQuestions = $derived(
		this.task === 'quick_decision' && this.drafts.some((d) => !d.questions)
	);
	/** The chosen analyses' fields, one for each set-up. */
	readonly schemas = $derived(
		this.drafts.map((d) => this.presets.find((p) => p.id === d.presetId)?.schema)
	);
	/** The task's rules, and for records chosen in every set-up what the task offers read page
	 * by page. */
	readonly rule = $derived(readingRule(this.taskRule, this.schemas));
	/** Records chosen in every set-up: one row per entry, read page by page. */
	readonly records = $derived(this.task === 'analysis' && allRecords(this.schemas));
	/** Records read with the page before (#54), in every set-up: off until the researcher ticks
	 * it, and off again for a set-up added since, which the box then shows. */
	get pageBefore(): boolean {
		return this.records && this.drafts.length > 0 && this.drafts.every((d) => d.pageBefore);
	}
	set pageBefore(on: boolean) {
		this.drafts = this.drafts.map((d) => ({ ...d, pageBefore: on }));
	}
	sample = $state(false);
	samplePages = $state(3);
	/** The sample's pages are spread through each document, as *Try on a few pages* asks. */
	sampleSpread = $state(false);
	/** How many pages of a PDF go in one call: one, several, or as many as fit. */
	together = $state<Together>('one');
	togetherPages = $state(4);
	formats = $state<ExportFormat[]>([]);
	destination = $state<OutputDestination>({ kind: 'beside_sources' });
	/** The kept project the files belong to, wherever they were chosen from (#282): by their
	 * bytes, or the text frozen from them; asked of the engine each time the files change. */
	keptBy = $state<KeptProject | null>(null);
	#keptTicket = 0;
	/** Opened from a project kept on this computer, or given a kept project's files, only the
	 * engines on it are offered. */
	readonly kept = $derived(isKept(app.projects, this.#projectId) || this.keptBy !== null);
	readonly catalog = $derived(catalogFor(app.catalog!, this.kept));
	/** A set-up names an engine the catalogue offered does not list: from a project kept on this
	 * computer, one off it, which Start refuses and says why. */
	readonly offCatalog = $derived(
		this.kept &&
			this.drafts.some(
				(d) => d.provider !== '' && !this.catalog.providers.some((p) => p.id === d.provider)
			)
	);
	readonly models = $derived(this.drafts.map((d) => modelInfo(this.catalog, d)));
	/** Text correction *with the page* (#262): offered when a source has scan/PDF pages and
	 * at least one chosen model reads images. */
	readonly withPageOffered = $derived.by(
		() =>
			this.task === 'text_correction' &&
			hasPagesForCorrection(this.#files.list.flatMap((f) => (f.source ? [f.source] : []))) &&
			this.models.some((m) => readsImages(m))
	);
	get withPage(): boolean {
		return this.withPageOffered && this.drafts.some((d) => d.withPage);
	}
	set withPage(on: boolean) {
		this.drafts = this.drafts.map((d) => ({ ...d, withPage: on }));
	}
	/** The drafts with `withPage` cleared whenever page images are not offered for the current
	 * sources/models, so estimates, starts and saved pipelines never silently send page images. */
	readonly activeDrafts = $derived(
		this.withPageOffered ? this.drafts : this.drafts.map((d) => ({ ...d, withPage: false }))
	);
	/** Distinct names of the chosen models matching a test, for the notes under a choice. */
	readonly namesOf = (test: (model: ModelInfo | undefined) => boolean) => [
		...new Set(this.models.filter(test).map((model) => model?.name ?? ''))
	];
	readonly languageIgnored = $derived(this.namesOf((model) => !takesLanguage(model)));
	readonly noPrompt = $derived(this.namesOf((model) => !acceptsPrompt(model)));
	/** Where samples and line breaks apply, as the engine says. */
	readonly paged = $derived(this.rule.samples);
	readonly linesApply = $derived(this.rule.line_breaks);
	/** What the job sends for it; nothing for one page at a time, as before. */
	readonly pagesPerCall = $derived(pagesPerCallOf(this.rule, this.together, this.togetherPages));
	/** The languages chosen, none while the language is detected. */
	readonly chosenLanguages = $derived(this.languageMode === 'explicit' ? this.languages : []);
	/** Why the languages keep Start off: a model that cannot detect the language needs the
	 * languages chosen and downloaded; a translation, the language it translates into. */
	readonly languageBlocker = $derived(
		languageBlocker(this.catalog, this.models, {
			needed: this.rule.needs_language,
			chosen: this.chosenLanguages,
			missing: missingLanguageData(this.chosenLanguages)
		})
	);
	readonly languagesReady = $derived(this.languageBlocker === null);

	/** The prompt Kalamu last chose for the files; a set-up still holding it was not chosen by the
	 * researcher, and follows the files. Not state: it only remembers what was chosen. */
	#autoPreset: string | null = null;
	/** Whether records were chosen when last looked at; null until the task's prompts are read,
	 * or once a kept form or a pipeline has filled the form, which keeps the formats it has. Not
	 * state: it only remembers. */
	#recordsBefore: boolean | null = null;
	/** The spreadsheet was ticked for the records, not by the researcher. */
	#sheetForRecords = false;
	/** Raised by each task picked, so the prompts of a task picked earlier and read later are
	 * not put under the one picked since. */
	#taskTicket = 0;
	/** The set-up *Try on a few pages with two models* added, taken back with the sample. Not
	 * state: it only remembers. */
	#sampleDraft: Draft | null = null;

	/** Called while New job is set up, so its effects end with it. */
	constructor(files: JobFiles, kept: NewJobForm | null, projectId?: string) {
		this.#files = files;
		this.#projectId = projectId;
		this.mode = kept?.mode ?? 'text_extraction';
		this.youtubeAsk = kept?.youtubeAsk ?? 'transcript';
		this.languageMode = kept?.languageMode ?? 'auto';
		this.languages = kept?.languages ?? [];
		this.lineBreaks = kept?.lineBreaks ?? 'running_text';
		this.pace = kept?.pace ?? 'fast';
		this.drafts = kept?.drafts ?? [];
		this.sample = kept?.sample ?? false;
		this.samplePages = kept?.samplePages ?? 3;
		this.sampleSpread = kept?.sampleSpread ?? false;
		this.together = kept?.together ?? 'one';
		this.togetherPages = kept?.togetherPages ?? 4;
		this.formats = kept?.formats ?? [];
		this.destination = kept?.destination ?? { kind: 'beside_sources' };

		// Which kept project the files are, read again as they change and as projects are kept
		// or lifted; the answer to the last asking wins.
		$effect(() => {
			const sources = $state.snapshot(files.sources) as SourceFile[];
			void app.projects.map((p) => p.project.kept_here);
			const ticket = ++this.#keptTicket;
			if (sources.length === 0 || !app.projects.some((p) => p.project.kept_here != null)) {
				this.keptBy = null;
				return;
			}
			api
				.sourcesKeptHere(sources)
				.then((found) => {
					if (ticket === this.#keptTicket) this.keptBy = found;
				})
				.catch(() => undefined);
		});
		// From a project kept on this computer, a set-up carried from the form last left or a
		// saved pipeline that names an engine off it moves to one on it (#282), so the choices
		// shown are the ones Start accepts.
		$effect(() => {
			if (!this.kept) return;
			this.drafts.forEach((d, i) => {
				const used = this.drafts.filter((_, j) => j !== i).map((o) => `${o.provider}/${o.model}`);
				const moved = withinCatalog(this.catalog, this.rule, d, canRun, used, this.input);
				if (moved) this.drafts[i] = moved;
			});
		});
		// A set-up chosen before images were added leaves a model that cannot read them for its
		// provider's default among those that can, rather than leaving Start refused unsaid.
		$effect(() => {
			for (const d of this.drafts) {
				if (!d.model || readsInput(modelInfo(this.catalog, d), this.input)) continue;
				const next = providerDefault(this.catalog, this.rule, d.provider, this.input, canRun);
				if (next) d.model = next;
			}
		});
		// Files that are all images suggest the prompt made for images (and others the task's
		// first), in every set-up whose prompt is still Kalamu's choice; one the researcher chose
		// stays.
		// A video's prompt follows what it is asked for.
		$effect(() => {
			const next = this.#presetFor(files);
			if (next === this.#autoPreset) return;
			for (const d of this.drafts) if (d.presetId === this.#autoPreset) d.presetId = next;
			this.#autoPreset = next;
		});
		// Records are read for their table: choosing them ticks the spreadsheet, and leaving them
		// takes back that tick. A spreadsheet ticked or unticked by hand stays as it is.
		$effect(() => {
			if (this.presets.length === 0) return;
			const now = this.records;
			const before = this.#recordsBefore;
			this.#recordsBefore = now;
			if (before === null || now === before) return;
			untrack(() => {
				if (now && !this.formats.includes('xlsx') && this.rule.formats.includes('xlsx')) {
					this.formats = [...this.formats, 'xlsx'];
					this.#sheetForRecords = true;
				} else if (!now && this.#sheetForRecords) {
					this.formats = this.formats.filter((f) => f !== 'xlsx');
					this.#sheetForRecords = false;
				} else {
					this.#sheetForRecords = false;
				}
			});
		});
	}

	async loadTask(next: Mode) {
		const files = this.#files;
		if (next !== this.mode) files.setAside = null;
		this.mode = next;
		const ticket = ++this.#taskTicket;
		// Whether a model can run is known once the offline status and the keys have come: New
		// job is drawn at launch before either, and the first one waits for them, or the model
		// last started would be taken for one not downloaded (1.13.0-rc2, I12) or without its key,
		// which an offline model is given as needing none (rc3, I12), and the recommended model
		// chosen instead. Every provider is listed among the keys, so none listed is none read.
		const [listed, sets] = await Promise.all([
			api.listPresets(this.task),
			this.task === 'quick_decision' ? api.listQuestionSets().catch(() => []) : [],
			app.offline ? undefined : refreshOffline().catch(() => undefined),
			app.keys.length > 0 ? undefined : refreshKeys().catch(() => undefined)
		]);
		if (ticket !== this.#taskTicket) return;
		this.presets = listed;
		this.questionSets = sets;
		this.#autoPreset = this.#presetFor(files);
		const fresh = newDraft(this.catalog, this.rule, this.#autoPreset, canRun, [], this.input);
		// The offline model last started for the task, while it is downloaded, and the languages
		// it read when it cannot detect them, rather than the recommended model again (#379).
		const before = lastOffline(this.task);
		const draft = onLastOffline(this.catalog, this.rule, fresh, before, canRun, this.input);
		this.drafts = [draft];
		// A single saved set is the one asked; among several, the researcher chooses.
		const only = this.questionSets.length === 1 ? this.questionSets[0] : undefined;
		if (only) this.askQuestions(only);
		if (draft !== fresh && before && this.languages.length === 0) {
			const ready = before.languages.filter((code) => missingLanguageData([code]).length === 0);
			if (ready.length > 0) {
				this.languageMode = 'explicit';
				this.languages = ready;
			}
		}
		this.formats = startingFormats(this.task, this.rule, app.settings!);
		// The usual formats, before any records: the prompt chosen with them may tick the
		// spreadsheet.
		this.#recordsBefore = false;
		this.#sheetForRecords = false;
		// An analysis or a table of contents is written in one language.
		if (this.rule.answers_in_language) this.languages = this.languages.slice(0, 1);
		// A video has no folder of its own: offer the folder last chosen.
		const last = app.settings!.last_folder;
		if (this.mode === 'youtube' && this.destination.kind !== 'folder' && last) {
			this.destination = { kind: 'folder', path: last };
		}
		files.list = files.list.filter((f) => readsKind(app.rules, this.mode, f.source?.kind));
	}

	/** The prompt Kalamu chooses for the files: a video's, by what it is asked for; others' by
	 * their kind. */
	#presetFor(files: JobFiles): string | null {
		return this.mode === 'youtube'
			? youtubePreset(this.presets, this.youtubeAsk)
			: suggestedPreset(this.presets, files.list);
	}

	/** Asks a YouTube video for something else (#476): a transcript, with visual notes, a
	 * description or a summary. Another task reads its prompts, models and formats afresh; the
	 * same task only changes the prompt Kalamu chose. */
	async askVideo(ask: YoutubeAsk) {
		const before = this.task;
		this.youtubeAsk = ask;
		if (this.task !== before) await this.loadTask('youtube');
	}

	/** Fills the form from a saved pipeline; the files stay as they are. */
	async applyPipeline(p: Pipeline) {
		// A pipeline of a task a video can be asked for, applied to videos, keeps the videos and
		// asks them what its prompt asks.
		const video = this.mode === 'youtube' && videoTask(p.task);
		if (video) this.youtubeAsk = askOf(p.task, p.setups[0]?.preset_id);
		await this.loadTask(video ? 'youtube' : p.task);
		this.drafts = draftsOf(p, this.catalog);
		this.languageMode = p.settings.languages.mode;
		this.languages =
			p.settings.languages.mode === 'explicit' ? [...p.settings.languages.languages] : [];
		this.lineBreaks = p.settings.line_breaks ?? 'running_text';
		this.pace = p.settings.pace ?? 'fast';
		const sent = togetherOf(p.settings.pages_per_call);
		this.together = sent.together;
		if (sent.pages !== undefined) this.togetherPages = sent.pages;
		this.sample = p.settings.sample_pages !== null;
		this.samplePages = p.settings.sample_pages ?? this.samplePages;
		this.sampleSpread = this.sample && (p.settings.sample_spread ?? false);
		this.formats = p.formats.filter((f) => rulesFor(app.rules, p.task).formats.includes(f));
		// The pipeline's formats stand, records or not.
		this.#recordsBefore = null;
		this.#sheetForRecords = false;
		this.destination = p.destination;
		toast(this.#m.newJob.pipelineApplied(p.name));
	}

	/** Asks a saved set's questions in every set-up, kept with its name for the job's record. */
	askQuestions(saved: SavedQuestions) {
		this.drafts = asking(this.drafts, saved);
	}

	/** Reads every picture and page at `resolution`, a level the model lists. */
	readAt(resolution: string) {
		this.drafts = this.drafts.map((d) => ({ ...d, resolution }));
	}

	/** A second set-up to compare with: another model with a key, or on this computer, asked
	 * what the others are; none when no other model can be used. */
	secondDraft(): Draft | null {
		const used = this.drafts.map((d) => `${d.provider}/${d.model}`);
		const shared = this.drafts.find((d) => this.presets.some((p) => p.id === d.presetId))?.presetId;
		let next = newDraft(
			this.catalog,
			this.rule,
			shared ?? this.presets[0]?.id ?? null,
			canRun,
			used,
			this.input
		);
		if (this.drafts.some((d) => d.withPage)) next.withPage = true;
		// Compared on the same questions.
		next = askingAsFirst(next, this.drafts[0]);
		const fresh = next.model && canRun(next.provider, next.model);
		return fresh && !used.includes(`${next.provider}/${next.model}`) ? next : null;
	}

	/** Keeps the job just started's first set-up for the next job of its task when it runs on
	 * this computer, and forgets the one kept when it does not (#379). */
	rememberStarted(): void {
		const last = lastOfflineOf(this.catalog, this.drafts[0], this.chosenLanguages);
		keep(LAST_OFFLINE_KEY, { ...keptOffline(), [this.task]: last ?? undefined });
	}

	/** *Try on a few pages first* (#215): a few pages spread through each document, and with
	 * `two` a second model beside the first. */
	trySample(two: boolean) {
		this.sample = true;
		this.samplePages = SAMPLE_PAGES;
		this.sampleSpread = true;
		const second = two && this.drafts.length === 1 ? this.secondDraft() : null;
		if (second) {
			this.drafts = [...this.drafts, second];
			this.#sampleDraft = this.drafts[this.drafts.length - 1] ?? null;
		}
	}

	/** Every page again: the sample taken back, and the model it added while the researcher has
	 * left it there. */
	readEveryPage() {
		this.sample = false;
		this.sampleSpread = false;
		const added = this.#sampleDraft;
		this.#sampleDraft = null;
		if (added && this.drafts.length > 1) this.drafts = this.drafts.filter((d) => d !== added);
	}

	/** The settings shared by every set-up, as a job and a pipeline store them, at `pace`. */
	settings(pace: Pace) {
		return jobSettings({
			languageMode: this.languageMode,
			languages: this.languages,
			languagesTaken: this.languageIgnored.length < this.models.length,
			sample: this.sample,
			samplePages: this.samplePages,
			sampleSpread: this.sampleSpread,
			paged: this.paged,
			lineBreaks: this.lineBreaks,
			linesTaken: this.linesApply && this.noPrompt.length < this.models.length,
			pace,
			pagesPerCall: this.pagesPerCall
		});
	}

	/** The form as a pipeline: everything but the files. Run now, it keeps only the formats the
	 * chosen models can write, as a job does. */
	pipeline(name: string, pace: Pace, toRun = false): Pipeline {
		return formPipeline(
			{
				name,
				task: this.task,
				catalog: this.catalog,
				rule: this.rule,
				drafts: this.activeDrafts,
				settings: this.settings(pace),
				formats: this.formats,
				destination: $state.snapshot(this.destination)
			},
			toRun
		);
	}
}
