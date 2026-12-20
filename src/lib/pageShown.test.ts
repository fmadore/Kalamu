import { describe, expect, it } from 'vitest';
import { PageReader, PagesKept, readPage, type PageAsked, type PageShown } from './pageShown.js';

const page = (size: number): PageShown => ({ mime: 'image/png', bytes: new Uint8Array(size) });

describe("a page's bytes as the app sends them", () => {
	const sent = (mime: string, bytes: number[]) => [
		mime.length,
		...new TextEncoder().encode(mime),
		...bytes
	];

	it('reads the media type, then the page', () => {
		const read = readPage(new Uint8Array(sent('application/pdf', [37, 80, 68, 70])).buffer);
		expect(read.mime).toBe('application/pdf');
		expect([...read.bytes]).toEqual([37, 80, 68, 70]);
	});

	it('reads them the same from a list of numbers, where no buffer is carried', () => {
		const read = readPage(sent('image/jpeg', [255, 216]));
		expect(read.mime).toBe('image/jpeg');
		expect([...read.bytes]).toEqual([255, 216]);
	});

	it('refuses an answer cut short', () => {
		expect(() => readPage([12, 105])).toThrow();
	});
});

describe('the pages kept', () => {
	it('keeps the most recently used, to a count', () => {
		const kept = new PagesKept(2, 1000);
		kept.set('a', page(1));
		kept.set('b', page(1));
		expect(kept.get('a')).toBeDefined();
		kept.set('c', page(1));
		expect(kept.get('b')).toBeUndefined();
		expect(kept.get('a')).toBeDefined();
		expect(kept.size).toBe(2);
	});

	it('keeps them to a size in bytes, and never a page larger than it', () => {
		const kept = new PagesKept(10, 100);
		kept.set('a', page(60));
		kept.set('b', page(30));
		kept.set('c', page(40));
		expect(kept.get('a')).toBeUndefined();
		expect(kept.bytes).toBe(70);
		kept.set('huge', page(101));
		expect(kept.get('huge')).toBeUndefined();
		expect(kept.bytes).toBe(70);
		// A page set again is counted once.
		kept.set('b', page(10));
		expect(kept.bytes).toBe(50);
	});
});

describe('a page read for the review', () => {
	it('is asked of the app once, then answered from those kept', async () => {
		const asked: number[] = [];
		const reader = new PageReader(async (p: PageAsked) => {
			asked.push(p.index);
			return page(1);
		});
		const at = (index: number) => ({ jobId: 'job', sourceId: 'source', index });
		const [first, again] = await Promise.all([reader.page(at(0)), reader.page(at(0))]);
		expect(again).toBe(first);
		expect(await reader.page(at(0))).toBe(first);
		reader.ahead(at(1));
		await reader.page(at(1));
		expect(asked).toEqual([0, 1]);
		expect(reader.kept(at(1))).toBeDefined();
		expect(reader.kept({ ...at(1), sourceId: 'other' })).toBeUndefined();
	});

	it('asks again for a page that could not be read', async () => {
		let fail = true;
		const reader = new PageReader(async () => {
			if (fail) throw new Error('moved');
			return page(1);
		});
		const at = { jobId: 'job', sourceId: 'source', index: 0 };
		await expect(reader.page(at)).rejects.toThrow('moved');
		fail = false;
		expect((await reader.page(at)).mime).toBe('image/png');
	});
});
