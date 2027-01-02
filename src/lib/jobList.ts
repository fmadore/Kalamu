// The job list, as the sidebar groups it and the Jobs page finds and sorts it. What a job is and
// how far it got come from the engine (`JobSummary`); this only chooses which to show, in what
// order.

import type { JobStatus } from './bindings/JobStatus.js';
import type { JobSummary } from './bindings/JobSummary.js';
import { readerOrder } from './i18n/index.js';
import { folded } from './search.js';
import { shownTask, type Shown } from './shownTask.js';

/** How many finished jobs the sidebar lists before its link to the Jobs page. */
export const FINISHED_SHOWN = 8;

/** Jobs that stopped before the end and can be resumed. */
export const UNFINISHED: JobStatus[] = ['interrupted', 'paused', 'pending'];

/** Jobs that stopped part-way and wait for the researcher to go on: paused, or interrupted by a
 *  quit or a crash. Not one waiting to start (`pending`), nor one stopped for good. */
export const RESUMABLE: JobStatus[] = ['paused', 'interrupted'];

/** The jobs the sidebar's foot offers to resume, the one stopped last first. A workflow step
 *  waiting for a check is the researcher's to check, not to resume, and is left out. */
export function toResume(jobs: JobSummary[], waiting: Record<string, unknown>): JobSummary[] {
	return jobs
		.filter((j) => RESUMABLE.includes(j.status) && !waiting[j.id])
		.sort((a, b) => b.updated_at - a.updated_at);
}

export type GroupKey = 'waiting' | 'running' | 'unfinished' | 'finished';

/** Which sidebar group a job belongs to: workflow steps waiting for the researcher first, then
 *  what runs, what stopped early, and the rest. */
export function groupOf(job: JobSummary, waiting: Record<string, unknown>): GroupKey {
	if (waiting[job.id]) return 'waiting';
	if (job.status === 'running') return 'running';
	if (UNFINISHED.includes(job.status)) return 'unfinished';
	return 'finished';
}

/** The finished jobs the sidebar lists: the most recent `limit`, and the job open in the main
 *  area when it is older, so the one being read or reviewed is never hidden. `jobs` is
 *  newest first, as the engine lists them. */
export function finishedShown(
	jobs: JobSummary[],
	openId: string | undefined,
	limit = FINISHED_SHOWN
): JobSummary[] {
	const shown = jobs.slice(0, limit);
	const open = jobs.findIndex((j) => j.id === openId);
	if (open >= limit) shown.push(jobs[open]);
	return shown;
}

/** What the Jobs page's status filter can choose: one of the engine's states, or the jobs
 *  waiting for the researcher. */
export type StatusFilter = '' | 'waiting' | JobStatus;

export interface JobFilter {
	query: string;
	task: Shown | '';
	status: StatusFilter;
}

/** The jobs whose name, workflow or source files hold every word typed (capitals and accents
 *  ignored), of the task (as the list names it) and status chosen (any with `''`). */
export function shownJobs(
	jobs: JobSummary[],
	filter: JobFilter,
	sources: ReadonlyMap<string, string[]>,
	waiting: Record<string, unknown>
): JobSummary[] {
	const words = folded(filter.query).split(/\s+/).filter(Boolean);
	return jobs.filter((job) => {
		if (filter.task && shownTask(job) !== filter.task) return false;
		if (filter.status === 'waiting' && !waiting[job.id]) return false;
		if (filter.status && filter.status !== 'waiting' && job.status !== filter.status) {
			return false;
		}
		if (words.length === 0) return true;
		const names = sources.get(job.id) ?? [];
		const haystack = folded(`${job.name} ${job.workflow ?? ''} ${names.join(' ')}`);
		return words.every((w) => haystack.includes(w));
	});
}

export type JobSort = 'newest' | 'oldest' | 'name';

/** Newest or oldest first, or by name as a reader sorts (`part 2` before `part 10`). */
export function sortJobs(jobs: JobSummary[], by: JobSort): JobSummary[] {
	const order = readerOrder({ numeric: true, sensitivity: 'base' });
	const name = (a: JobSummary, b: JobSummary) => order.compare(a.name, b.name);
	const sorted = [...jobs];
	switch (by) {
		case 'newest':
			return sorted.sort((a, b) => b.created_at - a.created_at || name(a, b));
		case 'oldest':
			return sorted.sort((a, b) => a.created_at - b.created_at || name(a, b));
		case 'name':
			return sorted.sort((a, b) => name(a, b) || b.created_at - a.created_at);
	}
}

/** How the Jobs page was left: its filters and sort, remembered on this computer. The words
 *  typed are not kept. */
export interface JobListView {
	task: Shown | '';
	status: StatusFilter;
	sort: JobSort;
}

export const DEFAULT_JOB_LIST_VIEW: JobListView = { task: '', status: '', sort: 'newest' };

// Every task, state and order, keyed by the types generated from Rust, so a value added there
// fails the type check until it is read back here.
const TASKS: Record<Shown, true> = {
	text_extraction: true,
	audio_transcription: true,
	youtube: true,
	references: true,
	analysis: true,
	contents: true,
	text_correction: true,
	translation: true,
	quick_decision: true,
	imported: true,
	imported_ocr: true
};
const STATES: Record<JobStatus, true> = {
	pending: true,
	running: true,
	paused: true,
	interrupted: true,
	completed: true,
	completed_with_errors: true,
	cancelled: true
};
const SORTS: Record<JobSort, true> = { newest: true, oldest: true, name: true };

/** Whether `v` is one of the keys of `map`. */
export function oneOf<K extends string>(map: Record<K, true>, v: unknown): v is K {
	return typeof v === 'string' && Object.hasOwn(map, v);
}

/** The Jobs page's view as kept, each value that is not one of today's set back to its
 *  default; `null` for anything that is no kept view. */
export function readJobListView(stored: unknown): JobListView | null {
	if (typeof stored !== 'object' || stored === null) return null;
	const { task, status, sort } = stored as Record<string, unknown>;
	return {
		task: oneOf(TASKS, task) ? task : '',
		status: status === 'waiting' || oneOf(STATES, status) ? status : '',
		sort: oneOf(SORTS, sort) ? sort : DEFAULT_JOB_LIST_VIEW.sort
	};
}
