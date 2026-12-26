import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { Correction } from './bindings/Correction.js';
import type { DrawnRegion } from './bindings/DrawnRegion.js';
import type { PageHalf } from './bindings/PageHalf.js';
import type { RegionDraft } from './bindings/RegionDraft.js';
import type { Setup } from './bindings/Setup.js';

// An Undo that puts back whole what a change touched, a document's corrections or a region: it
// is offered for as long as nothing else changed them, whatever other messages come and go. The
// app keeps one document's list of places here, corrections put back whole as it does; the
// regions are the browser preview's.
const kept = vi.hoisted(() => ({ places: [] as string[], reviewed: false }));
vi.mock('./tauri.js', async () => {
	const { regionCommand } = await import('./dev/mockDrawn.js');
	const { mockRegions } = await import('./dev/mockRegions.js');
	const moment = () => new Promise((resolve) => setTimeout(resolve, 2));
	const row = (): Correction => ({
		job_id: 'job',
		setup_id: 'a',
		source_id: 'source',
		index: 0,
		text: null,
		fields: [{ key: 'places', value: [...kept.places] }],
		reviewed: kept.reviewed,
		updated_at: 0
	});
	const put = (c: Correction) => {
		kept.places = (c.fields?.[0]?.value ?? []) as string[];
		kept.reviewed = c.reviewed;
	};
	return {
		openUrl: async () => undefined,
		api: {
			getJob: async () => ({ id: 'job', setups: [], sources: [] }),
			sourcePieces: async () => {
				const { fields, ...at } = row();
				return [{ ...at, ai_text: null, corrected_text: null, corrected_fields: fields }];
			},
			renameListed: async (
				_j: string,
				_s: string,
				_i: number,
				_k: string,
				from: string,
				to: string | null
			) => {
				await moment();
				const before = [row()];
				kept.places = kept.places.flatMap((p) => (p !== from ? [p] : to === null ? [] : [to]));
				return before;
			},
			saveCorrection: async (c: Correction) => {
				await moment();
				put(c);
				return { ...c, corrected_text: c.text, corrected_fields: c.fields ?? null };
			},
			saveCorrections: async (all: Correction[]) => {
				await moment();
				all.forEach(put);
			},
			pageRegions: async (jobId: string, _s: string, setupId: string, index: number) =>
				mockRegions(jobId, setupId, index),
			drawnRegions: async (jobId: string, sourceId: string, page: number, half: PageHalf | null) =>
				regionCommand('drawn_regions', { jobId, sourceId, page, half }),
			saveRegion: async (draft: RegionDraft) => regionCommand('save_region', { draft }),
			removeRegion: async (id: string) => regionCommand('remove_region', { id }),
			restoreRegion: async (region: DrawnRegion) => regionCommand('restore_region', { region })
		}
	};
});

const { app } = await import('./state.svelte.js');
const { toast, undoFromToast } = await import('./toast.svelte.js');
const { Review } = await import('./review.svelte.js');
const { ListedNames } = await import('./listedNames.svelte.js');
const { Regions } = await import('./regions.svelte.js');
const { job, setupA, source, texts, pieces } = await import('./dev/mockJobs.js');

describe('the Undo of a correction', () => {
	const setup = { id: 'a' } as Setup;
	const offered = () => app.toastAction !== null;

	beforeEach(() => {
		Object.assign(kept, { places: ['Dakar', 'Bamako', 'Kayes'], reviewed: false });
	});

	async function opened() {
		const review = new Review('job', 'source');
		await review.load();
		return review;
	}

	/** Dakar taken out of the document's places, as the review does, its Undo in the message. */
	async function removed(review: InstanceType<typeof Review>) {
		const before = await review.renameListed(0, 'places', 'Dakar', null);
		review.undoable('Dakar removed', () => void review.putBack(before ?? []));
	}

	it('puts the corrections back as they stood, though other messages came', async () => {
		const review = await opened();
		await removed(review);
		expect(offered()).toBe(true);
		toast('Job finished');
		expect(undoFromToast()).toBe(true);
		await vi.waitFor(() => expect(kept.places).toEqual(['Dakar', 'Bamako', 'Kayes']));
	});

	it('goes once the document is corrected again or marked reviewed', async () => {
		const review = await opened();
		await removed(review);
		expect(await review.mark(setup, 0, true)).toBe(true);
		expect(undoFromToast()).toBe(false);
		expect(kept).toEqual({ places: ['Bamako', 'Kayes'], reviewed: true });

		await removed(review);
		expect(offered()).toBe(true);
		// As soon as the change is asked for, before it is made: the message keeps no button.
		const renamed = review.renameListed(0, 'places', 'Kayes', 'Kayes (Soudan)');
		expect(offered()).toBe(false);
		await renamed;
		expect(undoFromToast()).toBe(false);
		expect(kept.places).toEqual(['Bamako', 'Kayes (Soudan)']);
	});

	it('is not offered when another change was asked for meanwhile', async () => {
		const review = await opened();
		const change = removed(review);
		const marked = review.mark(setup, 0, true);
		await change;
		expect(app.toast).toBe('Dakar removed');
		expect(offered()).toBe(false);
		expect(await marked).toBe(true);
		expect(undoFromToast()).toBe(false);
		expect(kept).toEqual({ places: ['Bamako', 'Kayes'], reviewed: true });
	});

	it('goes when the document’s review is opened again, where it would not show', async () => {
		await removed(await opened());
		const other = new Review('job', 'another');
		await other.load();
		expect(offered()).toBe(true);
		await opened();
		expect(undoFromToast()).toBe(false);
	});

	it('is what the names of a list offer, and only for the last change', async () => {
		vi.stubGlobal('document', { activeElement: null, body: null });
		try {
			const review = await opened();
			const names = new ListedNames({
				review,
				witnesses: () => [],
				pane: () => null,
				editing: () => false,
				unhover: () => undefined
			});
			await names.change('places', 'Dakar', null);
			expect(offered()).toBe(true);
			await names.change('places', 'Bamako', 'Bamako (Soudan)');
			expect(undoFromToast()).toBe(false);
			expect(kept.places).toEqual(['Bamako (Soudan)', 'Kayes']);
		} finally {
			vi.unstubAllGlobals();
		}
	});
});

describe('the Undo of a region', () => {
	/** The text review's regions of the sample newspaper's first page, read. */
	async function firstPage() {
		const regions = new Regions(job.id, source.id);
		const piece = pieces.find((p) => p.setup_id === setupA.id && p.index === 0)?.piece;
		regions.load(setupA.id, 0, texts[0] ?? '', true, piece);
		await vi.waitFor(() => expect(regions.page).not.toBeNull());
		return regions;
	}

	/** The engine's block `index` given a box a step to the right. */
	async function adjust(regions: InstanceType<typeof Regions>, index: number) {
		regions.choose('blocks', index);
		regions.edit.adjustChosen();
		regions.edit.nudge('ArrowRight', false, 1, 0);
		await regions.edit.done();
		return regions.page!.blocks[index];
	}

	it('goes once its box is made again, and stays when another region changes', async () => {
		const regions = await firstPage();
		await regions.edit.putBack(await adjust(regions, 2));
		expect(app.toast).toBe('The model’s box is back.');
		// Another region's box: the Undo of this one stands.
		const other = await adjust(regions, 1);
		expect(app.toastAction).not.toBeNull();
		// The same region's: the box taken away would come back beside the new one.
		const again = await adjust(regions, 2);
		expect(app.toastAction).toBeNull();
		expect(undoFromToast()).toBe(false);
		expect(regions.page?.blocks[2]).toMatchObject({ origin: 'manual', x: again.x });
		await regions.edit.putBack(again);
		await regions.edit.putBack(other);
	});
});
