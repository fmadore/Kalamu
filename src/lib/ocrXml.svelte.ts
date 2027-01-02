// PAGE XML and ALTO XML files among those a researcher adds to New job or to a project (#699):
// each already holds a placed extraction, so no task reads it and it is imported instead. Those
// left out of what was added, and the import dialog when it is open.

import type { Expanded } from './bindings/Expanded.js';

export class OcrXmlFiles {
	/** Those named among the last files added, and not added with them. */
	aside = $state.raw<string[]>([]);
	/** Those the import is open on, none when it opens empty; null while it is closed. */
	importing = $state.raw<string[] | null>(null);

	/** Looks for PAGE/ALTO XML among the files `given`, once sorted: the import opens on them
	 * when there is nothing else (no task files, no refused files, no subtitles). Inside a folder
	 * alongside scans or PDFs, stray XML files stay silent unless explicitly picked. */
	take(given: string[], expanded: Expanded): void {
		const found = expanded.ocr_xml ?? [];
		const others =
			expanded.paths.length + expanded.refused.length + (expanded.captions?.length ?? 0);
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
