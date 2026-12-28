// New job's pages chosen in its files (#664): typed under a file's row, or those of its
// bibliography, looked for in the text it has. Kalamu looks on this computer and asks no model;
// what it finds is a proposal, which the researcher sees beside each file and corrects there.

import { SvelteMap } from 'svelte/reactivity';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { PageRange } from './bindings/PageRange.js';
import type { PrintedAt } from './bindings/PrintedAt.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { allPages } from './pageRanges.js';
import { referencesApi } from './tauriReferences.js';

/** What looking for a file's bibliography gave. */
export type Looked = PrintedAt | { failed: unknown };

/** How often the pages found are put on the files while others are still looked in: each time,
 * the job is resolved and priced again. */
const SHOWN_EVERY_MS = 700;

/** Whether some pages of a file can be read and not others: a text has pages or passages, which
 * are not counted before it is read. */
export function hasSomePages(source: Pick<SourceFile, 'kind' | 'page_count'>): boolean {
	return source.kind === 'text' || (source.page_count ?? 1) > 1;
}

/** Whether a file may have a text to look for its bibliography in; a picture has none. */
const hasText = (source: SourceFile) => source.kind === 'pdf' || source.kind === 'text';

/** The sources as the job is to read them: with every page where Rust says none can be chosen,
 * since the set-ups chosen read the file whole. */
export function withPagesOffered(
	sources: SourceFile[],
	offered: ReadonlySet<string>
): SourceFile[] {
	return sources.map((source) =>
		source.chosen_pages && !offered.has(source.id) ? { ...source, chosen_pages: undefined } : source
	);
}

export class JobPages {
	readonly #files: () => InspectedFile[];
	readonly #offered: () => ReadonlySet<string>;
	/** The file being looked in, among how many; null when none is. */
	looking = $state.raw<{ at: number; total: number } | null>(null);
	/** What was found in each file looked in, by its source's id. */
	readonly found = new SvelteMap<string, Looked>();
	/** The files whose bibliography can be looked for. */
	readonly searchable = $derived.by(() => {
		const offered = this.#offered();
		return this.#files().flatMap(({ source }) =>
			source && offered.has(source.id) && hasText(source) && hasSomePages(source) ? [source] : []
		);
	});
	/** Those still to look in: none of their pages is chosen yet. */
	readonly waiting = $derived(
		this.searchable.filter((s) => !s.chosen_pages?.length && !this.found.has(s.id))
	);
	/** Those only some pages of which are read. */
	readonly narrowed = $derived(this.searchable.filter((s) => s.chosen_pages?.length));
	#run = 0;

	/** `offered` gives the sources whose pages can be chosen, by their ids. */
	constructor(files: () => InspectedFile[], offered: () => ReadonlySet<string>) {
		this.#files = files;
		this.#offered = offered;
	}

	/** Whether this file was looked in and nothing found, so every page of it is read. */
	missed(source: SourceFile): boolean {
		const looked = this.found.get(source.id);
		return looked !== undefined && !source.chosen_pages?.length && !('failed' in looked)
			? looked.pages.length === 0
			: false;
	}

	/** Looks for the bibliography of these files, one after another, and has the job read the
	 * pages it is on. */
	async find(sources: SourceFile[]): Promise<void> {
		const run = ++this.#run;
		const asked = $state.snapshot(sources) as SourceFile[];
		let ready: [string, Looked][] = [];
		let shown = performance.now();
		const show = () => {
			for (const [id, looked] of ready) {
				this.found.set(id, looked);
				if (!('failed' in looked)) this.choose(id, looked.pages);
			}
			ready = [];
			shown = performance.now();
		};
		for (const [at, source] of asked.entries()) {
			this.looking = { at, total: asked.length };
			const looked = await referencesApi
				.bibliographyPages(source)
				.catch((failed: unknown): Looked => ({ failed }));
			ready.push([source.id, looked]);
			if (run !== this.#run) return show();
			if (performance.now() - shown > SHOWN_EVERY_MS) show();
		}
		show();
		this.looking = null;
	}

	/** Stops looking: what was found stays, the other files are read whole. */
	stop() {
		this.#run++;
		this.looking = null;
	}

	/** Has the job read these pages of a file: every page when there is none, or when they are all
	 * of them. */
	choose(sourceId: string, pages: PageRange[]) {
		const source = this.#files().find((f) => f.source?.id === sourceId)?.source;
		if (!source) return;
		const all = pages.length === 0 || allPages(pages, source.page_count);
		source.chosen_pages = all ? undefined : pages;
	}

	/** Every page of these files again, and none of them looked in. */
	readWhole(sources: SourceFile[]) {
		for (const source of sources) {
			this.found.delete(source.id);
			this.choose(source.id, []);
		}
	}
}
