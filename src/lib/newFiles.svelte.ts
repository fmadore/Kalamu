// What is new in the folders a project's documents came from (#589): how many files came into
// each, as last counted, so that a project's page says it at once when it is come back to, and
// what the dialog of new files works out of what a look found.

import type { InputKind } from './bindings/InputKind.js';
import type { NewCount } from './bindings/NewCount.js';
import type { NewFile } from './bindings/NewFile.js';
import type { NewFiles } from './bindings/NewFiles.js';
import type { ReadLike } from './bindings/ReadLike.js';
import type { Task } from './bindings/Task.js';
import { api } from './tauri.js';

const counts = $state<Record<string, NewCount[]>>({});
/** The project whose folders were last asked to be counted in. */
let counted: string | null = null;

/** The project's folders into which files came, as last counted. */
export function newIn(project: string): NewCount[] {
	return counts[project] ?? [];
}

/** Counts again, in the background: a folder on a network may take its time. */
export async function countNewFiles(project: string): Promise<void> {
	counted = project;
	try {
		const found = await api.countNewFiles(project);
		// None when a newer look, or the page left, stopped this one.
		if (found) counts[project] = found;
	} catch {
		// Said where the researcher asks for what is new, not over their page.
	}
}

/** The project's page is left: its folders are looked in no longer, unless another project's
 * are by now. */
export function stopCounting(project: string): void {
	if (counted !== project) return;
	counted = null;
	void api.stopLookingForNewFiles().catch(() => undefined);
}

/** A job whose set-up can read some of the files being added. */
export interface Alike {
	job: string;
	name: string;
	task: Task;
	files: NewFile[];
}

/** The jobs whose set-ups can read the files `ticked`, each with those it can, the one that
 * reads the most first. */
export function alike(like: ReadLike[], ticked: NewFile[]): Alike[] {
	const jobs = new Map<string, Alike & { kinds: InputKind[] }>();
	for (const { job_id, name, task, kind } of like) {
		const known = jobs.get(job_id);
		if (known) known.kinds.push(kind);
		else jobs.set(job_id, { job: job_id, name, task, files: [], kinds: [kind] });
	}
	return [...jobs.values()]
		.map(({ kinds, ...job }) => ({ ...job, files: ticked.filter((f) => kinds.includes(f.kind)) }))
		.filter((job) => job.files.length > 0)
		.sort((a, b) => b.files.length - a.files.length);
}

/** The files of a look as the researcher left them: those to add, and the new ones unticked,
 * which are left out. A new file is ticked and one left out before is not, until its box is
 * clicked: `switched` holds the paths of those clicked. */
export function sorted(
	found: NewFiles | null,
	switched: ReadonlySet<string>
): { add: NewFile[]; leave: NewFile[] } {
	const folders = found?.folders ?? [];
	const fresh = folders.flatMap((f) => f.new);
	const before = folders.flatMap((f) => f.left_out);
	return {
		add: [
			...fresh.filter((f) => !switched.has(f.path)),
			...before.filter((f) => switched.has(f.path))
		],
		leave: fresh.filter((f) => switched.has(f.path))
	};
}
