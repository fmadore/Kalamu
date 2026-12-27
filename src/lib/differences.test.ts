import { describe, expect, it } from 'vitest';
import { stillCompared, type Compared } from './differences.svelte.js';

const compared = (over: Partial<Compared> = {}): Compared => ({
	text: 'Bamako, le 3 mai',
	witnesses: [
		{ key: 'model', siglum: 'a', text: 'Bamako, le 8 mai' },
		{ key: 'b', siglum: 'b', text: 'Bamako, le 3 mars' }
	],
	...over
});

describe('the texts whose differences are worked out', () => {
	it('are the same ones when the review is read again and none has changed', () => {
		const before = compared();
		expect(stillCompared(before, compared())).toBe(before);
		const alone = compared({ witnesses: [] });
		expect(stillCompared(alone, compared({ witnesses: [] }))).toBe(alone);
	});

	it('are new ones at first, and once the text or a witness changes, comes or goes', () => {
		const before = compared();
		const [model, b] = before.witnesses;
		const others = [
			compared({ text: 'Bamako, le 3 mai 1957' }),
			compared({ witnesses: [model, { ...b, text: 'Bamako, le 3 mai' }] }),
			compared({ witnesses: [model, { ...b, key: 'c' }] }),
			compared({ witnesses: [{ ...model, siglum: 'O' }, b] }),
			compared({ witnesses: [b, model] }),
			compared({ witnesses: [model] }),
			compared({ witnesses: [] })
		];
		for (const now of others) expect(stillCompared(before, now)).toBe(now);
		expect(stillCompared(undefined, before)).toBe(before);
	});
});
