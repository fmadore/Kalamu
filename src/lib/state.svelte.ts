// What the whole interface shares: the current view, the catalogue, keys, settings, the job list,
// and live progress built from the engine's events. Components read it; only the functions
// here change it.

import type { AppInfo } from './bindings/AppInfo.js';
import type { Catalog } from './bindings/Catalog.js';
import type { TaskRules } from './bindings/TaskRules.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { KeyStatus } from './bindings/KeyStatus.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import type { PieceStatus } from './bindings/PieceStatus.js';
import type { ModelLoad } from './bindings/ModelLoad.js';
import type { QueueItem } from './bindings/QueueItem.js';
import type { Release } from './bindings/Release.js';
import type { ProgressEvent } from './bindings/ProgressEvent.js';
import type { Settings } from './bindings/Settings.js';
import type { ShellLabels } from './bindings/ShellLabels.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { StepState } from './bindings/StepState.js';
import type { Task } from './bindings/Task.js';
import type { Term } from './glossary.js';
import type { Example } from './workflows.js';
import type { QueueFilter } from './queue.js';
import { SvelteSet } from 'svelte/reactivity';
import { leaving, samePlace } from './history.js';
import { messages, resolveLocale, setLocale, type Locale } from './i18n/index.js';
import { ask } from './dialogs.js';
import { describeError } from './errors.js';
import { api, openUrl } from './tauri.js';

/** A project New job was opened from: the job it starts is tied to the project's documents. */
export interface FromProject {
	id: string;
	name: string;
	/** The collection shown, which new documents join. */
	collectionId?: string;
}

/** A match chosen in a project's search: the review opens on its piece with the words
 * searched, and goes to it. */
export interface ReviewFind {
	query: string;
	setupId: string;
	/** The piece it is in, as the review numbers them. */
	index: number;
	/** Which match it is in that piece's text, from 0. */
	nth: number;
	/** For an answer, its field's key. */
	field?: string | null;
	/** For a table of contents' entry, its place in the table, from 1. */
	entry?: number | null;
}

export type View =
	| {
			name: 'new';
			task?: Task;
			paths?: string[];
			/** Sources already read: text frozen from an earlier job's corrected results. */
			sources?: SourceFile[];
			project?: FromProject;
	  }
	| {
			name: 'projects';
			projectId?: string;
			collectionId?: string;
			documentId?: string;
			/** The pane the project shows; when not given, the one it was left on. */
			pane?: ProjectPane;
			/** Documents chosen in the table, for the list of what to check. */
			selection?: string[];
	  }
	| { name: 'jobs'; jobId?: string }
	/** Every job in a table, found, filtered and sorted. */
	| { name: 'allJobs' }
	| {
			name: 'review';
			jobId: string;
			sourceId: string;
			/** The piece to open on, from 0. */
			index?: number;
			/** The set-up to show, an item's from the list of what to check: shown first, as the
			 * text read or the answers corrected, the others compared with it. */
			setupId?: string;
			find?: ReviewFind;
			/** For a recording, the moment to play from, in milliseconds on its clock: where a
			 * quotation of an interview analysis was said. */
			at?: number;
	  }
	| {
			name: 'workflows';
			/** A saved workflow to edit, or `new` for a blank one. */
			workflowId?: string;
			/** A ready-made example to start a new one from. */
			example?: Example;
			runId?: string;
			/** Files chosen elsewhere (a project's selection) to run a workflow on. */
			paths?: string[];
			/** Text frozen from earlier jobs' results, to run a workflow on. */
			sources?: SourceFile[];
			project?: FromProject;
	  }
	| {
			name: 'prompts';
			presetId?: string;
			/** The question sets' tab, a set open in it when one is named. */
			tab?: 'prompts' | 'questions';
			questionSetId?: string;
	  }
	| {
			name: 'settings';
			tab?: SettingsTab;
			/** Languages New job asked for whose data is not downloaded: Settings offers them at once. */
			languages?: string[];
	  }
	| { name: 'glossary'; term?: Term | 'formats' };

/** The panes of a project, down its side. */
export type ProjectPane =
	'documents' | 'search' | 'map' | 'queue' | 'dictionary' | 'themes' | 'activity';

/** The sections of Settings, each a tab. */
export type SettingsTab =
	'keys' | 'offline' | 'servers' | 'general' | 'storage' | 'spending' | 'about';

/** The list of what to check a review was opened from: the items shown, the one open, and how
 * the list was set, so stepping on and going back keep it as it was. */
export interface QueueTrail {
	projectId: string;
	/** A collection's id, `selection`, or empty for the whole project. */
	scope: string;
	selection: string[];
	filter: QueueFilter;
	items: QueueItem[];
	at: number;
}

export interface LivePiece {
	status: PieceStatus;
	error: string | null;
}

/** Progress of one job as events arrive, keyed `setup/source/index`. */
export interface LiveJob {
	pieces: Record<string, LivePiece>;
	spent: number;
	/** The start of the latest piece's text as the engine reported it: the model's. */
	preview: string | null;
	/** That piece, for the job page to read it again as the researcher left it (#386). */
	previewOf: { setupId: string; sourceId: string; index: number } | null;
	written: string[];
	problems: string[];
	/** Batches with the provider in economy mode, by set-up: size, answers so far, due time. */
	batches: Record<string, { pieces: number; finished: number; dueBy: number }>;
	/** How each model of a server is running, as the server said once it was loaded (#375),
	 * by `provider/model`. */
	loads: Record<string, ModelLoad>;
	/** Paused, by the researcher or by Kalamu, while the pieces in flight finish (#388): Pause
	 * pressed again stops them at once. */
	pausing: boolean;
}

// The catalogue, the task rules, the jobs and the projects are large, read often, and replaced
// whole by each reading from the shell, never changed in place: they are kept raw, not proxied
// property by property, and `app` reaches them through accessors.
let catalog = $state.raw<Catalog | null>(null);
let rules = $state.raw<TaskRules[]>([]);
let jobs = $state.raw<JobSummary[]>([]);
let projects = $state.raw<ProjectSummary[]>([]);

export const app = $state({
	view: { name: 'new' } as View,
	info: null as AppInfo | null,
	get catalog(): Catalog | null {
		return catalog;
	},
	set catalog(value: Catalog | null) {
		catalog = value;
	},
	/** Which sources, models and formats suit each task, from the engine. */
	get rules(): TaskRules[] {
		return rules;
	},
	set rules(value: TaskRules[]) {
		rules = value;
	},
	keys: [] as KeyStatus[],
	offline: null as OfflineStatus | null,
	/** A release newer than this copy, as the model list names it; never in a store's copy. */
	release: null as Release | null,
	settings: null as Settings | null,
	get jobs(): JobSummary[] {
		return jobs;
	},
	set jobs(value: JobSummary[]) {
		jobs = value;
	},
	/** The projects, for the sidebar's list of them. */
	get projects(): ProjectSummary[] {
		return projects;
	},
	set projects(value: ProjectSummary[]) {
		projects = value;
	},
	live: {} as Record<string, LiveJob>,
	/** Raised whenever a workflow run changes, so its views read it again. */
	runs: 0,
	/** Jobs of workflow steps that wait for the researcher: checked, or pages not read. */
	waiting: {} as Record<string, { runId: string; step: number; state: StepState }>,
	/** The list of what to check the review was opened from, if it was. */
	queue: null as QueueTrail | null,
	closeRequested: false,
	toast: null as string | null,
	/** A failure shown until the researcher dismisses it, numbered so the same one shown again
	 * is read out again. */
	toastError: null as { text: string; n: number } | null,
	/** What the toast offers to do about what it says, such as undoing it. */
	toastAction: null as ToastAction | null,
	/** Whether files are being dragged over the window, for the screen that takes them to show
	 * it will. */
	filesOver: false,
	/** The screen on view that takes files dropped on the window, and what it does with them. */
	dropTarget: null as { id: number; label: string } | null,
	/** The interface language in use; the screens are drawn again when it changes. */
	locale: 'en' as Locale
});

let dialogs = 0;

/** A dialog opened over the window: until it closes, the window's own shortcuts wait. */
export function holdShortcuts(): () => void {
	dialogs++;
	return () => {
		dialogs--;
	};
}

/** Whether a dialog is open, so a shortcut of the screen behind it does nothing. */
export function shortcutsHeld(): boolean {
	return dialogs > 0;
}

/** Work on screen that is not saved yet: a correction, a prompt, a workflow. */
export interface Draft {
	/** Whether it differs from what was opened. */
	dirty: () => boolean;
	/** Drops it, once the researcher has agreed to. */
	discard: () => void;
}

/** Reactive, so that whether any holds changes is followed as drafts come and go. */
const drafts = new SvelteSet<Draft>();
let asking: Promise<boolean> | null = null;

/** Keeps a draft from being dropped unasked while it is on screen; the function returned lets
 * it go, for a component to call as it unmounts. */
export function guardDraft(draft: Draft): () => void {
	drafts.add(draft);
	return () => {
		drafts.delete(draft);
	};
}

/** Whether a draft on screen holds changes. Read in an effect, it follows them as they are
 * typed, for the shell to ask before the window closes or the app quits (`set_draft_open`). */
export function draftHeld(): boolean {
	return [...drafts].some((d) => d.dirty());
}

/** Does `then` at once when no draft holds changes; otherwise asks first, and drops the drafts
 * before doing it only if the researcher agrees. Leaving the screen and turning to another
 * piece in it both go through here, and so does closing the window or quitting, so no way out
 * loses a draft silently. */
export function leaveThen(then: () => void): void {
	const dirty = [...drafts].filter((d) => d.dirty());
	if (dirty.length === 0) {
		then();
		return;
	}
	const m = messages();
	// A second way out tried while the question is up waits for the same answer.
	asking ??= ask(m.common.unsaved, { ok: m.common.discardChanges, cancel: m.common.keepEditing })
		.catch(() => false)
		.finally(() => (asking = null));
	void asking.then((discard) => {
		if (!discard) return;
		dirty.forEach((d) => d.discard());
		then();
	});
}

/** The screens left, to go back through; see `history.ts`. */
let past = $state<View[]>([]);
/** Where the work area was scrolled to on each screen left, beside `past`, so going back from a
 * review finds the list it was opened from where it was left (#388: Search's results, back from a
 * quotation's review). Any other screen gone back to starts at its top, as one opened does. */
let pastScroll: number[] = [];
/** How the window reads its work area's scroll; nothing until it says. */
let scrollOf: () => number = () => 0;
/** The scroll of the screen just gone back to, until the window takes it. */
let returnScroll: number | null = null;

/** Says how the window reads its work area's scroll, for a screen left to keep its place. */
export function readScrollWith(read: () => number): void {
	scrollOf = read;
}

/** The scroll the screen just gone back to had when it was left, once; null after `go`. */
export function takeReturnScroll(): number | null {
	const top = returnScroll;
	returnScroll = null;
	return top;
}

let dropTargets = 0;

/** Says that the screen on view takes files dropped on the window, and what for (`label`), so
 * the window shows it while files are dragged over it; the function returned stops, for a
 * component to call as it unmounts. */
export function takeFiles(label: string): () => void {
	const id = ++dropTargets;
	app.dropTarget = { id, label };
	return () => {
		if (app.dropTarget?.id === id) app.dropTarget = null;
	};
}

/** Opens a screen, the one left kept to come back to; with `replace`, in its place, as stepping
 * through a list of what to check does, so Back returns to the list. */
export function go(view: View, { replace = false } = {}): void {
	leaveThen(() => {
		if (!replace) {
			const next = leaving(past, $state.snapshot(app.view) as View, view);
			if (next !== past) pastScroll = [...pastScroll, scrollOf()].slice(-next.length);
			past = next;
		}
		returnScroll = null;
		app.view = view;
	});
}

/** Which screen a view is, and of which project or job: the same as a project's pane, a
 * document opened in it or a review's page changes, another when the researcher goes to another
 * screen or another project's or job's. */
export function screenOf(view: View): string {
	const v = view as { name: string; projectId?: string; jobId?: string; sourceId?: string };
	return [v.name, v.projectId ?? '', v.jobId ?? '', v.sourceId ?? ''].join('\u0000');
}

/** Sets what the screen on view shows, as it changes inside it (a project's pane), so that
 * coming back to it shows the same; nothing is added to go back through. */
export function settle(view: View): void {
	app.view = view;
}

/** Whether there is a screen to go back to. */
export function canGoBack(): boolean {
	return past.length > 0;
}

/** The screen Back returns to, if any: for a Back button that names it. */
export function previousView(): View | undefined {
	return past[past.length - 1];
}

/** Goes back to the screen left last, as it was left. */
export function back(): void {
	if (past.length === 0) return;
	leaveThen(() => {
		const previous = past[past.length - 1];
		past = past.slice(0, -1);
		returnScroll = app.view.name === 'review' ? (pastScroll.at(-1) ?? null) : null;
		pastScroll = pastScroll.slice(0, -1);
		app.view = previous;
	});
}

/** Goes to `view` by going back, when that is where the screen was opened from, so it comes
 * back as it was left; otherwise opens it. For a link that names where it goes. */
export function returnTo(view: View): void {
	const previous = past[past.length - 1];
	if (previous && samePlace(previous, view)) back();
	else go(view);
}

/** Puts the interface in the language the settings ask for, the tray menu and the
 * notifications included. */
export function applyLanguage(): void {
	const locale = resolveLocale(
		app.settings?.language ?? 'system',
		app.info?.system_languages ?? []
	);
	setLocale(locale);
	app.locale = locale;
	void api.setShellLabels(shellLabels()).catch(() => undefined);
}

/** The words the app shows outside the window: the tray menu, and the notification when a job
 * finishes. The app fills in the numbers and names itself from the engine, so they stay right
 * while the window is hidden, when the webview's timers are slowed; the placeholders in braces
 * are its to fill. */
export function shellLabels(): ShellLabels {
	const m = messages();
	return {
		tray: {
			open: m.tray.open,
			pause: m.tray.pause,
			quit: m.tray.quit,
			quit_pausing: m.tray.quitPausing,
			idle: m.tray.idle,
			running_one: m.tray.runningOne('{percent}'),
			running_many: m.tray.runningMany('{jobs}', '{percent}'),
			tooltip: `${m.app.name}${m.common.colon} {status}`
		},
		notice: {
			title: m.app.name,
			body: `{job}${m.common.colon} {state}`,
			statuses: {
				pending: m.status.pending,
				running: m.status.running,
				paused: m.status.paused,
				interrupted: m.status.interrupted,
				completed: m.status.completed,
				completed_with_errors: m.status.completed_with_errors,
				cancelled: m.status.cancelled
			},
			review: m.workflows.notify.review,
			attention: m.workflows.notify.attention
		}
	};
}

export function hasKey(provider: string): boolean {
	return app.keys.some((k) => k.provider === provider && k.saved);
}

/** The projects as the sidebar lists them; left as they were when they cannot be read. */
export async function refreshProjects(): Promise<void> {
	app.projects = await api.listProjects().catch(() => app.projects);
}

export async function refreshJobs(): Promise<void> {
	app.jobs = await api.listJobs();
}

/** Which workflow steps wait for the researcher, for the job list, the job's page and review. */
export async function refreshWaiting(): Promise<void> {
	const runs = await api.listRuns().catch(() => []);
	const waiting: typeof app.waiting = {};
	for (const { run, steps } of runs) {
		steps.forEach((s, step) => {
			if (s.job && s.needs_you) {
				waiting[s.job.id] = { runId: run.id, step, state: s.state };
			}
		});
	}
	app.waiting = waiting;
}

/** A run changed: the views that show it read it again. */
function runsChanged(): void {
	app.runs++;
	void refreshWaiting();
}

export async function refreshKeys(): Promise<void> {
	app.keys = await api.keyStatus();
}

export async function refreshOffline(): Promise<void> {
	app.offline = await api.offlineStatus();
}

/**
 * Whether something installed on this computer can run a job without a key: a Whisper model
 * this processor can run, Tesseract's language data, or an OCR vision, language or decision
 * model with the program that runs it. The search by meaning's model alone does not count: it runs no job.
 */
export function canWorkOffline(): boolean {
	const o = app.offline;
	if (!o) return false;
	const any = (list: { installed: boolean }[]) => list.some((s) => s.installed);
	return (
		(o.missing_cpu.length === 0 && any(o.models)) ||
		(o.missing_cpu.length === 0 && o.cohere_engine && any(o.cohere_models)) ||
		any(o.language_data) ||
		(o.ocr_engine && any(o.ocr_models)) ||
		(o.llm_engine && any(o.llm_models)) ||
		(o.decision_engine && any(o.decision_models))
	);
}

/** Whether Kalamu can work yet: a key saved for a provider, or something installed offline.
 * Until then it opens on Settings, with a welcome there. */
export function readyToWork(): boolean {
	return app.keys.some((k) => k.saved) || canWorkOffline();
}

/** The release the model list names, if newer than this copy; kept as it was when it cannot be
 * asked. Only an https page is ever offered as its link. */
export async function refreshRelease(): Promise<void> {
	const release = await api.newerRelease().catch(() => app.release);
	app.release = release?.url.startsWith('https://') ? release : null;
}

/**
 * Whether a model can run now: always for cloud models, once downloaded for offline ones. An
 * offline engine built into the app (Tesseract) has nothing of its own to download; its
 * language data is checked by `missingLanguageData`.
 */
export function isInstalled(provider: string, model: string): boolean {
	if (!app.catalog?.providers.find((p) => p.id === provider)?.local) return true;
	const status = [
		...(app.offline?.models ?? []),
		...(app.offline?.cohere_models ?? []),
		...(app.offline?.ocr_models ?? []),
		...(app.offline?.llm_models ?? []),
		...(app.offline?.decision_models ?? []),
		...(app.offline?.embedding_models ?? [])
	].find((m) => m.id === model);
	return status ? status.installed : app.offline !== null;
}

/** Whether the offline speaker-labelling models shared by Whisper and Cohere Transcribe 2 are
 * downloaded on this computer. */
export function isDiarisationInstalled(): boolean {
	const list = app.offline?.diarisation_models ?? [];
	return list.length > 0 && list.some((m) => m.installed);
}

/** Whether a transcription set-up asks for offline speaker labelling whose models are not yet
 * downloaded on this computer. */
export function needsLocalDiarisation(provider: string, diarize: boolean): boolean {
	if (!diarize) return false;
	if (!app.catalog?.providers.find((p) => p.id === provider)?.local) return false;
	return !isDiarisationInstalled();
}

/**
 * Whether a model can be chosen to run now: its provider's key is saved (or it needs none), and,
 * for an offline model, it is downloaded. What New job and the other forms start from (#379).
 */
export function canRun(provider: string, model: string): boolean {
	return hasKey(provider) && isInstalled(provider, model);
}

/** The languages a download of language data reads, by its id (`tesseract-fra`); `null` for an
 * id that is not language data. */
export function languageDataOf(id: string): string[] | null {
	return app.offline?.language_data.find((d) => d.id === id)?.languages ?? null;
}

/**
 * For an offline OCR model, the seconds a page has taken on this computer, rounded, or `null`
 * before it has read any; `undefined` for any other model.
 */
export function secondsPerPage(model: string): number | null | undefined {
	if (!app.offline?.ocr_models.some((s) => s.id === model)) return undefined;
	const seconds = app.offline.ocr_seconds_per_page[model];
	return seconds === undefined ? null : Math.max(1, Math.round(seconds));
}

/** Whether an offline OCR model's next page uses the graphics processor, wholly or in part. */
export function onGraphics(model: string): boolean {
	return (app.offline?.ocr_devices[model] ?? 'cpu') !== 'cpu';
}

/** The chosen languages whose language data, for an engine that needs it, is not downloaded. */
export function missingLanguageData(codes: string[]): string[] {
	const data = app.offline?.language_data ?? [];
	return codes.filter((code) => {
		const file = data.find((d) => d.languages.includes(code));
		return file !== undefined && !file.installed;
	});
}

export function liveJob(id: string): LiveJob {
	if (!app.live[id]) {
		app.live[id] = {
			pieces: {},
			spent: 0,
			preview: null,
			previewOf: null,
			written: [],
			problems: [],
			batches: {},
			loads: {},
			pausing: false
		};
	}
	return app.live[id];
}

/** Lets go of what was followed of jobs deleted: no screen shows them any more. */
export function forgetJobs(ids: string[]): void {
	for (const id of ids) delete app.live[id];
}

let refreshTimer: ReturnType<typeof setTimeout> | null = null;

/** Refresh the job list at most every half second while events stream in. */
function scheduleRefresh(): void {
	if (refreshTimer) return;
	refreshTimer = setTimeout(() => {
		refreshTimer = null;
		void refreshJobs().catch(sayFailure);
	}, 500);
}

export function applyProgress(event: ProgressEvent): void {
	if (event.type === 'run_changed') {
		runsChanged();
		return;
	}
	const live = liveJob(event.job_id);
	switch (event.type) {
		case 'step_started':
			runsChanged();
			scheduleRefresh();
			break;
		case 'job_started':
			live.pausing = false;
			scheduleRefresh();
			break;
		case 'source_prepared':
			scheduleRefresh();
			break;
		case 'job_pausing':
			live.pausing = true;
			break;
		case 'piece_updated':
			live.pieces[`${event.setup_id}/${event.source_id}/${event.index}`] = {
				status: event.status,
				error: event.error
			};
			if (event.preview) {
				live.preview = event.preview;
				live.previewOf = {
					setupId: event.setup_id,
					sourceId: event.source_id,
					index: event.index
				};
			}
			if (event.status === 'failed' && event.error) live.problems.push(event.error);
			scheduleRefresh();
			break;
		case 'source_exported':
			live.written.push(...event.files);
			break;
		case 'source_failed':
			live.problems.push(event.error);
			break;
		case 'cost_updated':
			live.spent = event.spent_usd;
			break;
		case 'batch_waiting':
			live.batches[event.setup_id] = {
				pieces: event.pieces,
				finished: event.finished,
				dueBy: event.due_by
			};
			break;
		case 'model_loaded':
			live.loads[`${event.provider}/${event.model}`] = event.load;
			break;
		// The notification it sends is the app's own (`activity.rs`), like the tray's line.
		case 'job_finished':
			live.pausing = false;
			// Nothing of it runs any more: its pieces' states, read only to count those running
			// (the close dialog), and its problems are let go, so a long session does not keep
			// every piece of every job it ran. A run started again fills them afresh.
			live.pieces = {};
			live.problems = [];
			app.runs++;
			void refreshJobs().catch(sayFailure);
			void refreshWaiting();
			// The offline models and language data it held are free again: Settings shows them
			// no longer in use, and they can be removed.
			void refreshOffline().catch(() => undefined);
			break;
	}
}

/** A button in the toast: what it says, and what it does. Every one undoes what the toast
 * reports, so Ctrl+Z (⌘Z on a Mac) takes it too (`undoFromToast`). */
export interface ToastAction {
	label: string;
	run: () => void;
}

/** How long a toast shows: a confirmation four seconds, one that offers to undo twelve, long
 * enough for someone slow with a mouse to reach its button. */
export const TOAST_MS = 4000;
export const TOAST_ACTION_MS = 12000;

let toastTimer: ReturnType<typeof setTimeout> | undefined;
/** The last thing a toast offered to undo, until its twelve seconds are over: Ctrl+Z still
 * takes it when another message took the toast's place before the keyboard got there. */
let undoable: { action: ToastAction; until: number } | null = null;
/** What is on the toast, the pointer or the focus: while either is, it stays. */
const toastHeld = { pointer: false, focus: false };

function putToastAway() {
	// A toast that offered to undo, gone: so has the time to undo.
	if (app.toastAction) undoable = null;
	app.toast = null;
	app.toastAction = null;
}

/** Starts the toast's time again from its full length, unless it is held. */
function timeToast() {
	clearTimeout(toastTimer);
	if (toastHeld.pointer || toastHeld.focus || !app.toast) return;
	toastTimer = setTimeout(putToastAway, app.toastAction ? TOAST_ACTION_MS : TOAST_MS);
}

/** Shows a message for four seconds from the last time it was shown, even when it is the same
 * message again; with an action (`action`, such as undoing it), twelve, to leave time to take
 * it. It stays while the pointer or the focus is on it (`holdToast`). A failure
 * (`kind: 'error'`) is read out at once and stays until dismissed, so it can be read again. */
export function toast(
	message: string,
	options: { kind?: 'error'; action?: ToastAction } = {}
): void {
	if (options.kind === 'error') {
		app.toastError = { text: message, n: (app.toastError?.n ?? 0) + 1 };
		return;
	}
	app.toast = message;
	app.toastAction = options.action ?? null;
	if (options.action) undoable = { action: options.action, until: Date.now() + TOAST_ACTION_MS };
	timeToast();
}

/** Keeps the toast while the pointer or the focus is on it (`held`); once both have left, its
 * time starts again. */
export function holdToast(by: 'pointer' | 'focus', held: boolean): void {
	toastHeld[by] = held;
	timeToast();
}

/** Takes the toast's action, and puts the toast away. */
export function takeToastAction(): void {
	const action = app.toastAction;
	undoable = null;
	clearTimeout(toastTimer);
	toastHeld.pointer = toastHeld.focus = false;
	putToastAway();
	action?.run();
}

/** Ctrl+Z (⌘Z) away from a field: undoes what the toast shown reports, when it offers to, or
 * what the last toast to offer it did within its twelve seconds, though another message took
 * its place. Says whether it did, so the key is taken only then. */
export function undoFromToast(): boolean {
	if (app.toast && app.toastAction) {
		takeToastAction();
		return true;
	}
	const last = undoable;
	undoable = null;
	if (!last || Date.now() > last.until) return false;
	last.action.run();
	return true;
}

/** Says, in the failure toast, why work nobody asked for just now failed (a list read again
 * in the background), in the interface language; not again while the same failure shows. */
export function sayFailure(e: unknown): void {
	const text = describeError(e, messages());
	if (app.toastError?.text !== text) toast(text, { kind: 'error' });
}

/** Puts away the failure shown. */
export function dismissError(): void {
	app.toastError = null;
}

/** Open a web page in the default browser, and say so when it cannot be opened. */
export async function openLink(url: string): Promise<void> {
	try {
		await openUrl(url);
	} catch {
		toast(messages().common.linkFailed(url), { kind: 'error' });
	}
}
