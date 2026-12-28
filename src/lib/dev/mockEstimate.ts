// What a job of the sample data should cost: its pages, texts and minutes at the model list's
// prices, counted so that Gemini Helium's page costs what Kalamu's own estimate says
// (crates/catalog/src/cost.rs), and any other near it. A picture taken of the preview then shows
// a price that can be true (#593). Development builds only.

import type { EstimateRequest } from '../bindings/EstimateRequest.js';
import type { ModelInfo } from '../bindings/ModelInfo.js';
import type { SourceFile } from '../bindings/SourceFile.js';

/** The tokens read and written for a page, a text beside its own words, and a minute of speech:
 *  the instructions, and a little thinking, are among them. */
const PAGE = { read: 1_700, written: 1_376 };
const TEXT = { read: 600, written: 1_500 };
const MINUTE = { read: 1_500, written: 250 };
const CHARS_PER_TOKEN = 4;

/** The numbers of the pages chosen in a source; none when every page is read. */
export function chosenPages(source: SourceFile | undefined): number[] | undefined {
	return source?.chosen_pages?.flatMap(({ first, last }) =>
		Array.from({ length: last - first + 1 }, (_, i) => first + i)
	);
}

/** The pages of the PDFs and pictures a job reads: all of them, those chosen, or the few it
 * tries. */
export function pagesRead({ sources, sample_pages }: EstimateRequest): number {
	const count = (s: SourceFile) => chosenPages(s)?.length ?? s.page_count ?? 1;
	return sources
		.filter((s) => s.kind === 'pdf' || s.kind === 'image')
		.reduce((sum, s) => sum + Math.min(count(s), sample_pages ?? Infinity), 0);
}

/** The job's price in US dollars; none for a model with no published one. */
export function jobPrice({ pricing }: ModelInfo, request: EstimateRequest): number | null {
	const pages = pagesRead(request);
	const texts = request.sources.filter((s) => s.kind === 'text');
	const minutes = request.sources.reduce((sum, s) => sum + (s.duration_ms ?? 0) / 60_000, 0);
	if (pricing.per_page) return pages * pricing.per_page;
	if (pricing.per_minute) return minutes * pricing.per_minute;
	if (!pricing.input_per_mtok || !pricing.output_per_mtok) return null;
	const words = texts.reduce((sum, s) => sum + s.size_bytes, 0) / CHARS_PER_TOKEN;
	const read = pages * PAGE.read + texts.length * TEXT.read + words + minutes * MINUTE.read;
	const written = pages * PAGE.written + texts.length * TEXT.written + minutes * MINUTE.written;
	return (read * pricing.input_per_mtok + written * pricing.output_per_mtok) / 1_000_000;
}
