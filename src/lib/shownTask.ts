// What a job, or a document's reading, is shown as in the lists: its task, *Read a YouTube
// video* where a video was read, or *Extract bibliographic references*. To the engine a video's
// transcript is the task of recordings, its description that of texts, and the works a publication
// cites an analysis; neither a microphone nor "Analyse texts" would say what the researcher asked
// for, which is what New job calls it. `m.task` and `Icon` know them all.

import type { InputKind } from './bindings/InputKind.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { Task } from './bindings/Task.js';
import type { Mode } from './newJob.js';

/** What a job is listed as. */
export function shownTask(job: Pick<JobSummary, 'task' | 'youtube' | 'references'>): Mode {
	if (job.references) return 'references';
	return job.youtube ? 'youtube' : job.task;
}

/** What a reading of a document of `kind` is shown as: of a YouTube video, its transcript. An
 * analysis keeps its name, since most read the transcript's text rather than the video. */
export function shownReading(task: Task, kind: InputKind): Mode {
	return kind === 'youtube' && task === 'audio_transcription' ? 'youtube' : task;
}
