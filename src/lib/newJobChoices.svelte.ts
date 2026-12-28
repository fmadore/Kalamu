// New job's choices: the task and the engine's rules for it, the set-ups (model and prompt),
// the languages, how the text is read, the pace, the sample and the formats, as the researcher
// leaves them; filled from a task picked or a saved pipeline, and given as the settings a job
// and a pipeline store. Model selection, defaults, request building, offered formats and whether
// the set-ups can start come from Rust (`task_choices`, `resolve_setups`, #498).

import { untrack } from 'svelte';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { KeptProject } from './bindings/KeptProject.js';
import type { LineBreaks } from './bindings/LineBreaks.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { OutputDestination } from './bindings/OutputDestination.js';
import type { Pace } from './bindings/Pace.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { Preset } from './bindings/Preset.js';
import type { ResolvedSetups } from './bindings/ResolvedSetups.js';
import type { SavedQuestions } from './bindings/SavedQuestions.js';
import type { SetupBlocker } from './bindings/SetupBlocker.js';
import type { SetupRequest } from './bindings/SetupRequest.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Task } from './bindings/Task.js';
import type { TaskChoices } from './bindings/TaskChoices.js';
import { modelNameOf, staysHere } from './catalogText.js';
import { messages } from './i18n/index.js';
import { isKept } from './keptHere.js';
import { languageBlocker, takesLanguage } from './languages.js';
import {
	askOf,
	draftsOf,
	formPipeline,
	hasPagesForCorrection,
	jobSettings,
	type Mode,
	pagesPerCallOf,
	promptsOf,
	readsKind,
	readsReferences,
	rulesFor,
	suggestedPreset,
	taskOf,
	togetherOf,
	type Together,
	videoTask,
	type YoutubeAsk,
	youtubePreset
} from './newJob.js';
import type { NewJobForm } from './newJobForm.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import {
	acceptsPrompt,
	type Draft,
	type LastOffline,
	lastOfflineOf,
	modelInfo,
	readLastOffline,
	readsImages
} from './newJobModels.js';
import { asking, askingAsFirst, startingFormats } from './newJobQuestions.js';
import { SAMPLE_PAGES } from './newJobSample.js';
import {
	allRecords,
	BIBLIOGRAPHY_FORMATS,
	isBibliography,
	readingRule,
	suitedFormats,
	withoutReferences
} from './records.js';
import { missingLanguageData } from './readiness.js';
import { app, refreshKeys, refreshOffline } from './state.svelte.js';
import { toast } from './toast.svelte.js';
import { keep, recall } from './stored.js';
import { emptyChoices, emptyResolved } from './taskChoices.svelte.js';
import { api } from './tauri.js';
import { YOUTUBE_LINK } from './youtube.js';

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

function sameDraftChoice(a: Draft, b: Draft): boolean {
	return (
		a.provider === b.provider &&
		a.model === b.model &&
		a.mergeProvider === b.mergeProvider &&
		a.mergeModel === b.mergeModel
	);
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
	/** Extra input requirements beyond the files (YouTube mode before links are added). */
	readonly extraNeeds = $derived(this.mode === 'youtube' ? [YOUTUBE_LINK] : []);
	/** Offered providers, models, defaults and next fresh choice from Rust (`task_choices`, #498). */
	taskChoices = $state<TaskChoices>(emptyChoices());
	/** Resolved requests, offered formats and what keeps the set-ups from starting, from Rust
	 * (`resolve_setups`, #498). */
	resolved = $state<ResolvedSetups>(emptyResolved());
	/** What `resolved` was asked of, of what decides whether the set-ups can start. */
	#resolvedFor = $state('');
	/** What every model must read, as Rust settled it (`task_choices.needs`). */
	readonly input = $derived(this.taskChoices.needs.length > 0 ? this.taskChoices.needs : undefined);
	/** Resolved `SetupRequest`s matching `activeDrafts`, for live cost estimation. */
	readonly requests = $derived<SetupRequest[]>(
		this.resolved.requests.filter((r) => Boolean(r.model))
	);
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
	/** Export formats offered for the current set-ups and sources, from Rust. */
	readonly offeredFormats = $derived(
		this.resolved.offered_formats.length > 0 || this.drafts.length > 0
			? this.resolved.offered_formats
			: withoutReferences(this.rule.formats)
	);
	/** The models chosen that do not report where their text sits on the page, by name, while
	 * formats that need it are offered for the others, from Rust. */
	readonly unplaced = $derived(
		this.resolved.unplaced.flatMap((i) => {
			const d = this.resolved.setups[i];
			return d ? [modelNameOf(this.catalog, d.provider, d.model)] : [];
		})
	);
	/** Records chosen in every set-up: one row per entry, read page by page. */
	readonly records = $derived(this.task === 'analysis' && allRecords(this.schemas));
	/** Every set-up reads the works a publication cites (#664): only the pages of its
	 * bibliography need be read, each with the page before. */
	readonly bibliography = $derived(this.records && this.schemas.every(isBibliography));
	/** The sources whose pages can be chosen, by their ids, as Rust said of them. */
	pagedIds = $state.raw<ReadonlySet<string>>(new Set());
	/** The formats those prompts are read in, beside the usual ones: none but for rows. */
	readonly suited = $derived(this.task === 'analysis' ? suitedFormats(this.schemas) : []);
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
	#choicesTicket = 0;
	#resolveTicket = 0;
	/** Opened from a project kept on this computer, or given a kept project's files, only the
	 * engines on it are offered. */
	readonly kept = $derived(isKept(app.projects, this.#projectId) || this.keptBy !== null);
	readonly catalog = $derived(app.catalog!);
	/** A set-up names an engine off this computer while the project is kept on it (before Rust
	 * has moved it onto one that is), which Start refuses and says why. */
	readonly offCatalog = $derived(
		this.kept && this.drafts.some((d) => d.provider !== '' && !staysHere(this.catalog, d.provider))
	);
	/** What of the form decides whether its set-ups can start: the task, the files' kinds, the
	 * models and whether speakers are labelled. A name or a word typed changes none of it, so the
	 * answer held stays the one shown. */
	readonly #startKey = $derived.by(() =>
		JSON.stringify([
			this.task,
			this.kept,
			this.extraNeeds,
			this.#files.sources.map((s) => s.kind),
			this.drafts.map((d) => [d.provider, d.model, d.mergeProvider, d.mergeModel, d.diarize])
		])
	);
	/** Rust's answer is about the set-ups as they stand, not about ones chosen before. */
	readonly #answered = $derived(this.#resolvedFor === this.#startKey);
	/** Every set-up can start, as Rust said of them as they stand: a model chosen that can run
	 * now and reads the files, and what it needs downloaded. Off while a changed choice waits
	 * for its answer, so an earlier answer never starts a job. */
	readonly setupsReady = $derived(this.#answered && this.resolved.ready);
	/** What keeps the set-ups from starting, each with its set-up's place. */
	readonly blockers = $derived<SetupBlocker[]>(this.#answered ? this.resolved.blockers : []);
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
	/** The formats the prompts chosen are read in, when last looked at; null until the task's
	 * prompts are read, or once a kept form or a pipeline has filled the form, which keeps the
	 * formats it has. Not state: it only remembers. */
	#suitedBefore: ExportFormat[] | null = null;
	/** Those of them ticked for the prompt, not by the researcher. */
	#tickedForPrompt: ExportFormat[] = [];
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
			const sources = files.plain;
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
		// Offered providers, models, provider defaults and next fresh choice from Rust (#498),
		// asked only when task, source kinds, kept-here, chosen model keys, keys, offline downloads
		// or catalogue change — never as the researcher types.
		$effect(() => {
			const task = this.task;
			const sources = files.plain;
			const needs = this.extraNeeds;
			const keptHere = this.kept;
			const used = this.drafts.map((d) => `${d.provider}/${d.model}`);
			const shared = this.drafts.find((d) =>
				this.presets.some((p) => p.id === d.presetId)
			)?.presetId;
			const presetId = shared ?? this.presets[0]?.id ?? null;
			void [app.keys, app.offline, app.catalog];
			const ticket = ++this.#choicesTicket;
			api
				.taskChoices({
					task,
					sources,
					needs,
					kept_here: keptHere,
					used,
					preset_id: presetId ?? undefined
				})
				.then((found) => {
					if (ticket === this.#choicesTicket) this.taskChoices = found;
				})
				.catch(() => undefined);
		});
		// Keeps set-ups within the allowed catalogue (for kept-here projects, #282) and input
		// requirements (when images/PDFs are added), and keeps `requests` + `offeredFormats` in
		// sync with Rust (`resolve_setups`, #498).
		$effect(() => {
			const task = this.task;
			const setups = $state.snapshot(this.activeDrafts) as Draft[];
			const sources = files.plain;
			const needs = this.extraNeeds;
			const keptHere = this.kept;
			void [app.keys, app.offline, app.catalog];
			const asked = untrack(() => this.#startKey);
			const ticket = ++this.#resolveTicket;
			if (setups.length === 0) {
				this.resolved = {
					...emptyResolved(),
					offered_formats: withoutReferences(this.rule.formats)
				};
				this.#resolvedFor = asked;
				return;
			}
			api
				.resolveSetups({
					task,
					setups,
					sources,
					needs,
					kept_here: keptHere
				})
				.then((found) => {
					if (ticket !== this.#resolveTicket) return;
					this.resolved = found;
					// The same set while it says the same: the sources are made again from it.
					const paged = found.paged.flatMap((i) => sources[i]?.id ?? []);
					if (paged.join() !== [...this.pagedIds].join()) this.pagedIds = new Set(paged);
					this.#resolvedFor = asked;
					if (
						found.setups.length === this.drafts.length &&
						found.setups.some((s, i) => !sameDraftChoice(s, this.drafts[i]))
					) {
						this.drafts = found.setups.map((s, i) =>
							sameDraftChoice(s, this.drafts[i]) ? this.drafts[i] : s
						);
					}
				})
				.catch(() => undefined);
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
		// Rows are read in a spreadsheet, and a bibliography in the file reference managers read
		// too: choosing such a prompt ticks its formats, and leaving it takes back those ticks. A
		// format ticked or unticked by hand stays as it is.
		$effect(() => {
			if (this.presets.length === 0) return;
			const now = this.suited;
			const before = this.#suitedBefore;
			this.#suitedBefore = now;
			if (before === null || now.join() === before.join()) return;
			untrack(() => {
				const kept = this.#tickedForPrompt.filter((f) => now.includes(f));
				const left = this.#tickedForPrompt.filter((f) => !now.includes(f));
				const added = now.filter(
					(f) => !before.includes(f) && !this.formats.includes(f) && this.rule.formats.includes(f)
				);
				if (left.length + added.length > 0) {
					this.formats = [...this.formats.filter((f) => !left.includes(f)), ...added];
				}
				this.#tickedForPrompt = [...kept, ...added];
			});
		});
	}

	async loadTask(next: Mode) {
		const files = this.#files;
		if (next !== this.mode) files.setAside = null;
		this.mode = next;
		const ticket = ++this.#taskTicket;
		const [listed, sets] = await Promise.all([
			api.listPresets(this.task),
			this.task === 'quick_decision' ? api.listQuestionSets().catch(() => []) : [],
			app.offline ? undefined : refreshOffline().catch(() => undefined),
			app.keys.length > 0 ? undefined : refreshKeys().catch(() => undefined)
		]);
		if (ticket !== this.#taskTicket) return;
		this.presets = promptsOf(this.mode, listed);
		this.questionSets = sets;
		this.#autoPreset = this.#presetFor(files);
		const before = lastOffline(this.task);
		const keptFiles = files.list.filter((f) => readsKind(app.rules, this.mode, f.source?.kind));
		const sources = keptFiles.flatMap((f) => (f.source ? [$state.snapshot(f.source)] : []));
		const found = await api.taskChoices({
			task: this.task,
			sources,
			needs: this.extraNeeds,
			kept_here: this.kept,
			used: [],
			preset_id: this.#autoPreset ?? undefined,
			last_offline: before ? { provider: before.provider, model: before.model } : undefined
		});
		if (ticket !== this.#taskTicket) return;
		this.taskChoices = found;
		// A glossary typed while the answers were awaited is kept.
		const glossary = this.task === 'translation' ? this.drafts[0]?.glossary : undefined;
		this.drafts = [glossary ? { ...found.first_choice, glossary } : found.first_choice];
		// A single saved set is the one asked; among several, the researcher chooses.
		const only = this.questionSets.length === 1 ? this.questionSets[0] : undefined;
		if (only) this.askQuestions(only);
		if (found.used_last_offline && before && this.languages.length === 0) {
			const ready = before.languages.filter((code) => missingLanguageData([code]).length === 0);
			if (ready.length > 0) {
				this.languageMode = 'explicit';
				this.languages = ready;
			}
		}
		// The usual formats, before any prompt: the one chosen with them may tick its own. The works
		// publications cite are read in theirs alone.
		this.formats =
			this.mode === 'references'
				? [...BIBLIOGRAPHY_FORMATS]
				: startingFormats(this.task, this.rule, app.settings!);
		this.#suitedBefore = this.mode === 'references' ? null : [];
		this.#tickedForPrompt = [];
		// An analysis or a table of contents is written in one language.
		if (this.rule.answers_in_language) this.languages = this.languages.slice(0, 1);
		// A video has no folder of its own: offer the folder last chosen.
		const last = app.settings!.last_folder;
		if (this.mode === 'youtube' && this.destination.kind !== 'folder' && last) {
			this.destination = { kind: 'folder', path: last };
		}
		files.list = keptFiles;
	}

	/** Reads the task's prompts again, as a form left here earlier needs once it is opened. */
	async loadPrompts() {
		const listed = await api.listPresets(this.task);
		this.presets = promptsOf(this.mode, listed);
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

	/** Fills the form from a pipeline, a saved one or a job's set-up, and says so; the files stay
	 * as they are. */
	async applyPipeline(p: Pipeline, said = this.#m.newJob.pipelineApplied(p.name)) {
		// A pipeline of a task a video can be asked for, applied to videos, keeps the videos and
		// asks them what its prompt asks.
		const video = this.mode === 'youtube' && videoTask(p.task);
		if (video) this.youtubeAsk = askOf(p.task, p.setups[0]?.preset_id);
		const references =
			p.task === 'analysis' && !video && readsReferences(p, await api.listPresets(p.task));
		await this.loadTask(video ? 'youtube' : references ? 'references' : p.task);
		this.drafts = draftsOf(p);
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
		// The pipeline's formats stand, whatever its prompt.
		this.#suitedBefore = null;
		this.#tickedForPrompt = [];
		this.destination = p.destination;
		toast(said);
	}

	/** Asks a saved set's questions in every set-up, kept with its name for the job's record. */
	askQuestions(saved: SavedQuestions) {
		this.drafts = asking(this.drafts, saved);
	}

	/** Reads every picture and page at `resolution`, a level the model lists. */
	readAt(resolution: string) {
		this.drafts = this.drafts.map((d) => ({ ...d, resolution }));
	}

	/** A second set-up to compare with, from Rust's latest `taskChoices`: another model with a
	 * key (or on this computer), asked what the others are; none when no other model can be used. */
	secondDraft(): Draft | null {
		if (!this.taskChoices.first_choice_fresh) return null;
		const shared = this.drafts.find((d) => this.presets.some((p) => p.id === d.presetId))?.presetId;
		let next: Draft = {
			...$state.snapshot(this.taskChoices.first_choice),
			presetId: shared ?? this.presets[0]?.id ?? null
		};
		if (this.drafts.some((d) => d.withPage)) next.withPage = true;
		// Compared on the same questions.
		return askingAsFirst(next, this.drafts[0]);
	}

	/** Adds another set-up to compare with, asking Rust directly so rapid clicks pick distinct
	 * models. */
	async addSetup(): Promise<void> {
		const used = this.drafts.map((d) => `${d.provider}/${d.model}`);
		const shared = this.drafts.find((d) => this.presets.some((p) => p.id === d.presetId))?.presetId;
		const found = await api.taskChoices({
			task: this.task,
			sources: this.#files.plain,
			needs: this.extraNeeds,
			kept_here: this.kept,
			used,
			preset_id: shared ?? this.presets[0]?.id ?? undefined
		});
		let next: Draft = { ...found.first_choice };
		if (this.drafts.some((d) => d.withPage)) next.withPage = true;
		next = askingAsFirst(next, this.drafts[0]);
		this.drafts = [...this.drafts, next];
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

	/** Resolves the current set-ups through Rust (`resolve_setups`), for starting a job or saving
	 * a pipeline. Pass `sources = null` when saving a pipeline (whose files come later). */
	resolve(sources: SourceFile[] | null): Promise<ResolvedSetups> {
		return api.resolveSetups({
			task: this.task,
			setups: $state.snapshot(this.activeDrafts) as Draft[],
			sources: sources === null ? undefined : ($state.snapshot(sources) as SourceFile[]),
			needs: this.extraNeeds,
			kept_here: this.kept
		});
	}

	/** The form as a pipeline: everything but the files. Run now, it keeps only the formats the
	 * chosen models can write, as a job does. */
	async pipeline(name: string, pace: Pace, toRun = false): Promise<Pipeline> {
		const res = await this.resolve(null);
		return formPipeline(
			{
				name,
				task: this.task,
				setups: res.requests,
				settings: this.settings(pace),
				formats: this.formats,
				offeredFormats: res.offered_formats,
				destination: $state.snapshot(this.destination)
			},
			toRun
		);
	}
}
