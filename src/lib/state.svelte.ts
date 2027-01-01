// What the whole interface shares: the current view, the catalogue, keys, settings, the job list,
// and live progress built from the engine's events. Components read it; only the functions
// here and in the modules beside it change it: going from screen to screen (`nav.svelte.ts`),
// what can run now (`readiness.ts`), live progress (`progress.svelte.ts`) and the toast
// (`toast.svelte.ts`).

import type { AppInfo } from './bindings/AppInfo.js';
import type { AtWork } from './bindings/AtWork.js';
import type { Catalog } from './bindings/Catalog.js';
import type { TaskRules } from './bindings/TaskRules.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { KeyStatus } from './bindings/KeyStatus.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import type { QueueItem } from './bindings/QueueItem.js';
import type { Release } from './bindings/Release.js';
import type { Settings } from './bindings/Settings.js';
import type { ShellLabels } from './bindings/ShellLabels.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { StepState } from './bindings/StepState.js';
import type { Task } from './bindings/Task.js';
import type { GlossaryTarget } from './glossary.js';
import type { Example } from './workflows.js';
import type { QueueFilter } from './queue.js';
import {
	messages,
	resolveLocale,
	setCurrency,
	setLocale,
	type Currency,
	type Locale
} from './i18n/index.js';
import type { Mode } from './newJob.js';
import type { LiveJob } from './progress.svelte.js';
import { api, listenWhileMounted, onDrop } from './tauri.js';
import type { ToastAction } from './toast.svelte.js';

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

/** What a project's search for reused passages opens with (#672): a document, and one passage
 * of it alone when some of its words were selected in its review. */
export interface ReuseAsk {
	documentId: string;
	passage?: string;
	/** The text the words are in, when it is not the document's own: a translation. */
	task?: Task | null;
}

export type View =
	| {
			name: 'new';
			/** What to make: a task, or one of New job's two entries that share another's. */
			task?: Mode;
			paths?: string[];
			/** Sources already read: text frozen from an earlier job's corrected results. */
			sources?: SourceFile[];
			project?: FromProject;
			/** An earlier job, whose set-up the form opens with (#589). */
			like?: string;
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
			/** A reviewed selection that went on, opened from the page of its job (#671). */
			handoffId?: string;
			/** What the reviewed selection opens with, from a comparison table (#675): the pipeline
			 * that asks the same, and the documents alone it is to read. */
			pipelineId?: string;
			documents?: string[];
			/** What the search opens on: the passages a document shares with the others. */
			reuse?: ReuseAsk;
	  }
	| { name: 'jobs'; jobId?: string; look?: 'table' | 'sort' }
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
			/** The answer of an analysis to open on, from a comparison table (#675). */
			answer?: ReviewAnswer;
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
	| { name: 'glossary'; term?: GlossaryTarget };

/** An answer to open its review on: the field, or one of its entries, with one of the passages
 * it rests on shown in the text; both by their place, from 0. */
export interface ReviewAnswer {
	field: string;
	entry?: number;
	quote?: number;
}

/** The panes of a project, down its side. */
export type ProjectPane =
	| 'documents'
	| 'search'
	| 'timeline'
	| 'map'
	| 'queue'
	| 'handoff'
	| 'matrix'
	| 'models'
	| 'dictionary'
	| 'themes'
	| 'activity';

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

// The catalogue, the task rules, the jobs and the projects are large, read often, and replaced
// whole by each reading from the shell, never changed in place: they are kept raw, not proxied
// property by property, and `app` reaches them through accessors.
let catalog = $state.raw<Catalog | null>(null);
let rules = $state.raw<TaskRules[]>([]);
let jobs = $state.raw<JobSummary[]>([]);
let projects = $state.raw<ProjectSummary[]>([]);
const activeProjects = $derived(projects.filter((p) => !p.project.archived));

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
	/** The same destinations for drag and drop, a job's menu and the selection toolbar. */
	get activeProjects(): ProjectSummary[] {
		return activeProjects;
	},
	projectListStatus: 'loading' as 'loading' | 'ready' | 'failed',
	live: {} as Record<string, LiveJob>,
	/** Raised whenever a workflow run changes, so its views read it again. */
	runs: 0,
	/** Jobs of workflow steps that wait for the researcher: checked, or pages not read. */
	waiting: {} as Record<string, { runId: string; step: number; state: StepState }>,
	/** The list of what to check the review was opened from, if it was. */
	queue: null as QueueTrail | null,
	/** What runs as the window is asked to close: the question to answer, or none. */
	closeRequested: null as AtWork | null,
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
	locale: 'en' as Locale,
	/** The display currency in use; the screens are drawn again when it changes. */
	currency: 'USD' as Currency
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

/** Those on screen that take the files dropped on the window, the last to ask on top. */
const dropTargets: { id: number; label: string }[] = [];
let dropIds = 0;

/** Takes the files dropped on the window, for a component on screen: `label` says what for, shown
 * while files are dragged over it. Only the last component to ask takes them: a dialog has them
 * before the page beneath, which has them again once it closes. The function returned stops, for
 * the component to call as it unmounts. */
export function takeDrops(label: string, take: (paths: string[]) => void): () => void {
	const target = { id: ++dropIds, label };
	dropTargets.push(target);
	app.dropTarget = target;
	const stop = listenWhileMounted(() =>
		onDrop((paths) => {
			if (app.dropTarget?.id === target.id) take(paths);
		})
	);
	return () => {
		stop();
		dropTargets.splice(dropTargets.indexOf(target), 1);
		app.dropTarget = dropTargets.at(-1) ?? null;
	};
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

/** Applies the chosen display currency using the catalogue's approximate exchange rates. */
export function applyCurrency(): void {
	app.currency = setCurrency(app.settings?.currency, app.catalog?.exchange_rates);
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

/** The projects as the sidebar lists them; left as they were when they cannot be read. */
export async function refreshProjects(): Promise<void> {
	try {
		app.projects = await api.listProjects();
		app.projectListStatus = 'ready';
	} catch {
		app.projectListStatus = 'failed';
	}
}

/** The whole list's readings: how many were asked, and how many have not answered yet. A row
 * read alone (`progress.svelte.ts`) is checked against them, so it never replaces a newer one. */
const listReads = { asked: 0, waiting: 0 };

export function jobListReads(): Readonly<{ asked: number; waiting: number }> {
	return listReads;
}

export async function refreshJobs(): Promise<void> {
	listReads.asked++;
	listReads.waiting++;
	try {
		app.jobs = await api.listJobs();
	} finally {
		listReads.waiting--;
	}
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

/** The settings read again after something other than the window changed them (a command
 * `kalamu-cli` handed to the app): every save from the window sends the settings it holds, so
 * holding the old ones would put back what was changed. The language follows when it moved. */
export async function refreshSettings(): Promise<void> {
	const beforeLang = app.settings?.language;
	const beforeCurrency = app.settings?.currency;
	app.settings = await api.getSettings();
	if (app.settings.language !== beforeLang) applyLanguage();
	if (app.settings.currency !== beforeCurrency) applyCurrency();
}

/** How many times the researcher's servers were changed from outside the window: what lists
 * them reads them again when it moves. */
export const serversChanged = $state({ times: 0 });

export async function refreshKeys(): Promise<void> {
	app.keys = await api.keyStatus();
}

export async function refreshOffline(): Promise<void> {
	app.offline = await api.offlineStatus();
}

/** The release the model list names, if newer than this copy; kept as it was when it cannot be
 * asked. Only an https page is ever offered as its link. */
export async function refreshRelease(): Promise<void> {
	const release = await api.newerRelease().catch(() => app.release);
	app.release = release?.url.startsWith('https://') ? release : null;
}
