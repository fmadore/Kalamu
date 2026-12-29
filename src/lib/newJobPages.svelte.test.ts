import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { PrintedAt } from './bindings/PrintedAt.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { en } from './i18n/en/index.js';
import { hasSomePages, JobPages, withPagesOffered } from './newJobPages.svelte.js';
import { summarizeInput } from './newJobSummary.js';

/** What the app finds in each file, by its source's id; a file it cannot open is refused. */
const { bibliographyPages } = vi.hoisted(() => ({
	bibliographyPages: vi.fn<(source: SourceFile) => Promise<PrintedAt>>()
}));
vi.mock('./tauriReferences.js', () => ({ referencesApi: { bibliographyPages } }));

const file = (id: string, source: Partial<SourceFile> = {}): InspectedFile => ({
	path: `${id}.pdf`,
	source: { id, file_name: `${id}.pdf`, kind: 'pdf', page_count: 40, ...source } as SourceFile,
	warnings: [],
	error: null,
	pieces: null
});
const printed: Record<string, PrintedAt> = {
	thesis: { pages: [{ first: 31, last: 38 }], headings: ['Bibliographie'] },
	article: { pages: [{ first: 1, last: 40 }] },
	scan: { pages: [], without_text: true },
	essay: { pages: [] }
};

beforeEach(() => {
	bibliographyPages.mockReset();
	bibliographyPages.mockImplementation(async (source) => {
		const found = printed[source.id];
		if (!found) throw { id: 'media.read' };
		return found;
	});
});

/** New job's pages over these files, the pages of all of them offered but where told. */
function over(files: InspectedFile[], offered = files.flatMap((f) => f.source?.id ?? [])) {
	const kept = $state(files);
	return {
		files: kept,
		pages: new JobPages(
			() => kept,
			() => new Set(offered)
		)
	};
}
const chosen = (files: InspectedFile[], id: string) =>
	files.find((f) => f.source?.id === id)?.source?.chosen_pages;

describe('the pages chosen in New job’s files', () => {
	it('can be some of a PDF’s or a text’s, never of a file of one page', () => {
		expect(hasSomePages({ kind: 'pdf', page_count: 2 })).toBe(true);
		expect(hasSomePages({ kind: 'pdf', page_count: 1 })).toBe(false);
		expect(hasSomePages({ kind: 'image', page_count: null })).toBe(false);
		// A text's pages, or its passages, are not counted before it is read.
		expect(hasSomePages({ kind: 'text', page_count: null })).toBe(true);
	});

	it('are left aside while the prompts chosen read the file whole', () => {
		const pages = [{ first: 3, last: 4 }];
		const sources = [
			file('a', { chosen_pages: pages }).source!,
			file('b', { chosen_pages: pages }).source!
		];
		const read = withPagesOffered(sources, new Set(['b']));
		expect(read.map((s) => s.chosen_pages)).toEqual([undefined, pages]);
		// The form keeps them, for a prompt that reads page by page chosen again.
		expect(sources[0].chosen_pages).toEqual(pages);
	});

	it('are those a file’s bibliography is on, looked for one file after another', async () => {
		const { files, pages } = over([
			file('thesis'),
			file('article'),
			file('scan'),
			file('essay'),
			file('picture', { kind: 'image', page_count: 1 }),
			file('leaf', { page_count: 1 })
		]);
		// Neither a picture nor a file of one page is looked in.
		expect(pages.searchable.map((s) => s.id)).toEqual(['thesis', 'article', 'scan', 'essay']);
		expect(pages.waiting).toHaveLength(4);
		const looking = pages.find(pages.waiting);
		expect(pages.looking).toEqual({ at: 0, total: 4 });
		await looking;
		expect(pages.looking).toBeNull();
		expect(chosen(files, 'thesis')).toEqual([{ first: 31, last: 38 }]);
		// Every page of a file is no choice: it stays read whole.
		expect(chosen(files, 'article')).toBeUndefined();
		expect(pages.waiting).toEqual([]);
		expect(pages.narrowed.map((s) => s.id)).toEqual(['thesis']);
		const missed = files.filter((f) => f.source && pages.missed(f.source));
		expect(missed.map((f) => f.source!.id)).toEqual(['scan', 'essay']);
	});

	it('are not said missing in a file that could not be opened, nor where some were chosen', async () => {
		const { files, pages } = over([file('gone'), file('essay')]);
		await pages.find(pages.waiting);
		expect(pages.found.get('gone')).toEqual({ failed: { id: 'media.read' } });
		expect(pages.missed(files[0].source!)).toBe(false);
		expect(pages.missed(files[1].source!)).toBe(true);
		pages.choose('essay', [{ first: 40, last: 40 }]);
		expect(pages.missed(files[1].source!)).toBe(false);
	});

	it('stop being looked for when asked, keeping those found', async () => {
		const { files, pages } = over([file('thesis'), file('essay')]);
		let answer: (found: PrintedAt) => void = () => {};
		bibliographyPages.mockImplementationOnce(() => new Promise((done) => (answer = done)));
		const looking = pages.find(pages.waiting);
		pages.stop();
		expect(pages.looking).toBeNull();
		answer(printed.thesis);
		await looking;
		expect(chosen(files, 'thesis')).toEqual([{ first: 31, last: 38 }]);
		expect(bibliographyPages).toHaveBeenCalledTimes(1);
		expect(pages.waiting.map((s) => s.id)).toEqual(['essay']);
	});

	it('are every page again when asked, and can be looked for again', async () => {
		const { files, pages } = over([file('thesis')]);
		await pages.find(pages.waiting);
		pages.readWhole(pages.narrowed);
		expect(chosen(files, 'thesis')).toBeUndefined();
		expect(pages.waiting.map((s) => s.id)).toEqual(['thesis']);
	});

	it('are what Start says the job reads, of all there are', () => {
		const input = (...sources: SourceFile[]) =>
			summarizeInput({
				sources,
				mode: 'references',
				sample: false,
				paged: true,
				samplePages: 3,
				sampleSpread: false,
				lengthUnknown: false,
				m: en
			});
		const some = file('a', { chosen_pages: [{ first: 31, last: 38 }] }).source!;
		expect(input(some)).toBe('1 file · 8 of 40 pages');
		expect(input(some, file('b').source!)).toBe('2 files · 48 of 80 pages');
		expect(input(file('b').source!)).toBe('1 file · 40 pages');
	});
});
