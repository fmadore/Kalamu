import { describe, expect, it } from 'vitest';

import { Recent } from './recent.js';
import { drawThumbnail, thumbKey, THUMBNAILS_KEPT } from './thumbnails.js';

describe('the most recent entries', () => {
	it('lets the one used longest ago go past its size', () => {
		const kept = new Recent<string, number>(2);
		kept.set('a', 1);
		kept.set('b', 2);
		// Read, `a` is the most recent: `b` goes when `c` comes.
		expect(kept.get('a')).toBe(1);
		kept.set('c', 3);
		expect(kept.size).toBe(2);
		expect(kept.get('b')).toBeUndefined();
		expect(kept.get('a')).toBe(1);
		expect(kept.get('c')).toBe(3);
		// Set again, a key is replaced and made the most recent, not added twice.
		kept.set('a', 10);
		kept.set('d', 4);
		expect(kept.size).toBe(2);
		expect(kept.get('a')).toBe(10);
		expect(kept.get('c')).toBeUndefined();
	});

	it('keeps a long strip of thumbnails and no more', () => {
		const kept = new Recent<string, string>(THUMBNAILS_KEPT);
		for (let i = 0; i < THUMBNAILS_KEPT * 2; i++) kept.set(String(i), 'x');
		expect(kept.size).toBe(THUMBNAILS_KEPT);
		expect(kept.get('0')).toBeUndefined();
		expect(kept.get(String(THUMBNAILS_KEPT * 2 - 1))).toBe('x');
	});
});

describe('thumbnails', () => {
	it('keeps an answer under the page it was asked for, however late it comes', async () => {
		const kept = new Recent<string, string>(10);
		let answer!: (data: string) => void;
		const first = { jobId: 'job', sourceId: 'scan', index: 0 };
		const late = drawThumbnail(
			first,
			() => new Promise((resolve) => (answer = (data) => resolve({ mime: 'image/jpeg', data }))),
			kept
		);
		// Another page drawn meanwhile, as a thumbnail reused for the next page would ask.
		const second = { ...first, index: 1 };
		await drawThumbnail(second, async () => ({ mime: 'image/jpeg', data: 'BBBB' }), kept);
		answer('AAAA');
		expect(await late).toBe('data:image/jpeg;base64,AAAA');
		expect(kept.get(thumbKey(first))).toBe('data:image/jpeg;base64,AAAA');
		expect(kept.get(thumbKey(second))).toBe('data:image/jpeg;base64,BBBB');
	});

	it('keeps nothing for a page that cannot be drawn', async () => {
		const kept = new Recent<string, string>(10);
		const page = { jobId: 'job', sourceId: 'scan', index: 2 };
		const url = await drawThumbnail(page, async () => ({ mime: 'error', data: 'moved' }), kept);
		expect(url).toBeNull();
		expect(kept.size).toBe(0);
	});
});
