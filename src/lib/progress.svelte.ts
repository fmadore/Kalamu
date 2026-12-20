// Live progress: each job's pieces, cost and messages, built from the engine's events as they
// arrive and kept in `app.live` (`state.svelte.ts`).

import type { ModelLoad } from './bindings/ModelLoad.js';
import type { PieceStatus } from './bindings/PieceStatus.js';
import type { ProgressEvent } from './bindings/ProgressEvent.js';
import { app, refreshJobs, refreshOffline, refreshWaiting } from './state.svelte.js';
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
