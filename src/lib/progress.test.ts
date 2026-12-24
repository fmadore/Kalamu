import { describe, expect, it, vi } from 'vitest';
import type { OfflineStatus } from './bindings/OfflineStatus.js';

// The engine's answers, as the app would give them: the offline status read again shows the
// language data a job held released.
const offline = vi.hoisted(() => ({ status: null as unknown }));
const jobs = vi.hoisted(() => ({
	list: [] as { id: string; pieces_finished: number }[],
	listed: 0,
	rows: [] as string[],
	finished: 0,
	/** What a row's answer waits for, to arrive after a list asked later. */
	slow: null as Promise<void> | null
}));
vi.mock('./tauri.js', () => ({
	api: {
		offlineStatus: async () => offline.status,
		listJobs: async () => {
			jobs.listed++;
			return jobs.list;
		},
		jobSummary: async (id: string) => {
			jobs.rows.push(id);
			const row = jobs.list.find((j) => j.id === id);
			if (!row) throw { id: 'job.not_found' };
			const answer = { ...row, pieces_finished: jobs.finished };
			await jobs.slow;
			return answer;
		},
		listRuns: async () => []
	},
	openUrl: async () => undefined
}));

const { app } = await import('./state.svelte.js');
const { applyProgress, forgetJobs, resync } = await import('./progress.svelte.js');

describe('live progress', () => {
	it('reads the offline status again when a job ends, so what it held can be removed', async () => {
		const held = (in_use: boolean) =>
			({
				engines: [{ name: 'tesseract', models: [{ id: 'tesseract-fra', in_use }] }]
			}) as OfflineStatus;
		const released = held(false);
		app.offline = held(true);
		offline.status = released;
		applyProgress({ type: 'job_finished', job_id: 'job', status: 'completed' });
		await vi.waitFor(() => expect(app.offline).toEqual(released));
	});

	it('says a job is pausing until its run ends, so Pause can stop it at once (#388)', () => {
		applyProgress({ type: 'job_pausing', job_id: 'pausing' });
		expect(app.live.pausing.pausing).toBe(true);
		applyProgress({ type: 'job_finished', job_id: 'pausing', status: 'paused' });
		expect(app.live.pausing.pausing).toBe(false);
		applyProgress({ type: 'job_pausing', job_id: 'pausing' });
		applyProgress({
			type: 'job_started',
			job_id: 'pausing',
			pieces_total: 3,
			pieces_finished: 1
		});
		expect(app.live.pausing.pausing).toBe(false);
	});

	it('keeps which piece the latest result is, for the job page to read it as corrected', () => {
		applyProgress({
			type: 'piece_updated',
			job_id: 'latest',
			setup_id: 'setup',
			source_id: 'source',
			index: 4,
			piece: { kind: 'page', number: 5 },
			status: 'done',
			error: null,
			preview: 'tattitude'
		});
		expect(app.live.latest.preview).toBe('tattitude');
		expect(app.live.latest.previewOf).toEqual({ setupId: 'setup', sourceId: 'source', index: 4 });
	});

	it('says that the rest of a job waits for its batch, until a batch says it does not (#580)', () => {
		const waiting = (rest_waits: boolean) =>
			applyProgress({
				type: 'batch_waiting',
				job_id: 'ceiling',
				setup_id: 'setup',
				pieces: 4,
				finished: 0,
				submitted_at: 0,
				due_by: 1,
				rest_waits
			});
		waiting(true);
		expect(app.live.ceiling.restWaits).toBe(true);
		waiting(false);
		expect(app.live.ceiling.restWaits).toBe(false);
	});

	it('lets the pieces of a job go once it ends, and all of a job deleted (#461)', () => {
		const piece = (index: number, status: 'running' | 'failed') =>
			applyProgress({
				type: 'piece_updated',
				job_id: 'ending',
				setup_id: 'setup',
				source_id: 'source',
				index,
				piece: { kind: 'page', number: index + 1 },
				status,
				error: status === 'failed' ? 'refused' : null,
				preview: null
			});
		piece(0, 'running');
		piece(1, 'failed');
		applyProgress({ type: 'cost_updated', job_id: 'ending', spent_usd: 0.25 });
		expect(Object.keys(app.live.ending.pieces)).toHaveLength(2);
		expect(app.live.ending.problems).toEqual(['refused']);
		applyProgress({ type: 'job_finished', job_id: 'ending', status: 'completed_with_errors' });
		expect(app.live.ending.pieces).toEqual({});
		expect(app.live.ending.problems).toEqual([]);
		// What the job's page still shows stays.
		expect(app.live.ending.spent).toBe(0.25);
		// Run again, it is followed afresh.
		piece(2, 'running');
		expect(Object.keys(app.live.ending.pieces)).toEqual(['setup/source/2']);
		forgetJobs(['ending', 'never-followed']);
		expect(app.live.ending).toBeUndefined();
	});

	it('keeps how each model runs on its server, by provider and model (#375)', () => {
		const load = {
			model: 'gemma3:12b',
			size_bytes: 10342436864,
			graphics_bytes: 6442450944,
			place: 'partly' as const,
			graphics_percent: 62
		};
		applyProgress({
			type: 'model_loaded',
			job_id: 'loading',
			provider: 'own-1a2b3c4d',
			model: 'gemma3:12b',
			load
		});
		expect(app.live.loading.loads).toEqual({ 'own-1a2b3c4d/gemma3:12b': load });
	});

	it("reads one job's row again as its pieces come in, not the whole list", async () => {
		// The rows the tests above left to read are read first, on the real clock.
		await new Promise((done) => setTimeout(done, 1100));
		vi.useFakeTimers();
		try {
			const piece = (job: string, index: number) =>
				applyProgress({
					type: 'piece_updated',
					job_id: job,
					setup_id: 'setup',
					source_id: 'source',
					index,
					piece: { kind: 'page', number: index + 1 },
					status: 'done',
					error: null,
					preview: null
				});
			jobs.list = [
				{ id: 'other', pieces_finished: 0 },
				{ id: 'reading', pieces_finished: 0 }
			];
			app.jobs = jobs.list as unknown as typeof app.jobs;
			jobs.listed = 0;
			jobs.rows = [];
			jobs.finished = 3;
			// A burst of pieces: one reading of the row, half a second on.
			piece('reading', 0);
			piece('reading', 1);
			piece('reading', 2);
			expect(jobs.rows).toEqual([]);
			await vi.advanceTimersByTimeAsync(500);
			expect(jobs.rows).toEqual(['reading']);
			expect(jobs.listed).toBe(0);
			expect(app.jobs.map((j) => [j.id, j.pieces_finished])).toEqual([
				['other', 0],
				['reading', 3]
			]);
			// A job the list does not show (made by the command line) has the list read whole.
			piece('unlisted', 0);
			await vi.advanceTimersByTimeAsync(500);
			expect(jobs.rows).toEqual(['reading', 'unlisted']);
			await vi.advanceTimersByTimeAsync(500);
			expect(jobs.listed).toBe(1);
		} finally {
			vi.useRealTimers();
		}
	});

	it('leaves a row read before the whole list out, the list being the newer', async () => {
		vi.useFakeTimers();
		try {
			jobs.list = [{ id: 'ending-soon', pieces_finished: 0 }];
			app.jobs = jobs.list as unknown as typeof app.jobs;
			jobs.finished = 1;
			applyProgress({
				type: 'piece_updated',
				job_id: 'ending-soon',
				setup_id: 'setup',
				source_id: 'source',
				index: 0,
				piece: { kind: 'page', number: 1 },
				status: 'done',
				error: null,
				preview: null
			});
			// The row is asked, and the job ends before it answers: the list read then holds it.
			let arrive = (): void => undefined;
			jobs.slow = new Promise<void>((done) => (arrive = done));
			vi.advanceTimersByTime(500);
			jobs.list = [{ id: 'ending-soon', pieces_finished: 2 }];
			const { refreshJobs } = await import('./state.svelte.js');
			await refreshJobs();
			arrive();
			await vi.advanceTimersByTimeAsync(0);
			expect(app.jobs[0].pieces_finished).toBe(2);
		} finally {
			jobs.slow = null;
			vi.useRealTimers();
		}
	});

	it('reads everything again when events were dropped on their way', async () => {
		jobs.list = [{ id: 'missed', pieces_finished: 9 }];
		app.jobs = [];
		const runs = app.runs;
		applyProgress({
			type: 'piece_updated',
			job_id: 'missed',
			setup_id: 'setup',
			source_id: 'source',
			index: 0,
			piece: { kind: 'page', number: 1 },
			status: 'running',
			error: null,
			preview: null
		});
		resync();
		expect(app.runs).toBe(runs + 1);
		// A piece whose end may have been missed is no longer counted as running.
		expect(app.live.missed.pieces).toEqual({});
		await vi.waitFor(() => expect(app.jobs.map((j) => j.id)).toEqual(['missed']));
	});

	it('refreshes the job row when a paused job hold changes', async () => {
		// Let any real-clock row timer left by the previous test settle first.
		await new Promise((done) => setTimeout(done, 600));
		vi.useFakeTimers();
		try {
			jobs.rows = [];
			jobs.list = [{ id: 'held-job', pieces_finished: 2 }];
			jobs.finished = 2;
			app.jobs = [{ id: 'held-job', pieces_finished: 1 } as never];
			applyProgress({ type: 'job_hold_changed', job_id: 'held-job' });
			await vi.advanceTimersByTimeAsync(500);
			expect(jobs.rows).toEqual(['held-job']);
			expect(app.jobs[0].pieces_finished).toBe(2);
		} finally {
			vi.useRealTimers();
		}
	});
});
