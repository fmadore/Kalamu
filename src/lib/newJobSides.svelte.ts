// New job's files looked at for pages lying on their side (#607): the PDFs and the images of
// several pages, whose pages the engine draws small, off the interface's thread. Each file is
// looked at once, after it is added; a photograph of its own is seen while it is checked against
// the others (`newJobPhotos`). What is found goes among the file's warnings, which the engine
// makes again when its pages are turned.

import type { InputWarning } from './bindings/InputWarning.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { api } from './tauri.js';

/** Waits this long after files are added before looking, so a folder added in several steps is
 * looked at at once. */
const SETTLE_MS = 400;

/** The files whose pages may lie on their side and are not seen with the photographs: the PDFs,
 * and the images of several pages. */
export function pagedSources(files: InspectedFile[]): SourceFile[] {
	return files.flatMap(({ source }) =>
		source &&
		!source.derived_from &&
		(source.kind === 'pdf' || (source.kind === 'image' && (source.page_count ?? 1) > 1))
			? [source]
			: []
	);
}

/** Puts what was seen of the files `asked` (by source id) among their warnings: the pages that
 * lie on their side, and nothing said before of those that no longer do. */
export function saySideways(
	files: InspectedFile[],
	asked: Iterable<string>,
	found: readonly InputWarning[]
): void {
	const about = new Map(found.filter((w) => w.kind === 'sideways').map((w) => [w.source_id, w]));
	const looked = new Set(asked);
	for (const file of files) {
		if (!file.source || !looked.has(file.source.id)) continue;
		const now = about.get(file.source.id);
		if (!now && !file.warnings.some((w) => w.kind === 'sideways')) continue;
		const others = file.warnings.filter((w) => w.kind !== 'sideways');
		file.warnings = now ? [...others, now] : others;
	}
}

export class JobSides {
	checking = $state(false);
	#asked = new Set<string>();
	#run = 0;

	/** `files` gives the files to look at, `wait` whether to leave them for now, and `found`
	 * takes what was seen of those asked about. Called while New job is set up, so its effect
	 * ends with it. */
	constructor(
		files: () => SourceFile[],
		wait: () => boolean,
		found: (asked: string[], warnings: InputWarning[]) => void
	) {
		$effect(() => {
			// Files added while others are looked at wait for these to be done.
			if (this.checking || wait()) return;
			const wanted = files().filter((s) => !this.#asked.has(s.id));
			if (wanted.length === 0) return;
			const sources = $state.snapshot(wanted) as SourceFile[];
			const timer = setTimeout(() => void this.#look(sources, found), SETTLE_MS);
			return () => clearTimeout(timer);
		});
	}

	async #look(
		sources: SourceFile[],
		found: (asked: string[], warnings: InputWarning[]) => void
	): Promise<void> {
		const run = ++this.#run;
		const asked = sources.map((s) => s.id);
		for (const id of asked) this.#asked.add(id);
		this.checking = true;
		try {
			const warnings = await api.checkSides(sources);
			if (warnings && run === this.#run) found(asked, warnings);
		} catch {
			// A look that cannot be taken says nothing: the pages are sent as they are.
		} finally {
			if (run === this.#run) this.checking = false;
		}
	}

	/** Forgets a look still being taken, when New job is left: `JobPhotos.stop` stops it. */
	stop() {
		this.#run++;
		this.checking = false;
	}
}
