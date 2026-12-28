import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { InputKind } from './bindings/InputKind.js';
import type { NewCount } from './bindings/NewCount.js';
import type { NewFile } from './bindings/NewFile.js';
import type { NewFiles } from './bindings/NewFiles.js';

const { count, stop } = vi.hoisted(() => ({
	count: vi.fn<(project: string) => Promise<NewCount[] | null>>(),
	stop: vi.fn(() => Promise.resolve())
}));
vi.mock('./tauri.js', () => ({ api: { countNewFiles: count, stopLookingForNewFiles: stop } }));

import { alike, countNewFiles, newIn, sorted, stopCounting } from './newFiles.svelte.js';

const file = (name: string, kind: InputKind = 'image'): NewFile => ({
	path: `/Box/${name}`,
	file_name: name,
	within: '',
	kind,
	size_bytes: 1,
	modified_ms: null
});

describe('the files of a look', () => {
	const found: NewFiles = {
		folders: [
			{
				folder: '/Box',
				name: 'Box',
				deep: true,
				new: [file('a.jpg'), file('b.jpg')],
				left_out: [file('blurred.jpg')],
				away: false,
				cut_short: false
			}
		],
		not_looked_in: [],
		like: [],
		stopped: false
	};
	const names = (files: NewFile[]) => files.map((f) => f.file_name);

	it('adds what is new until a box is clicked, and what was left out only then', () => {
		const untouched = sorted(found, new Set());
		expect(names(untouched.add)).toEqual(['a.jpg', 'b.jpg']);
		expect(untouched.leave).toEqual([]);
		const clicked = sorted(found, new Set(['/Box/b.jpg', '/Box/blurred.jpg']));
		expect(names(clicked.add)).toEqual(['a.jpg', 'blurred.jpg']);
		// Left out already, what is not ticked of it is not left out again.
		expect(names(clicked.leave)).toEqual(['b.jpg']);
	});

	it('has nothing to add before the first look has answered', () => {
		expect(sorted(null, new Set())).toEqual({ add: [], leave: [] });
	});
});

describe('the jobs that can read them alike', () => {
	const like = (kind: InputKind, job: string) =>
		({ kind, job_id: job, name: `Job ${job}`, task: 'text_extraction' }) as const;

	it('gives each job once with the files it can read, the most first', () => {
		const files = [file('a.mp3', 'audio'), file('b.jpg'), file('c.pdf', 'pdf')];
		const jobs = alike([like('audio', '2'), like('image', '1'), like('pdf', '1')], files);
		expect(jobs.map((j) => [j.job, j.files.map((f) => f.file_name)])).toEqual([
			['1', ['b.jpg', 'c.pdf']],
			['2', ['a.mp3']]
		]);
	});

	it('offers none for files no job read the like of', () => {
		expect(alike([like('audio', '2')], [file('b.jpg')])).toEqual([]);
	});
});

describe('the count a project’s page says', () => {
	const came: NewCount[] = [{ folder: '/Box', name: 'Box', files: 2 }];
	beforeEach(() => {
		count.mockReset();
		stop.mockClear();
	});

	it('keeps the last count while a newer look, a stop or a failure gives none', async () => {
		count.mockResolvedValueOnce(came);
		await countNewFiles('p1');
		expect(newIn('p1')).toEqual(came);
		count.mockResolvedValueOnce(null);
		await countNewFiles('p1');
		count.mockRejectedValueOnce(new Error('disk'));
		await countNewFiles('p1');
		expect(newIn('p1')).toEqual(came);
		count.mockResolvedValueOnce([]);
		await countNewFiles('p1');
		expect(newIn('p1')).toEqual([]);
	});

	/** Leaving one project for another: the second's look may have begun by then. */
	it('stops a project’s look as its page is left, never another’s', async () => {
		count.mockResolvedValue([]);
		await countNewFiles('p1');
		await countNewFiles('p2');
		stopCounting('p1');
		expect(stop).not.toHaveBeenCalled();
		stopCounting('p2');
		expect(stop).toHaveBeenCalledOnce();
	});
});
