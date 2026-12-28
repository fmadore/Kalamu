import { describe, expect, it } from 'vitest';
import type { InputWarning } from './bindings/InputWarning.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { pagedSources, saySideways } from './newJobSides.svelte.js';

const file = (id: string, source: Partial<SourceFile>, warnings: InputWarning[] = []) =>
	({
		path: `${id}.pdf`,
		source: { id, kind: 'pdf', page_count: 3, derived_from: null, ...source } as SourceFile,
		warnings,
		error: null,
		pieces: null
	}) satisfies InspectedFile;
const low = (id: string): InputWarning => ({
	source_id: id,
	kind: 'low_resolution',
	pages: [1],
	dpi: 150
});
const lies = (id: string, pages: number[]): InputWarning => ({
	source_id: id,
	kind: 'sideways',
	pages
});

describe('pages lying on their side', () => {
	it('are looked for in PDFs and images of several pages, the photographs being seen apart', () => {
		const files = [
			file('pdf', {}),
			file('tiff', { kind: 'image', page_count: 12 }),
			file('photo', { kind: 'image', page_count: 1 }),
			file('heic', { kind: 'image', page_count: null }),
			file('audio', { kind: 'audio', page_count: null }),
			// An item's pages, cut out of a volume looked at when it was added.
			file('item', { derived_from: { job_id: 'j' } as SourceFile['derived_from'] }),
			{ path: 'gone.pdf', source: null, warnings: [], error: null, pieces: null }
		];
		expect(pagedSources(files).map((s) => s.id)).toEqual(['pdf', 'tiff']);
	});

	it('are said with the file’s other warnings, and no longer once they stand', () => {
		const files = [file('a', {}, [low('a')]), file('b', {}, [lies('b', [1])]), file('c', {})];
		saySideways(files, ['a', 'b'], [lies('a', [2]), { source_id: 'b', kind: 'blurred' }]);
		expect(files.map((f) => f.warnings)).toEqual([[low('a'), lies('a', [2])], [], []]);
		// Only the files asked about are touched.
		saySideways(files, ['c'], [lies('a', [3])]);
		expect(files[0].warnings).toEqual([low('a'), lies('a', [2])]);
	});
});
