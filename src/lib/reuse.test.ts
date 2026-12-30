import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ReusedPassage } from './bindings/ReusedPassage.js';
import type { ReuseMark } from './bindings/ReuseMark.js';
import type { ReusePlace } from './bindings/ReusePlace.js';
import type { ReuseReport } from './bindings/ReuseReport.js';
import type { ReuseRequest } from './bindings/ReuseRequest.js';
import type { ReuseSaid } from './bindings/ReuseSaid.js';
import { en } from './i18n/en/index.js';
import { keptFor } from './reading.svelte.js';
import { placesOf, ReuseSearch } from './reuse.svelte.js';

const { reused, sayReused } = vi.hoisted(() => ({
	reused: vi.fn<(project: string, request: ReuseRequest) => Promise<ReuseReport>>(),
	sayReused: vi.fn<(project: string, said: ReuseSaid) => Promise<ReuseMark | null>>()
}));
vi.mock('./tauriReading.js', () => ({ readingApi: { reused, sayReused } }));

const place = (over: Partial<ReusePlace> = {}): ReusePlace => ({
	document_id: 'bulletin',
	title: 'Bulletin',
	date: null,
	citation_key: null,
	job_id: 'job',
	setup_id: 'setup',
	source_id: 'source',
	index: 0,
	piece: { kind: 'page', number: 1 },
	last_index: 0,
	last_piece: { kind: 'page', number: 1 },
	start: 0,
	end: 10,
	at_ms: null,
	words: 'the first words',
	nth: 0,
	reviewed: false,
	before: '',
	after: '',
	from_start: false,
	to_end: false,
	of: 100,
	share: 30,
	quoted: false,
	...over
});

const passage = (id: string): ReusedPassage => ({
	id,
	own: place(),
	other: place({ document_id: 'paper' }),
	shared: 30,
	near: 0,
	longest: 30,
	also_in: 0,
	known_boilerplate: false,
	stretches: [],
	mark: null
});

const report = (title: string, ...ids: string[]): ReuseReport => ({
	document_id: title,
	title,
	words: 100,
	passages: ids.map(passage),
	found: ids.length,
	documents: ids.length,
	least: 25,
	gap: 8,
	coverage: {
		documents: 2,
		undated: 0,
		read: 2,
		without_text: 0,
		undecided: [],
		pieces_unread: 0
	}
});

const mark = (said: ReuseSaid): ReuseMark | null =>
	said.verdict && {
		id: 'decision',
		verdict: said.verdict,
		note: said.note,
		decided_at: 1,
		changed: false
	};

/** An answer given when the test says so. */
function later<T>() {
	let give: (value: T) => void = () => {};
	let refuse: (error: unknown) => void = () => {};
	const answer = new Promise<T>((resolve, reject) => ((give = resolve), (refuse = reject)));
	return { answer, give, refuse };
}

beforeEach(() => {
	vi.clearAllMocks();
	keptFor('project').reused = undefined;
	sayReused.mockImplementation((_, said) => Promise.resolve(mark(said)));
});

describe('a search for reused passages', () => {
	it('shows the last document looked for, whichever answer comes first', async () => {
		const [first, second] = [later<ReuseReport>(), later<ReuseReport>()];
		reused.mockReturnValueOnce(first.answer).mockReturnValueOnce(second.answer);
		const search = new ReuseSearch('project');
		search.choose('one');
		search.choose('two');
		second.give(report('two', 'a'));
		await vi.waitFor(() => expect(search.report?.title).toBe('two'));
		expect(search.busy).toBe(false);
		first.refuse({ id: 'search.stopped', detail: '' });
		await Promise.resolve();
		expect(search.report?.title).toBe('two');
		expect(search.error).toBeNull();
	});

	it('no longer shows what was found for something else once one fails', async () => {
		reused.mockResolvedValueOnce(report('one', 'a')).mockRejectedValueOnce({ id: 'reuse.no_text' });
		const search = new ReuseSearch('project');
		search.choose('one');
		await vi.waitFor(() => expect(search.report).not.toBeNull());
		search.choose('two');
		await vi.waitFor(() => expect(search.error).toBe(en.error['reuse.no_text']));
		expect(search.report).toBeNull();
		expect(new ReuseSearch('project').document).toBeNull();
	});

	it('is found again as it was left, unless another screen asks for a document', async () => {
		reused.mockResolvedValue(report('one', 'a'));
		const search = new ReuseSearch('project');
		search.scope.from = '1957';
		search.least = 50;
		search.choose('one');
		await vi.waitFor(() => expect(search.report).not.toBeNull());

		const again = new ReuseSearch('project');
		expect([again.document, again.least, again.scope.from]).toEqual(['one', 50, '1957']);
		expect(again.report?.title).toBe('one');
		expect(reused).toHaveBeenCalledTimes(1);

		const asked = new ReuseSearch('project', { documentId: 'two', passage: 'some words' });
		expect(reused).toHaveBeenLastCalledWith('project', {
			document: 'two',
			passage: 'some words',
			scope: expect.objectContaining({ from: null, task: null }),
			least: null
		});
		await vi.waitFor(() => expect(asked.ofPassage).toBe(true));
		asked.whole();
		expect(reused.mock.lastCall?.[1].passage).toBeNull();
		await vi.waitFor(() => expect(asked.ofPassage).toBe(false));
	});

	it('keeps what was said last of a passage, and leaves the others alone', async () => {
		reused.mockResolvedValue(report('one', 'a', 'b'));
		const search = new ReuseSearch('project');
		search.choose('one');
		await vi.waitFor(() => expect(search.report).not.toBeNull());
		const [a] = search.report?.passages ?? [];

		const slow = later<ReuseMark | null>();
		sayReused.mockReturnValueOnce(slow.answer);
		const said = search.say(a, 'likely_reuse', '');
		const after = search.say(a, 'unrelated', ' two reports of one feast ');
		// The second waits for the first, so that it is the one kept.
		await Promise.resolve();
		expect(sayReused).toHaveBeenCalledTimes(1);
		slow.give(mark({ passage: a, task: null, verdict: 'likely_reuse', note: '' }));
		await said;
		await after;
		const marks = search.report?.passages.map((p) => p.mark);
		expect(marks).toEqual([
			expect.objectContaining({ verdict: 'unrelated', note: 'two reports of one feast' }),
			null
		]);
		// And found again with the rest.
		expect(new ReuseSearch('project').report?.passages[0].mark?.verdict).toBe('unrelated');

		await search.say(a, null, '');
		expect(search.report?.passages[0].mark).toBeNull();
	});
});

describe('where a shared passage stands', () => {
	it('is a page, the first and the last of several, or a time', () => {
		expect(placesOf(place(), en)).toBe('Page 1');
		const over = { last_index: 2, last_piece: { kind: 'page', number: 3 } } as const;
		expect(placesOf(place(over), en)).toBe('Pages 1–3');
		const half = { piece: { kind: 'page', number: 1, half: 'right' } } as const;
		expect(placesOf(place({ ...over, ...half }), en)).toBe('Page 1, right half – Page 3');
		expect(placesOf(place({ ...over, at_ms: 65_000 }), en)).toBe('00:01:05');
	});
});
