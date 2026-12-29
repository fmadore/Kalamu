import { describe, expect, it } from 'vitest';
import { countsBySource, doubtText, recounted, warningText } from './fileNotes.js';
import type { InspectedFile } from './bindings/InspectedFile.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { en, fr } from './i18n/index.js';

describe('new job form', () => {
	it('words input warnings', () => {
		const text = warningText({ source_id: 'x', kind: 'double_page_spread', pages: [2, 3] }, en);
		expect(text).toContain('page 2, 3');
	});

	it('says how a text not saved as UTF-8 is read, and what to do for another language', () => {
		const w = { source_id: 'x', kind: 'not_utf8' as const };
		expect(warningText(w, en)).toContain('reads it as Windows-1252');
		expect(warningText(w, en)).toContain('save it as UTF-8');
		expect(warningText(w, fr)).toContain('le lit en Windows-1252');
	});

	it('counts the pictures and comments a word processor’s file holds, which are not read', () => {
		const said = (pictures: number, comments: number) =>
			[en, fr].map((m) =>
				warningText({ source_id: 'x', kind: 'only_words', pictures, comments }, m)
			);
		expect(said(3, 2)).toEqual([
			'3 pictures and 2 comments not read',
			'3 images et 2 commentaires non lus'
		]);
		expect(said(1, 0)).toEqual(['1 picture not read', '1 image non lue']);
		expect(said(2, 0)).toEqual(['2 pictures not read', '2 images non lues']);
		expect(said(0, 1)).toEqual(['1 comment not read', '1 commentaire non lu']);
		expect(said(1, 1)).toEqual([
			'1 picture and 1 comment not read',
			'1 image et 1 commentaire non lus'
		]);
	});

	it('names pages and suggests Extract text when a PDF text layer cannot be read', () => {
		const w = { source_id: 'x', kind: 'unreadable_text_layer' as const, pages: [2, 6] };
		expect(warningText(w, en)).toContain('page 2, 6');
		expect(warningText(w, en)).toContain('Extract text');
		expect(warningText(w, fr)).toContain('page 2, 6');
		expect(warningText(w, fr)).toContain('Extraire le texte');
	});

	it('says what to do in Turn or crop… for pages turned or cropped, not what it did', () => {
		const spread = { source_id: 'x', kind: 'double_page_spread' as const, pages: [2] };
		const low = { source_id: 'x', kind: 'low_resolution' as const, pages: [1], dpi: 102 };
		const prepared = new Set([1, 2]);
		expect(warningText(spread, en, undefined, prepared)).toContain('tick Two pages side by side');
		expect(warningText(spread, en)).toContain('Split them before running');
		expect(warningText(low, en, undefined, prepared)).toContain('Crop less in Turn or crop…');
		expect(warningText(low, en, undefined, new Set([2]))).toContain('Rescan at 300 dpi');
	});

	it('names both photographs of one page, the earlier first', () => {
		const names: Record<string, string> = { a: 'IMG_0142.jpg', b: 'IMG_0143.jpg' };
		const text = warningText(
			{ source_id: 'b', kind: 'same_page', other: 'a', keep: 'b', clearly_sharper: true },
			en,
			(id) => names[id]
		);
		expect(text).toBe('IMG_0142.jpg and IMG_0143.jpg look like the same page');
		expect(warningText({ source_id: 'a', kind: 'blurred' }, en, (id) => names[id])).toBe(
			'IMG_0142.jpg looks blurred'
		);
	});

	it('names the pages lying on their side, and says when only some were looked at', () => {
		const sideways = (pages: number[], looked_at?: number) =>
			warningText({ source_id: 'a', kind: 'sideways', pages, looked_at }, en);
		expect(sideways([2, 5])).toBe(
			'Looks turned on its side (page 2, 5): its lines run from top to bottom. Models misread such a page, in words that look right.'
		);
		expect(sideways([5], 24)).toContain('24 of the file’s pages were looked at');
	});

	it('counts a long recording’s pieces with the models chosen, once the estimate says', () => {
		const file: InspectedFile = {
			path: 'interview.m4a',
			source: { id: 'rec' } as SourceFile,
			warnings: [{ source_id: 'rec', kind: 'long_recording', minutes: 150, pieces: 8 }],
			error: null,
			pieces: 8
		};
		// Before the estimate, twenty minutes a piece, as the file was added.
		const of = (id: string) => countsBySource([{ source_id: id, pieces: 3, piece_minutes: 60 }]);
		expect(recounted(file, countsBySource([]))).toBe(file);
		const counted = recounted(file, of('rec'));
		expect(counted.pieces).toBe(3);
		expect(warningText(counted.warnings[0], en)).toContain('sent in 3 pieces');
		// Another file's count leaves it as it was.
		expect(recounted(file, of('other'))).toBe(file);
	});
});

describe('the recording an imported transcript is paired with', () => {
	it('says where each ends when their lengths do not go together', () => {
		const recording = { path: '/a.mp3', file_name: 'a.mp3', duration_ms: 21_000 };
		expect(doubtText(recording, en)).toBeNull();
		const lengths = { recording_ms: 21_000, subtitles_ms: 38_000 };
		for (const kind of ['ends_before', 'goes_on'] as const) {
			const said = doubtText({ ...recording, doubt: { kind, ...lengths } }, en);
			expect(said).toContain('00:00:21');
			expect(said).toContain('00:00:38');
		}
		expect(doubtText({ ...recording, doubt: { kind: 'unmeasured' } }, fr)).toBe(
			fr.transcripts.doubts.unmeasured
		);
	});
});
