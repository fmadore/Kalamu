// The subtitle files among those a researcher adds to New job or to a project (#674): each
// already holds a transcript, so no task reads it and it is imported instead. Those left out of
// what was added, and the import when it is open.

import type { Expanded } from './bindings/Expanded.js';

export class Subtitles {
	/** Those named among the last files added, and not added with them. */
	aside = $state.raw<string[]>([]);
	/** Those the import is open on, none when it opens empty; null while it is closed. */
	importing = $state.raw<string[] | null>(null);

	/** Looks for them among the files `given`, once sorted: the import opens on them when there is
	 * nothing else. One met in a folder beside other files is most often a recording's own, written
	 * by Kalamu or another program: nothing is said of it. */
	take(given: string[], expanded: Expanded): void {
		const found = expanded.captions ?? [];
		const others =
			expanded.paths.length + expanded.refused.length + (expanded.ocr_xml?.length ?? 0);
		if (found.length > 0 && others === 0) {
			this.aside = [];
			this.importing = found;
		} else {
			this.aside = found.filter((path) => given.includes(path));
		}
	}

	open(paths: string[] = []): void {
		this.importing = paths;
	}

	/** The import closed: those left out are no longer offered once it made a job. */
	closed(imported: boolean): void {
		this.importing = null;
		if (imported) this.aside = [];
	}
}
