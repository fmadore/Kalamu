// Live progress: each job's pieces, cost and messages, built from the engine's events as they
// arrive and kept in `app.live` (`state.svelte.ts`).

import type { JobSummary } from './bindings/JobSummary.js';
import type { ModelLoad } from './bindings/ModelLoad.js';
import type { PieceStatus } from './bindings/PieceStatus.js';
import type { ProgressEvent } from './bindings/ProgressEvent.js';
import { app, jobListReads, refreshJobs, refreshOffline, refreshWaiting } from './state.svelte.js';
import { api } from './tauri.js';
import { sayFailure } from './toast.svelte.js';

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
	/** The job's other pieces are sent once its batches are back, for room under a ceiling. */
	restWaits: boolean;
	/** How each model of a server is running, as the server said once it was loaded (#375),
	 * by `provider/model`. */
	loads: Record<string, ModelLoad>;
	/** Paused, by the researcher or by Kalamu, while the pieces in flight finish (#388): Pause
	 * pressed again stops them at once. */
	pausing: boolean;
}

/** A run changed: the views that show it read it again. */
function runsChanged(): void {
	app.runs++;
	void refreshWaiting();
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
			restWaits: false,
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
		// The whole list holds every row waiting to be read alone.
		changed.clear();
		void refreshJobs().catch(sayFailure);
	}, 500);
}

/** How often one running job's row is read again while its pieces come in. */
const ROW_EVERY = 500;
/** The jobs whose row changed since it was last read. */
const changed = new Set<string>();
let rowTimer: ReturnType<typeof setTimeout> | null = null;

/** Reads one job's row again, at most every half second: the list is read whole only when a
 * job starts, ends or is deleted, not at each piece of each running job. */
function scheduleRow(jobId: string): void {
	changed.add(jobId);
	if (rowTimer) return;
	rowTimer = setTimeout(() => {
		rowTimer = null;
		const ids = [...changed];
		changed.clear();
		for (const id of ids) void refreshRow(id);
	}, ROW_EVERY);
}

/** One job's row put in the list in place of the one shown. A job the list does not show yet
 * (one `kalamu-cli` made) has the whole list read; one deleted meanwhile is left out. */
async function refreshRow(id: string): Promise<void> {
	const reads = jobListReads();
	const asked = reads.asked;
	let row: JobSummary;
	try {
		row = await api.jobSummary(id);
	} catch {
		// Deleted since, or a record this version cannot read: the list says which.
		scheduleRefresh();
		return;
	}
	// The whole list was asked since: it is the newer of the two, and holds this row.
	if (reads.asked !== asked && reads.waiting === 0) return;
	const at = app.jobs.findIndex((j) => j.id === id);
	if (at < 0) {
		scheduleRefresh();
		return;
	}
	const next = app.jobs.slice();
	next[at] = row;
	app.jobs = next;
	// A list still on its way may have been read before this row: the row is read once more
	// after it, so the older reading never stays.
	if (reads.waiting > 0) scheduleRow(id);
}

/** Progress events were dropped before they reached the window (`progress-resync`): what they
 * would have changed is read again, the jobs, the runs, what waits and what is in use. The
 * pieces followed are let go, their states no longer sure; the events that follow fill them. */
export function resync(): void {
	for (const live of Object.values(app.live)) live.pieces = {};
	app.runs++;
	void refreshJobs().catch(sayFailure);
	void refreshWaiting();
	void refreshOffline().catch(() => undefined);
}

export function applyProgress(event: ProgressEvent): void {
	if (event.type === 'run_changed') {
		runsChanged();
		return;
	}
	// Of no job: read where the window asks about closing (`CloseDialog`).
	if (event.type === 'answers_awaited') return;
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
			scheduleRow(event.job_id);
			break;
		case 'job_pausing':
			live.pausing = true;
			break;
		case 'job_hold_changed':
			scheduleRow(event.job_id);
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
			scheduleRow(event.job_id);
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
			live.restWaits = event.rest_waits;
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
