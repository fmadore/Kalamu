// An analysis whose fields quote the text, for qualitative analysis software (#285): which of a
// job's set-ups can be written as a REFI-QDA project. The file itself is made in Rust.

import type { Job } from './bindings/Job.js';
import type { Setup } from './bindings/Setup.js';

/** The set-ups of an analysis whose fields quote the text, in the job's order; none for any
 * other task. */
export function quotingSetups(job: Job): Setup[] {
	if (job.task !== 'analysis') return [];
	return job.setups.filter((s) =>
		(s.prompt.schema?.fields ?? []).some((f) => f.kind.type === 'cited')
	);
}
