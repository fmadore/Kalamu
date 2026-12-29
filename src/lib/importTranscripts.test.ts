import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { CaptionsImport } from './bindings/CaptionsImport.js';
import type { CaptionsLook } from './bindings/CaptionsLook.js';
import type { CaptionsPreview } from './bindings/CaptionsPreview.js';
import type { Job } from './bindings/Job.js';
import type { RecordingDoubt } from './bindings/RecordingDoubt.js';
import type { RecordingLook } from './bindings/RecordingLook.js';

const app = vi.hoisted(() => ({
	/** What each file is read as, by its path. */
	looks: {} as Record<string, CaptionsLook>,
	measured: [] as [string, number][],
	asked: null as CaptionsImport | null,
	joined: [] as unknown[],
	went: [] as unknown[]
}));
vi.mock('./tauri.js', () => ({
	api: {
		expandPaths: async (paths: string[]) => ({
			paths: [],
			refused: [],
			captions: paths.filter((p) => /\.(srt|vtt)$/.test(p))
		})
	}
}));
vi.mock('./tauriTranscripts.js', () => ({
	transcriptsApi: {
		look: async (paths: string[]) => paths.map((path) => app.looks[path]),
		lookAtRecording: async (path: string, ends: number) => {
			app.measured.push([path, ends]);
			return { path, file_name: path.slice(1), duration_ms: 90_000 };
		},
		import: async (asked: CaptionsImport) => {
			app.asked = asked;
			return { id: 'made' };
		}
	}
}));
vi.mock('./newJobStart.svelte.js', () => ({
	join: async (...given: unknown[]) => void app.joined.push(given)
}));
vi.mock('./state.svelte.js', () => ({ refreshJobs: async () => undefined }));
vi.mock('./nav.svelte.js', () => ({ go: (to: unknown) => void app.went.push(to) }));

const { openImported, SubtitleFile, TranscriptsImport } =
	await import('./importTranscripts.svelte.js');

const preview = (over: Partial<CaptionsPreview> = {}): CaptionsPreview => ({
	format: 'srt',
	read_as: 'utf8',
	cues: 2,
	first: [],
	last: [],
	start_ms: 0,
	end_ms: 60_000,
	voices: [],
	names: [
		{ name: 'Imam', cues: 1 },
		{ name: 'Note', cues: 1 }
	],
	notes: [],
	...over
});
const recording = (doubt?: RecordingDoubt): RecordingLook => ({
	path: '/imam.mp3',
	file_name: 'imam.mp3',
	duration_ms: 61_000,
	...(doubt ? { doubt } : {})
});
const read = (path: string, over: Partial<CaptionsPreview> = {}, beside?: RecordingLook) => ({
	path,
	file_name: path.slice(1),
	found: { kind: 'subtitles' as const, preview: preview(over) },
	...(beside ? { recording: beside } : {})
});
const refused = (path: string): CaptionsLook => ({
	path,
	file_name: path.slice(1),
	found: { kind: 'refused', faults: [{ kind: 'no_cues' }], count: 1 }
});

beforeEach(() => {
	app.looks = {};
	app.measured = [];
	app.asked = null;
	app.joined = [];
	app.went = [];
});

describe('a subtitle file in the import', () => {
	it('goes with the recording beside it, unless its length says it is another’s', () => {
		const paired = (doubt?: RecordingDoubt) =>
			new SubtitleFile(read('/imam.srt', {}, recording(doubt))).recording?.path ?? null;
		expect(paired()).toBe('/imam.mp3');
		expect(paired({ kind: 'unmeasured' })).toBe('/imam.mp3');
		const lengths = { recording_ms: 20_000, subtitles_ms: 60_000 };
		expect(paired({ kind: 'ends_before', ...lengths })).toBeNull();
		expect(paired({ kind: 'goes_on', recording_ms: 9_000_000, subtitles_ms: 60_000 })).toBeNull();
	});

	it('measures a recording against where its last subtitle ends, the one beside it only once', async () => {
		const beside = recording({ kind: 'ends_before', recording_ms: 1, subtitles_ms: 60_000 });
		const file = new SubtitleFile(read('/imam.srt', {}, beside));
		await file.pair('/imam.mp3');
		expect(file.recording).toEqual(beside);
		expect(app.measured).toEqual([]);
		await file.pair('/other.mp3');
		expect(file.recording?.path).toBe('/other.mp3');
		expect(app.measured).toEqual([['/other.mp3', 60_000]]);
	});
});

describe('the import of transcripts', () => {
	it('lists a file once, and reads again one that could not be imported', async () => {
		app.looks = { '/a.srt': read('/a.srt'), '/b.srt': refused('/b.srt') };
		const asked = new TranscriptsImport();
		expect(await asked.add(['/a.srt', '/b.srt', '/page.jpg'])).toBe(2);
		expect(asked.files.map((f) => f.look.path)).toEqual(['/a.srt', '/b.srt']);
		expect(asked.ready.map((f) => f.look.path)).toEqual(['/a.srt']);
		// Its text put right meanwhile, it takes its own place; the first keeps what was said of it.
		asked.files[0].tick('Note', false);
		app.looks['/b.srt'] = read('/b.srt');
		await asked.add(['/a.srt', '/b.srt']);
		expect(asked.ready.map((f) => f.look.path)).toEqual(['/a.srt', '/b.srt']);
		expect([...asked.files[0].speakers]).toEqual(['Imam']);
		expect(await asked.add(['/page.jpg'])).toBe(0);
	});

	it('takes the languages the files say, each once, and the first file’s name', async () => {
		app.looks = {
			'/interview.fr.vtt': read('/interview.fr.vtt', { language: 'fr' }),
			'/b.vtt': read('/b.vtt', { language: 'fr' }),
			'/c.vtt': read('/c.vtt', { language: 'dyu' })
		};
		const asked = new TranscriptsImport();
		await asked.add(Object.keys(app.looks));
		expect(asked.languages).toEqual(['fr', 'dyu']);
		expect(asked.firstName).toBe('interview.fr');
	});

	it('imports what can be read, as it stands on screen, into the project it was asked from', async () => {
		app.looks = {
			'/a.srt': read('/a.srt', {}, recording()),
			'/b.srt': refused('/b.srt'),
			'/c.vtt': read('/c.vtt', { format: 'vtt', language: 'fr', names: [] })
		};
		const asked = new TranscriptsImport();
		await asked.add(Object.keys(app.looks));
		asked.files[0].tick('Note', false);
		asked.name = 'Two interviews';
		const project = { projectId: 'p', collectionId: null, name: 'Mosques', documents: {} };
		await asked.import(project as never);
		expect(app.asked).toEqual({
			name: 'Two interviews',
			files: [
				{ path: '/a.srt', speakers: ['Imam'], recording: '/imam.mp3' },
				{ path: '/c.vtt', speakers: [], recording: undefined }
			],
			languages: { mode: 'explicit', languages: ['fr'] }
		});
		expect(app.joined).toEqual([['made', project]]);
		// The language taken off is not said again from the file.
		asked.languages = [];
		await asked.import(undefined);
		expect(app.asked?.languages).toEqual({ mode: 'auto' });
	});

	it('opens one transcript in the review, several on their job’s page', () => {
		openImported({ id: 'j', sources: [{ id: 's' }] } as unknown as Job);
		openImported({ id: 'j', sources: [{ id: 's' }, { id: 't' }] } as unknown as Job);
		expect(app.went).toEqual([
			{ name: 'review', jobId: 'j', sourceId: 's' },
			{ name: 'jobs', jobId: 'j' }
		]);
	});
});
