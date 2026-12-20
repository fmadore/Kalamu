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

const { app } = await import('./state.svelte.js');
const { applyProgress, forgetJobs } = await import('./progress.svelte.js');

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
