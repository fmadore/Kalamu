// An analysis whose fields quote the text, for qualitative analysis software (#285): which of a
// job's set-ups can be written as a REFI-QDA project, and what to say of the documents a file
// could not hold. The file itself is made in Rust.

import type { Job } from './bindings/Job.js';
import type { QdaLeftOut } from './bindings/QdaLeftOut.js';
import type { Setup } from './bindings/Setup.js';
import { listNames, type Messages } from './i18n/index.js';

/** The set-ups of an analysis whose fields quote the text, in the job's order; none for any
 * other task. */
export function quotingSetups(job: Job): Setup[] {
	if (job.task !== 'analysis') return [];
	return job.setups.filter((s) =>
		(s.prompt.schema?.fields ?? []).some((f) => f.kind.type === 'cited')
	);
}

/** The documents a file could not hold, a sentence for each reason, in the order the reasons
 * first come. */
export function leftOutLines(left: QdaLeftOut[], m: Messages): string[] {
	const reasons = [...new Set(left.map((l) => l.why))];
	return reasons.map((why) => {
		const names = left.filter((l) => l.why === why).map((l) => m.common.quoted(l.name));
		return m.qda.leftOut[why](listNames(names), names.length);
	});
}
