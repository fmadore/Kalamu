import { describe, expect, it } from 'vitest';
import type { Expanded } from './bindings/Expanded.js';
import type { Refused } from './bindings/Refused.js';
import { Subtitles } from './subtitles.svelte.js';

const srt = '/Interviews/imam.srt';
const vtt = '/Interviews/market.vtt';
const expanded = (over: Partial<Expanded>): Expanded => ({ paths: [], refused: [], ...over });

describe('subtitle files among those added to New job or a project', () => {
	it('open the import when nothing else was given, a folder’s own included', () => {
		const subtitles = new Subtitles();
		subtitles.take([srt], expanded({ captions: [srt] }));
		expect(subtitles.importing).toEqual([srt]);
		subtitles.closed(false);
		subtitles.take(['/Interviews'], expanded({ captions: [srt, vtt] }));
		expect(subtitles.importing).toEqual([srt, vtt]);
		expect(subtitles.aside).toEqual([]);
	});

	it('are said to be left out when they were named among other files', () => {
		const subtitles = new Subtitles();
		const page = '/Interviews/page.jpg';
		subtitles.take([srt, page], expanded({ paths: [page], captions: [srt] }));
		expect(subtitles.importing).toBeNull();
		expect(subtitles.aside).toEqual([srt]);
		// Beside a file no task reads as well: the import would say nothing of that one.
		const sheet = { path: '/a.ods', file_name: 'a.ods', kind: null, folder: false } as Refused;
		subtitles.take([vtt, '/a.ods'], expanded({ refused: [sheet], captions: [vtt] }));
		expect(subtitles.importing).toBeNull();
		expect(subtitles.aside).toEqual([vtt]);
	});

	it('go unmentioned when a folder holds them beside the recordings they are of', () => {
		const subtitles = new Subtitles();
		const paths = ['/Interviews/imam.mp3'];
		subtitles.take(['/Interviews'], expanded({ paths, captions: [srt] }));
		expect(subtitles.importing).toBeNull();
		expect(subtitles.aside).toEqual([]);
	});

	it('stay offered until they are imported', () => {
		const subtitles = new Subtitles();
		subtitles.take([srt, '/a.jpg'], expanded({ paths: ['/a.jpg'], captions: [srt] }));
		subtitles.open(subtitles.aside);
		expect(subtitles.importing).toEqual([srt]);
		subtitles.closed(false);
		expect(subtitles.aside).toEqual([srt]);
		subtitles.open(subtitles.aside);
		subtitles.closed(true);
		expect(subtitles.importing).toBeNull();
		expect(subtitles.aside).toEqual([]);
	});
});
