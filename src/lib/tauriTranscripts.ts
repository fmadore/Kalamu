// The bridge's commands for transcripts imported from subtitle files (#674): the files looked at,
// imported as one finished job, and the recordings they were made of. No model is asked and
// nothing is sent.

import type { CaptionsImport } from './bindings/CaptionsImport.js';
import type { CaptionsLook } from './bindings/CaptionsLook.js';
import type { Job } from './bindings/Job.js';
import type { PairedRecording } from './bindings/PairedRecording.js';
import type { RecordingLook } from './bindings/RecordingLook.js';
import { invoke } from './tauriCore.js';

export const transcriptsApi = {
	/** What each subtitle file holds, or why it cannot be imported, and the recording beside it. */
	look: (paths: string[]) => invoke<CaptionsLook[]>('look_at_captions', { paths }),
	/** A recording chosen for a transcript whose last subtitle ends at `subtitlesMs`. */
	lookAtRecording: (path: string, subtitlesMs: number) =>
		invoke<RecordingLook>('look_at_recording', { path, subtitlesMs }),
	/** Imports the files as one finished job: all of them, or none. */
	import: (asked: CaptionsImport) => invoke<Job>('import_captions', { import: asked }),
	/** The recordings a job's imported transcripts are paired with. */
	recordings: (jobId: string) => invoke<PairedRecording[]>('paired_recordings', { jobId }),
	/** Pairs a recording with a transcript, in place of any other; null takes it away. */
	pair: (jobId: string, sourceId: string, recording: string | null) =>
		invoke<RecordingLook | null>('pair_recording', { jobId, sourceId, recording })
};
