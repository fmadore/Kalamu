// The pages of a document a job reads when the researcher chose some (#664), its bibliography's
// for one: how they are written in a field, shown and counted. What is typed is read by Rust
// (`typed_pages`, `kalamu_core::page_ranges`), which refuses pages the document does not have.

import type { PageRange } from './bindings/PageRange.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { Messages } from './i18n/index.js';

const written = (pages: readonly PageRange[], dash: string) =>
	pages.map((r) => (r.first === r.last ? `${r.first}` : `${r.first}${dash}${r.last}`)).join(', ');

/** The pages as they are typed: "24-31, 60". */
export const typedPages = (pages: readonly PageRange[]): string => written(pages, '-');

/** The pages as they are shown: "24–31, 60". */
export const shownPages = (pages: readonly PageRange[]): string => written(pages, '–');

/** Every page of a document of `count`, when these are all of them. */
export function allPages(pages: readonly PageRange[], count: number | null): boolean {
	return count !== null && pages.length === 1 && pages[0].first <= 1 && pages[0].last >= count;
}

/** The pages a job reads of a source: those chosen, or all it has; null while not known, for a
 * text or a recording. */
export function pagesToRead(
	source: Pick<SourceFile, 'page_count' | 'chosen_pages'>
): number | null {
	const chosen = source.chosen_pages ?? [];
	if (chosen.length === 0) return source.page_count;
	return chosen.reduce((sum, r) => sum + r.last - r.first + 1, 0);
}

/** What is read of a source, beside its name: "60 pages", or "pages 24–31 of 60"; empty for one
 * without pages, unless some of its passages were chosen. */
export function pagesWords(
	source: Pick<SourceFile, 'page_count' | 'chosen_pages'>,
	m: Messages
): string {
	const chosen = source.chosen_pages ?? [];
	if (chosen.length > 0) return m.newJob.pagesChosen(shownPages(chosen), source.page_count);
	return source.page_count ? m.newJob.pages(source.page_count) : '';
}
