// Add from a digital library (IIIF) (#286): which pages are chosen, and what the manifest's
// description gives the document's. Reading the manifest, the address rule, the sizes asked and
// the fetching are Rust's; this only turns the researcher's choices into the shell's arguments.

import type { DescriptionField } from './bindings/DescriptionField.js';
import type { Offered } from './bindings/Offered.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Volume } from './bindings/Volume.js';
import type { Draft } from './described.js';
import type { Messages } from './i18n/index.js';

/** All the pages, or those from one place in the list to another (from 1, both included). */
export type PageChoice = { all: true } | { all: false; from: number; to: number };

/** The canvases chosen, by their place in the manifest, as the shell takes them: empty for all
 * of them. A range out of order is read the other way round; one past the list is cut to it. */
export function chosenPages(volume: Volume, choice: PageChoice): number[] {
	if (choice.all) return [];
	const count = volume.pages.length;
	const clamp = (n: number) => Math.min(Math.max(Math.round(n) || 1, 1), count);
	const [a, b] = [clamp(choice.from), clamp(choice.to)].sort((x, y) => x - y);
	return volume.pages.slice(a - 1, b).map((p) => p.index);
}

/** How many pages a choice fetches. */
export function chosenCount(volume: Volume, choice: PageChoice): number {
	const pages = chosenPages(volume, choice);
	return pages.length === 0 ? volume.pages.length : pages.length;
}

/** Where in the manifest a value offered came from, in the interface's words: the manifest's
 * own label for it, or what Kalamu read it from. */
export function offeredFrom(offered: Offered, m: Messages): string {
	const parts = m.library.fromParts as Record<string, string>;
	return m.library.fromManifest(parts[offered.from] ?? offered.from);
}

/** The description the values ticked make, added to what the document already holds: a part
 * the researcher filled stays theirs. */
export function describedBy(offered: Offered[], ticked: DescriptionField[], held: Draft): Draft {
	const out: Draft = { ...held };
	for (const o of offered) {
		if (ticked.includes(o.field) && !out[o.field]?.trim()) out[o.field] = o.value;
	}
	return out;
}

/** How many pages the shell asks the researcher to confirm, when its refusal says so; `null` for
 * any other failure. */
export function confirmAsked(error: unknown): number | null {
	if (typeof error !== 'object' || error === null) return null;
	const e = error as { id?: unknown; params?: Record<string, string> };
	if (e.id !== 'library.confirm_many') return null;
	const n = Number(e.params?.count);
	return Number.isFinite(n) && n > 0 ? n : null;
}

/** Whether a source holds pages fetched from a library: they lie in Kalamu's data folder, so
 * its results need a folder of the researcher's, as the engine requires. */
export function fromLibrary(source: SourceFile): boolean {
	return (source.pages ?? []).some((p) => !!p.origin);
}
