// Transcripts imported from subtitle files (#674), as the import holds them until it is done: each
// file as it was read, who speaks in it and the recording it goes with; then the languages spoken
// and the job's name. The engine reads the files and makes the job, finished as it is made. No
// model is asked and nothing is sent.

import { SvelteSet } from 'svelte/reactivity';
import type { CaptionsLook } from './bindings/CaptionsLook.js';
import type { CaptionsPreview } from './bindings/CaptionsPreview.js';
import type { Job } from './bindings/Job.js';
import type { RecordingLook } from './bindings/RecordingLook.js';
import { go } from './nav.svelte.js';
import { join } from './newJobStart.svelte.js';
import { refreshJobs, type FromProject } from './state.svelte.js';
import { api } from './tauri.js';
import { transcriptsApi } from './tauriTranscripts.js';

/** Whether a recording's length says it is another transcript's. One that could not be measured
 * may well be the right one. */
const another = (recording: RecordingLook) =>
	recording.doubt !== undefined && recording.doubt.kind !== 'unmeasured';

/** A subtitle file, and what the researcher said of it. */
export class SubtitleFile {
	readonly look: CaptionsLook;
	/** What it holds; null when it cannot be imported. */
	readonly preview: CaptionsPreview | null;
	/** The names found among its words that are speakers': each, until it is unticked. */
	readonly speakers: SvelteSet<string>;
	/** The recording it goes with: the one that lies beside it to begin with, unless its length
	 * says it is another's. */
	recording = $state.raw<RecordingLook | null>(null);

	constructor(look: CaptionsLook) {
		this.look = look;
		this.preview = look.found.kind === 'subtitles' ? look.found.preview : null;
		this.speakers = new SvelteSet(this.preview?.names.map((n) => n.name));
		if (look.recording && !another(look.recording)) this.recording = look.recording;
	}

	tick(name: string, speaks: boolean) {
		if (speaks) this.speakers.add(name);
		else this.speakers.delete(name);
	}

	/** Pairs the recording at `path` with it: the one beside it is known already. */
	async pair(path: string): Promise<void> {
		const beside = this.look.recording;
		this.recording =
			beside?.path === path
				? beside
				: await transcriptsApi.lookAtRecording(path, this.preview?.end_ms ?? 0);
	}
}

/** Opens what was just imported: one transcript in the review, several on their job's page. */
export function openImported(job: Job): void {
	const [first, ...others] = job.sources;
	if (others.length > 0) go({ name: 'jobs', jobId: job.id });
	else go({ name: 'review', jobId: job.id, sourceId: first.id });
}

export class TranscriptsImport {
	files = $state<SubtitleFile[]>([]);
	/** The languages spoken: those the files say to begin with. */
	languages = $state<string[]>([]);
	/** The job's name; blank, it takes the first file's. */
	name = $state('');
	/** Those that can be imported. */
	readonly ready = $derived(this.files.filter((f) => f.preview !== null));
	readonly firstName = $derived((this.ready[0]?.look.file_name ?? '').replace(/\.(srt|vtt)$/i, ''));

	/** Reads subtitle files, given or found in the folders given, and lists each once: one that
	 * could not be imported is read again, corrected meanwhile. How many there were. */
	async add(given: string[]): Promise<number> {
		const found = (await api.expandPaths(given, null)).captions ?? [];
		const listed = new Set(this.ready.map((f) => f.look.path));
		const fresh = found.filter((path) => !listed.has(path));
		if (fresh.length === 0) return found.length;
		const read = (await transcriptsApi.look(fresh)).map((look) => new SubtitleFile(look));
		const again = new Set(read.map((f) => f.look.path));
		this.files = [...this.files.filter((f) => !again.has(f.look.path)), ...read];
		for (const { preview } of read) {
			const says = preview?.language;
			if (says && !this.languages.includes(says)) this.languages = [...this.languages, says];
		}
		return found.length;
	}

	remove(file: SubtitleFile) {
		this.files = this.files.filter((f) => f !== file);
	}

	/** Makes one finished job of the files that can be imported, all of them or none, in the
	 * project it was asked from. */
	async import(project: FromProject | undefined): Promise<Job> {
		const languages = $state.snapshot(this.languages);
		const job = await transcriptsApi.import({
			name: this.name,
			files: this.ready.map((f) => ({
				path: f.look.path,
				speakers: [...f.speakers],
				recording: f.recording?.path
			})),
			// What is on screen, none included, rather than what the files say.
			languages: languages.length > 0 ? { mode: 'explicit', languages } : { mode: 'auto' }
		});
		await join(job.id, project);
		await refreshJobs();
		return job;
	}
}
