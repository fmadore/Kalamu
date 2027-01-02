// What a job, or a document's reading, is shown as in the lists: its task, *Read a YouTube
// video* where a video was read, *Extract bibliographic references*, or an imported transcript. To
// the engine a video's transcript and one imported from a subtitle file are the task of recordings,
// a video's description that of texts, and the works a publication cites an analysis; neither a
// microphone nor "Analyse texts" would say what the researcher asked for. `m.task` and `Icon` know
// them all.

import type { InputKind } from './bindings/InputKind.js';
import type { JobSummary } from './bindings/JobSummary.js';
import type { Task } from './bindings/Task.js';
import type { Mode } from './newJob.js';

/** What New job calls a job, or an imported transcript (#674) or placed extraction (#699),
 * which New job offers no set-up for: no model ran. */
export type Shown = Mode | 'imported' | 'imported_ocr';

/** What a job is listed as. */
export function shownTask(
	job: Pick<JobSummary, 'task' | 'youtube' | 'references' | 'imported'>
): Shown {
	if (job.imported) return job.task === 'text_extraction' ? 'imported_ocr' : 'imported';
	if (job.references) return 'references';
	return job.youtube ? 'youtube' : job.task;
}

/** What a reading of a document of `kind` is shown as: of a YouTube video or of a subtitle file,
 * its transcript; of a PAGE/ALTO XML file, an imported extraction. An analysis keeps its name,
 * since most read the text rather than the file. */
export function shownReading(task: Task, kind: InputKind): Shown {
	if (task === 'text_extraction' && kind === 'ocr_xml') return 'imported_ocr';
	if (task !== 'audio_transcription') return task;
	return kind === 'youtube' ? 'youtube' : kind === 'captions' ? 'imported' : task;
}
