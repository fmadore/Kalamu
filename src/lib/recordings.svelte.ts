// The recordings a job's imported transcripts are paired with (#674), as its page and its review
// show them: read once, then as the researcher pairs another in its place or takes it away. The
// recording stays where it lies and is only ever played from there.

import { SvelteMap } from 'svelte/reactivity';
import { Action } from './action.svelte.js';
import type { RecordingLook } from './bindings/RecordingLook.js';
import { messages } from './i18n/index.js';
import { toast } from './toast.svelte.js';
import { transcriptsApi } from './tauriTranscripts.js';

export class Recordings {
	/** Whether they were read: until then nothing is said of a transcript's recording. */
	ready = $state(false);
	/** Reading them and pairing, what went wrong said where they are shown. */
	readonly action = new Action();
	/** Each by the source of the transcript it is of. */
	readonly #of = new SvelteMap<string, RecordingLook>();
	readonly #jobId: string;

	constructor(jobId: string) {
		this.#jobId = jobId;
	}

	load(): Promise<boolean> {
		return this.action.run(async () => {
			const paired = await transcriptsApi.recordings(this.#jobId);
			for (const { source_id, recording } of paired) this.#of.set(source_id, recording);
			this.ready = true;
		});
	}

	of(sourceId: string): RecordingLook | null {
		return this.#of.get(sourceId) ?? null;
	}

	/** Pairs the recording at `path` with a transcript, in place of any other. */
	pair(sourceId: string, path: string): Promise<boolean> {
		return this.action.run(async () => {
			const recording = await transcriptsApi.pair(this.#jobId, sourceId, path);
			if (!recording) return;
			this.#of.set(sourceId, recording);
			toast(messages().transcripts.paired(recording.file_name));
		});
	}

	unpair(sourceId: string): Promise<boolean> {
		return this.action.run(async () => {
			await transcriptsApi.pair(this.#jobId, sourceId, null);
			this.#of.delete(sourceId);
			toast(messages().transcripts.unpaired);
		});
	}
}
