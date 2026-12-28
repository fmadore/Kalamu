import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { Correction } from './bindings/Correction.js';
import type { ReferenceAt } from './bindings/ReferenceAt.js';
import type { ReferenceEdit } from './bindings/ReferenceEdit.js';

// A bibliography under review against the browser preview's, which keeps the changes made on each
// page apart and makes the others again when a page is put back, as the app's engine does.
const asked = vi.hoisted(() => ({ read: 0, edits: [] as unknown[] }));
const command = async (cmd: string, a: Record<string, unknown>) => {
	const { bibliographyJobCommand } = await import('./dev/mockBibliography.js');
	// Long enough for a change asked for meanwhile to overtake one that did not wait.
	await new Promise((resolve) => setTimeout(resolve, 1));
	return structuredClone(bibliographyJobCommand(cmd, a));
};
vi.mock('./tauri.js', () => ({
	openUrl: async () => undefined,
	api: {
		getJob: (id: string) => command('get_job', { id }),
		sourcePieces: (jobId: string, sourceId: string) =>
			command('source_pieces', { jobId, sourceId }),
		sourceText: (jobId: string, sourceId: string) => command('source_text', { jobId, sourceId }),
		saveCorrection: (correction: Correction) => command('save_correction', { correction }),
		saveCorrections: (corrections: Correction[]) => command('save_corrections', { corrections })
	}
}));
vi.mock('./tauriReferences.js', () => ({
	referencesApi: {
		documentReferences: (jobId: string, setupId: string, sourceId: string) => {
			asked.read++;
			return command('document_references', { jobId, setupId, sourceId });
		},
		editReference: (
			jobId: string,
			setupId: string,
			sourceId: string,
			at: ReferenceAt,
			change: ReferenceEdit
		) => {
			asked.edits.push({ at, ...change });
			return command('edit_reference', { jobId, setupId, sourceId, at, change });
		},
		referenceCounts: (jobId: string, setupId: string) =>
			command('reference_counts', { jobId, setupId })
	}
}));

/** The article's bibliography open in the review, as the model read it. */
async function opened(which: 'article' | 'chapter' = 'article') {
	const { BIBLIOGRAPHY_JOB, articleSource, chapterSource } =
		await import('./dev/mockBibliography.js');
	const { Review } = await import('./review.svelte.js');
	const { ReferencesReview } = await import('./referencesReview.svelte.js');
	const { app } = await import('./state.svelte.js');
	const { undoFromToast } = await import('./toast.svelte.js');
	const source = which === 'article' ? articleSource : chapterSource;
	const review = new Review(BIBLIOGRAPHY_JOB, source.id);
	await review.load();
	const refs = new ReferencesReview(review, () => null);
	const setup = review.setups[0].id;
	await refs.read(setup);
	const keys = () => refs.references.map((r) => r.key);
	/** The Undo in the message shown, and the references once it is done. */
	const undo = async (then: string[]) => {
		expect(undoFromToast()).toBe(true);
		await vi.waitFor(() => expect(keys()).toEqual(then));
	};
	return { review, refs, setup, app, keys, undo };
}

const ARTICLE = [
	'ba2019financer.1',
	'cisse2016femmes.1',
	'diallo2019archives.1',
	'ref2020mosque.1',
	'fall2012chantiers.1',
	'kabore2020ecole.1',
	'counting.1',
	'ndiaye2018friday.1',
	'officeregister.1',
	'ref1984ouverture.1',
	'sow2015radio.1'
];

beforeEach(() => {
	vi.resetModules();
	Object.assign(asked, { read: 0, edits: [] });
});

describe('the references read', () => {
	it('are read once for the pages as they are, and again when one changes', async () => {
		const { review, refs, setup, keys } = await opened();
		expect(keys()).toEqual(ARTICLE);
		await Promise.all([refs.read(setup), refs.read(setup)]);
		expect(asked.read).toBe(1);

		await review.mark(review.setups[0], 1, true);
		await refs.read(setup);
		expect(asked.read).toBe(2);
		// A page reviewed has nothing left to check.
		expect(refs.references.filter((r) => r.to_check).map((r) => r.key)).toEqual([
			'counting.1',
			'sow2015radio.1'
		]);
	});
});

describe('a change to a reference', () => {
	it('is made where the changes asked for before it left the reference', async () => {
		const { refs } = await opened();
		// Asked for at once: the first moves every row after the one it adds.
		refs.turnTo(0);
		refs.adding = { after: 'ba2019financer.1', words: ' Bâ, A. (1980). Vie. Paris. ' };
		const added = refs.add();
		const typed = refs.set('cisse2016femmes.1', 'title', 'Femmes et tontines');
		await Promise.all([added, typed]);
		expect(asked.edits).toEqual([
			{ at: { index: 0, row: 1 }, kind: 'add', printed: 'Bâ, A. (1980). Vie. Paris.' },
			{ at: { index: 0, row: 2 }, kind: 'set', key: 'title', value: 'Femmes et tontines' }
		]);
		const cisse = refs.references.find((r) => r.key === 'cisse2016femmes.1');
		expect(cisse?.cells.find((c) => c.part === 'title')).toMatchObject({
			value: 'Femmes et tontines',
			typed: true
		});
		expect(refs.adding).toBeNull();
	});

	it('adds at the end of the page, after every row it holds', async () => {
		const { refs, keys, undo } = await opened();
		refs.turnTo(1);
		refs.adding = { after: null, words: 'Zongo, P. (2001). Un titre.' };
		expect(refs.unsaved).toBe(true);
		await refs.add();
		// The page's four rows: the rest of the one before, and three references.
		expect(asked.edits).toMatchObject([{ at: { index: 1, row: 4 } }]);
		expect(keys().slice(5, 8)).toEqual(['kabore2020ecole.1', 'zongo2001.1', 'counting.1']);
		await undo(ARTICLE);
	});

	it('joins to the reference before, which is then the one being read', async () => {
		const { refs, keys, undo } = await opened();
		await refs.goTo('fall2012chantiers.1', 'printed');
		await refs.join('fall2012chantiers.1');
		expect(keys()).not.toContain('fall2012chantiers.1');
		expect(refs.current).toBe('ref2020mosque.1');
		await undo(ARTICLE);
		await vi.waitFor(() => expect(refs.current).toBe('fall2012chantiers.1'));
	});

	it('cuts a page’s first words off the reference they were read as the rest of', async () => {
		const { refs, keys, undo } = await opened();
		refs.turnTo(1);
		await refs.separate('diallo2019archives.1', 1);
		expect(asked.edits).toEqual([{ at: { index: 1, row: 0 }, kind: 'separate' }]);
		expect(keys()).toHaveLength(ARTICLE.length + 1);
		// The page shown is still the one they are on.
		expect(refs.index).toBe(1);
		expect(refs.numberOf(refs.current ?? '')).toBe(4);
		await undo(ARTICLE);
	});

	it('splits two references read as one, the second taking the focus', async () => {
		const { refs, keys, undo } = await opened();
		await refs.goTo('kabore2020ecole.1', 'printed');
		refs.splitting = 'kabore2020ecole.1';
		const words = 'Keita, B. (2010). Architecture de terre au Mali : un guide. Bamako: Imprimerie';
		const { printed } = refs.references[5].rows[0];
		await refs.split('kabore2020ecole.1', 0, printed.slice(printed.indexOf(words)));
		expect(refs.splitting).toBeNull();
		expect(refs.current).toBe('keita2010.1');
		expect(keys()).toHaveLength(ARTICLE.length + 1);
		await undo(ARTICLE);
	});

	it('leaves another page’s changes as they are when it is undone', async () => {
		const { refs, undo } = await opened();
		await refs.set('ba2019financer.1', 'title', 'Financer la mosquée');
		await refs.leaveOut('counting.1', true);
		const counting = () => refs.references.find((r) => r.key === 'counting.1');
		expect(counting()).toMatchObject({ left_out: true, to_check: false });
		await undo(ARTICLE);
		await vi.waitFor(() => expect(counting()?.left_out).toBe(false));
		expect(refs.references[0].cells.find((c) => c.part === 'title')?.value).toBe(
			'Financer la mosquée'
		);
	});

	it('refused says why, and offers no Undo', async () => {
		const { review, refs, keys, app } = await opened();
		await refs.join('ba2019financer.1');
		expect(review.error).not.toBeNull();
		expect(app.toastAction).toBeNull();
		expect(keys()).toEqual(ARTICLE);
	});
});

describe('what is left to check', () => {
	it('is gone through page after page, then in the job’s other documents', async () => {
		const { refs, app } = await opened();
		const seen: [string | null, number][] = [];
		for (let i = 0; i < 4; i++) {
			await refs.step(1);
			seen.push([refs.current, refs.index]);
			await refs.check(refs.current ?? '', true);
		}
		expect(seen).toEqual([
			['ref2020mosque.1', 1],
			['kabore2020ecole.1', 1],
			['counting.1', 2],
			['sow2015radio.1', 2]
		]);
		expect(refs.document?.counts.to_check).toBe(0);
		// Neither document has any left.
		await refs.step(1);
		expect(app.toast).toBe('No reference is left to check in this job.');
	});

	it('is found in the document before this one too, at the page it is on', async () => {
		const { refs, app, setup } = await opened('chapter');
		const { BIBLIOGRAPHY_JOB, articleSource } = await import('./dev/mockBibliography.js');
		await refs.step(1);
		expect(app.view).toEqual({
			name: 'review',
			jobId: BIBLIOGRAPHY_JOB,
			sourceId: articleSource.id,
			setupId: setup,
			index: 1
		});
	});
});

describe('the words marked in a text', () => {
	it('are those of the reference pointed at, else of the one being read', async () => {
		const { refs } = await opened('chapter');
		expect(refs.marked).toBe('');
		await refs.goTo('diallo2019archives.2', 'printed');
		expect(refs.marked).toMatch(/^Diallo, A\. et S\. Koné/);
		refs.pointed = 'toure2019hajj.2';
		expect(refs.marked).toMatch(/^Touré, A\./);
	});
});
