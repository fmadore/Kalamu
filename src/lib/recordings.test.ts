import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { RecordingLook } from './bindings/RecordingLook.js';

const app = vi.hoisted(() => ({ said: [] as string[], asked: [] as unknown[], failing: false }));
const recording = (path: string): RecordingLook => ({ path, file_name: path.slice(1) });
vi.mock('./tauriTranscripts.js', () => ({
	transcriptsApi: {
		recordings: async () => [{ source_id: 's', recording: recording('/a.mp3') }],
		pair: async (...given: [string, string, string | null]) => {
			if (app.failing) throw { id: 'job.running' };
			app.asked.push(given);
			return given[2] ? recording(given[2]) : null;
		}
	}
}));
vi.mock('./toast.svelte.js', () => ({ toast: (said: string) => void app.said.push(said) }));

const { en } = await import('./i18n/index.js');
const { Recordings } = await import('./recordings.svelte.js');

beforeEach(() => Object.assign(app, { said: [], asked: [], failing: false }));

describe('the recordings of a job’s imported transcripts', () => {
	it('are read once, then follow what is paired and taken away', async () => {
		const recordings = new Recordings('j');
		expect(recordings.ready).toBe(false);
		await recordings.load();
		expect(recordings.ready).toBe(true);
		expect(recordings.of('s')?.file_name).toBe('a.mp3');
		expect(recordings.of('t')).toBeNull();

		await recordings.pair('t', '/b.mp3');
		expect(recordings.of('t')?.file_name).toBe('b.mp3');
		await recordings.unpair('s');
		expect(recordings.of('s')).toBeNull();
		expect(app.asked).toEqual([
			['j', 't', '/b.mp3'],
			['j', 's', null]
		]);
		expect(app.said).toEqual([en.transcripts.paired('b.mp3'), en.transcripts.unpaired]);
	});

	it('stay as they were when one cannot be changed, which is said', async () => {
		const recordings = new Recordings('j');
		await recordings.load();
		app.failing = true;
		expect(await recordings.unpair('s')).toBe(false);
		expect(recordings.of('s')?.file_name).toBe('a.mp3');
		expect(recordings.action.error).toBeTruthy();
		expect(app.said).toEqual([]);
	});
});
