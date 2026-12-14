import { describe, expect, it, vi } from 'vitest';
import type { OfflineStatus } from './bindings/OfflineStatus.js';

// The engine's answers, as the app would give them: the offline status read again shows the
// language data a job held released.
const offline = vi.hoisted(() => ({ status: null as unknown }));
vi.mock('./tauri.js', () => ({
	api: {
		offlineStatus: async () => offline.status,
		listJobs: async () => [],
		listRuns: async () => []
	},
	openUrl: async () => undefined
}));

const {
	app,
	applyProgress,
	forgetJobs,
	holdToast,
	screenOf,
	toast,
	undoFromToast,
	TOAST_ACTION_MS,
	TOAST_MS
} = await import('./state.svelte.js');

describe('toasts', () => {
	it('keeps a toast that offers to undo for twelve seconds, and while it is pointed at', () => {
		vi.useFakeTimers();
		try {
			const run = vi.fn();
			toast('IMG_0415.jpg left out of this job', { action: { label: 'Undo', run } });
			vi.advanceTimersByTime(TOAST_MS + 1000);
			expect(app.toast).toBe('IMG_0415.jpg left out of this job');
			// Pointed at, it stays however long; once left, its time starts again.
			holdToast('pointer', true);
			vi.advanceTimersByTime(TOAST_ACTION_MS * 2);
			expect(app.toast).not.toBeNull();
			holdToast('pointer', false);
			vi.advanceTimersByTime(TOAST_ACTION_MS - 1);
			expect(app.toast).not.toBeNull();
			vi.advanceTimersByTime(1);
			expect(app.toast).toBeNull();
			expect(run).not.toHaveBeenCalled();
			// A plain confirmation goes after four seconds.
			toast('Saved');
			vi.advanceTimersByTime(TOAST_MS);
			expect(app.toast).toBeNull();
		} finally {
			vi.useRealTimers();
		}
	});

	it('undoes from the keyboard what the toast shown offers to undo, and nothing else', () => {
		const run = vi.fn();
		toast('Saved');
		expect(undoFromToast()).toBe(false);
		toast('IMG_0415.jpg left out of this job', { action: { label: 'Undo', run } });
		expect(undoFromToast()).toBe(true);
		expect(run).toHaveBeenCalledOnce();
		expect(app.toast).toBeNull();
		expect(undoFromToast()).toBe(false);
	});

	it('undoes from the keyboard what a message replaced, within its twelve seconds', () => {
		vi.useFakeTimers();
		try {
			const run = vi.fn();
			toast('Region removed.', { action: { label: 'Undo', run } });
			toast('Job finished');
			expect(undoFromToast()).toBe(true);
			expect(run).toHaveBeenCalledOnce();
			expect(undoFromToast()).toBe(false);
			// Past its time, nothing.
			const late = vi.fn();
			toast('Region removed.', { action: { label: 'Undo', run: late } });
			vi.advanceTimersByTime(TOAST_ACTION_MS + 1);
			expect(undoFromToast()).toBe(false);
			expect(late).not.toHaveBeenCalled();
		} finally {
			vi.useRealTimers();
		}
	});
});

describe('screens', () => {
	it('tells a screen changed apart from a change inside it (#461)', () => {
		const project = screenOf({ name: 'projects', projectId: 'p1', pane: 'documents' });
		expect(screenOf({ name: 'projects', projectId: 'p1', pane: 'search' })).toBe(project);
		expect(screenOf({ name: 'projects', projectId: 'p1', documentId: 'd1' })).toBe(project);
		expect(screenOf({ name: 'projects', projectId: 'p2' })).not.toBe(project);
		expect(screenOf({ name: 'projects' })).not.toBe(project);
		const page = screenOf({ name: 'review', jobId: 'j', sourceId: 's', index: 0 });
		expect(screenOf({ name: 'review', jobId: 'j', sourceId: 's', index: 3 })).toBe(page);
		expect(screenOf({ name: 'review', jobId: 'j', sourceId: 't' })).not.toBe(page);
		expect(screenOf({ name: 'jobs', jobId: 'j' })).not.toBe(screenOf({ name: 'jobs' }));
	});
});

describe('live progress', () => {
	it('reads the offline status again when a job ends, so what it held can be removed', async () => {
		const released = { language_data: [{ id: 'tesseract-fra', in_use: false }] };
		app.offline = { language_data: [{ id: 'tesseract-fra', in_use: true }] } as OfflineStatus;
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
});
