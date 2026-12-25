import { describe, expect, it } from 'vitest';

import type { SourceFile } from './bindings/SourceFile.js';
import {
	batchPreparation,
	firstCrop,
	foldWithin,
	keepsEnough,
	photographed,
	preparable,
	preparedPageNumbers,
	preparedPages,
	rotationOf,
	sameDraft,
	toDraft,
	toPreparation,
	turnDraft
} from './prepare.js';

describe('a preparation edited', () => {
	it('is kept in the engine’s ten-thousandths and read back the same', () => {
		const draft = { turns: 1, crop: { x: 0.1, y: 0.05, width: 0.8, height: 0.9 }, fold: 0.48 };
		const kept = toPreparation(draft, false);
		expect(kept).toEqual({ turns: 1, crop: [1000, 500, 9000, 9500], fold: 4800 });
		expect(sameDraft(toDraft(kept, false), draft)).toBe(true);
	});

	it('as photographed is kept as nothing, whatever the file’s split', () => {
		for (const split of [false, true]) {
			expect(toPreparation(photographed(split), split)).toEqual({
				turns: 0,
				crop: null,
				fold: null
			});
			expect(toDraft(null, split)).toEqual(photographed(split));
		}
		// A page split by its file, kept whole by its preparation, persists `keep_whole: true`.
		expect(toPreparation({ turns: 0, crop: null, fold: null }, true)).toEqual({
			turns: 0,
			crop: null,
			fold: null,
			keep_whole: true
		});
		expect(sameDraft({ turns: 0, crop: null, fold: null }, photographed(true))).toBe(false);
		// Batch-applying an untouched 50% spread applies an explicit 50% fold rather than clearing.
		expect(batchPreparation(photographed(true), true)).toEqual({
			turns: 0,
			crop: null,
			fold: 5000
		});
		expect(batchPreparation({ turns: 0, crop: null, fold: null }, true)).toEqual({
			turns: 0,
			crop: null,
			fold: null,
			keep_whole: true
		});
	});

	it('turns the crop with the page, so it keeps the same part of the photograph', () => {
		const draft = { turns: 0, crop: { x: 0.1, y: 0.2, width: 0.3, height: 0.4 }, fold: null };
		const right = turnDraft(draft, 1);
		expect(right.turns).toBe(1);
		expect(rotationOf(right)).toBe(90);
		expect(right.crop?.x).toBeCloseTo(0.4);
		expect(right.crop?.y).toBeCloseTo(0.1);
		expect(right.crop?.width).toBeCloseTo(0.4);
		expect(right.crop?.height).toBeCloseTo(0.3);
		const back = turnDraft(right, -1);
		expect(sameDraft(back, draft)).toBe(true);
		expect(turnDraft({ turns: 0, crop: null, fold: null }, -1).turns).toBe(3);
	});

	it('refuses a crop the engine would refuse, and keeps a fold off the edges', () => {
		expect(keepsEnough(firstCrop())).toBe(true);
		expect(keepsEnough({ x: 0, y: 0, width: 0.05, height: 1 })).toBe(false);
		expect(keepsEnough({ x: 0.95, y: 0, width: 0.1, height: 1 })).toBe(false);
		expect(foldWithin(0.01)).toBe(0.05);
		expect(foldWithin(0.99)).toBe(0.95);
		expect(foldWithin(0.4)).toBe(0.4);
	});
});

describe('a source’s preparations', () => {
	const source = (extra: Partial<SourceFile>) =>
		({ kind: 'image', derived_from: undefined, prepared: [], ...extra }) as unknown as SourceFile;

	it('are counted by the pages that do something', () => {
		expect(preparedPages(source({}))).toBe(0);
		expect(
			preparedPages(
				source({
					prepared: [
						{ sha256: 'a', frame: 1, preparation: { turns: 1, crop: null, fold: null } },
						{ sha256: 'b', frame: 1, preparation: { turns: 0, crop: null, fold: null } }
					]
				})
			)
		).toBe(1);
	});

	it('are found by page, in a photograph and in a document of photographs', () => {
		const turned = { turns: 1, crop: null, fold: null };
		const nothing = { turns: 0, crop: null, fold: null };
		const photo = source({
			sha256: 'p',
			pages: [],
			prepared: [{ sha256: 'p', frame: 1, preparation: turned }]
		});
		expect([...preparedPageNumbers(photo)]).toEqual([1]);
		const document = source({
			sha256: 'd',
			pages: [
				{ sha256: 'a', frames: 1 },
				{ sha256: 'b', frames: 2 },
				{ sha256: 'c', frames: 1 }
			],
			prepared: [
				{ sha256: 'b', frame: 2, preparation: turned },
				{ sha256: 'c', frame: 1, preparation: nothing }
			]
		} as unknown as Partial<SourceFile>);
		expect([...preparedPageNumbers(document)]).toEqual([3]);
		expect(preparedPageNumbers(null).size).toBe(0);
	});

	it('are the researcher’s: a page its file turns upright is as photographed', () => {
		const turned = { turns: 1, crop: null, fold: null };
		const scan = source({
			sha256: 's',
			pages: [],
			prepared: [
				{ sha256: 's', frame: 2, preparation: turned },
				{ sha256: 's', frame: 3, preparation: turned, by_file: true }
			]
		});
		expect(preparedPages(scan)).toBe(1);
		expect([...preparedPageNumbers(scan)]).toEqual([2]);
	});

	it('belong to images only', () => {
		expect(preparable(source({}))).toBe(true);
		expect(preparable(source({ kind: 'pdf' }))).toBe(false);
		expect(preparable(null)).toBe(false);
	});
});
