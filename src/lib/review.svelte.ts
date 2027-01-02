// What the three reviews share: the job and the source's pieces, loaded and saved; the page of
// a scan shown on the lightbox; and where the boundaries between the panes sit.

import type { Entry } from './apparatus.js';
import type { ComparisonReport } from './bindings/ComparisonReport.js';
import type { Correction } from './bindings/Correction.js';
import type { FieldAnswer } from './bindings/FieldAnswer.js';
import type { Job } from './bindings/Job.js';
import type { ListedAdded } from './bindings/ListedAdded.js';
import type { PieceCorrected } from './bindings/PieceCorrected.js';
import type { PieceView } from './bindings/PieceView.js';
import type { RowEdit } from './bindings/RowEdit.js';
import type { Setup } from './bindings/Setup.js';
import type { Task } from './bindings/Task.js';
import { describeError } from './errors.js';
import { localisePrompt, messages } from './i18n/index.js';
import { shownLabel } from './importedWords.js';
import { PageReader, readPage, unreadPage, type PageShown } from './pageShown.js';
import { shownText } from './pieces.js';
import { toast, withdrawUndo } from './toast.svelte.js';
import { keep, recall } from './stored.js';
import { api } from './tauri.js';
import { placeAfter, readingIn, replace, type Place, type Replaced } from './withReading.js';

/** A set-up as the reviews show it: its prompts' fields (a table of contents' combining step's
 * too) in the interface language where they are a default's own, and an imported transcript's
 * label. Only for the screen. */
export function shownSetup(setup: Setup, task?: Task): Setup {
	return {
		...setup,
		label: shownLabel(setup.label, messages(), task),
		prompt: localisePrompt(setup.prompt),
		...(setup.merge
			? { merge: { ...setup.merge, prompt: localisePrompt(setup.merge.prompt) } }
			: {})
	};
}

/** The set-ups in the order a review shows them: `lead` first when it is one of them, the
 * others in the job's order. */
export function leading<T extends { id: string }>(setups: T[], lead: string | undefined): T[] {
	const first = setups.find((s) => s.id === lead);
	return first ? [first, ...setups.filter((s) => s !== first)] : setups;
}

/** How long after the last correction saved the error rates are read again. */
const RESCORE_AFTER = 400;

/** `work` done `after` milliseconds past the last `ask`, once however many asked. */
function later(work: () => void, after: number): { ask: () => void; cancel: () => void } {
	let timer: ReturnType<typeof setTimeout> | null = null;
	const cancel = () => {
		if (timer) clearTimeout(timer);
		timer = null;
	};
	return {
		ask: () => {
			cancel();
			timer = setTimeout(() => {
				timer = null;
				work();
			}, after);
		},
		cancel
	};
}

function samePiece(view: PieceView, saved: PieceCorrected): boolean {
	return (
		view.setup_id === saved.setup_id &&
		view.source_id === saved.source_id &&
		view.index === saved.index
	);
}

/** The views with the piece a correction was saved for as it now reads; the others, and
 * everything of that one the correction does not change, are the views' own. */
export function corrected(views: PieceView[], saved: PieceCorrected): PieceView[] {
	return views.map((view) =>
		samePiece(view, saved)
			? {
					...view,
					corrected_text: saved.corrected_text,
					corrected_fields: saved.corrected_fields,
					reviewed: saved.reviewed,
					other_letters: saved.other_letters,
					translation_doubts: saved.translation_doubts,
					wordless: saved.wordless,
					// Only a transcript and its translation have timed lines.
					segments: saved.segments ?? view.segments,
					times_lost: saved.times_lost
				}
			: view
	);
}

/** A correction to keep: a piece's text or answers, whole, null for the model's own. */
interface Saved {
	setup: Pick<Setup, 'id'>;
	index: number;
	text?: string | null;
	fields?: FieldAnswer[] | null;
	reviewed: boolean;
}

/** The pages the reviews showed last, whichever review asked: a page turned back to, or a
 * review opened again on the same page, does not have the app cut it out of its file again. */
const pages = new PageReader(async ({ jobId, sourceId, index }) =>
	readPage(await api.piecePreview(jobId, sourceId, index))
);

/** One source of a job under review. */
export class Review {
	readonly jobId: string;
	readonly sourceId: string;
	// Replaced whole by each reading, never changed in place: kept raw, not proxied deeply.
	job = $state.raw<Job | null>(null);
	views = $state.raw<PieceView[]>([]);
	/** The whole text of a text file, shown as the source. */
	text = $state<string | null>(null);
	/** The set-ups' error rates on this source, for reviews that give them. */
	report = $state.raw<ComparisonReport | null>(null);
	/** The page of a scan on the lightbox: null while it loads. */
	preview = $state.raw<PageShown | null>(null);
	error = $state<string | null>(null);
	readonly #lead: string | undefined;
	readonly source = $derived(this.job?.sources.find((s) => s.id === this.sourceId));
	/** The set-ups, a default prompt's fields shown in the interface language (`localiseFields`),
	 * the one the review was opened for first: it is the one shown, corrected and marked. */
	readonly setups = $derived.by(() =>
		leading(this.job?.setups ?? [], this.#lead).map((s) => shownSetup(s, this.job?.task))
	);
	/** A scan, images, or an imported XML extraction paired with a scan, shown page by page. */
	readonly paged = $derived(
		this.source?.kind === 'pdf' ||
			this.source?.kind === 'image' ||
			(this.source?.kind === 'ocr_xml' && this.source?.imported_ocr?.scan != null)
	);
	readonly #scored: boolean;
	#page = -1;
	/** This document's corrections, as an Undo that puts them back whole names them. */
	readonly #corrections: string[];
	/** The changes asked for and not yet made: whether all of them were. */
	#changes: Promise<boolean> | null = null;
	/** What a piece's view became with the last reading taken into its text, and the words that
	 * reading replaced: a place chosen in the text before is found by it in the text after. */
	readonly #became = new WeakMap<PieceView, { view: PieceView; by: Replaced }>();

	/** `lead`: the set-up to show first, an item's from the list of what to check; the job's
	 * first otherwise. */
	constructor(
		jobId: string,
		sourceId: string,
		{ scored = false, lead }: { scored?: boolean; lead?: string } = {}
	) {
		this.jobId = jobId;
		this.sourceId = sourceId;
		this.#corrections = [`corrections ${jobId} ${sourceId}`];
		this.#scored = scored;
		this.#lead = lead;
	}

	async load() {
		// An Undo this document's review offered before it was closed would not show here.
		withdrawUndo(this.#corrections);
		try {
			this.job = await api.getJob(this.jobId);
			await this.refresh();
			if (this.source?.kind === 'text') {
				this.text = await api.sourceText(this.jobId, this.sourceId);
			}
		} catch (e) {
			this.error = describeError(e, messages());
		}
	}

	/** Reloads the job and clears cached previews for this source after pairing or unpairing a scan. */
	async reloadScan(): Promise<void> {
		pages.forgetSource(this.jobId, this.sourceId);
		this.preview = null;
		this.job = await api.getJob(this.jobId);
		if (this.#page >= 0) this.showPage(this.#page);
	}
	async refresh() {
		this.#rescoring.cancel();
		this.views = await api.sourcePieces(this.jobId, this.sourceId);
		if (this.#scored) await this.#rescore();
	}

	/** The error rates read again; an answer a later reading overtook is left out. */
	async #rescore() {
		const asked = ++this.#scoreAsked;
		const report = await api.compareSource(this.jobId, this.sourceId);
		if (asked === this.#scoreAsked) this.report = report;
	}

	#scoreAsked = 0;
	/** The error rates read once the researcher stops saving: scoring reads every piece of the
	 * source under every set-up, and a correction typed and saved again would ask it each time. */
	readonly #rescoring = later(() => {
		this.#rescore().catch((e) => (this.error = describeError(e, messages())));
	}, RESCORE_AFTER);

	/** Shows page `index` of a scan; only the last page asked for is shown. A page shown lately
	 * is shown at once from those kept, and the pages beside it are read ahead. */
	showPage(index: number) {
		this.#page = index;
		this.preview = null;
		if (!this.paged) return;
		const at = (index: number) => ({ jobId: this.jobId, sourceId: this.sourceId, index });
		const kept = pages.kept(at(index));
		if (kept) this.preview = kept;
		const shown = kept ? Promise.resolve(kept) : pages.page(at(index));
		shown
			.then((p) => {
				if (this.#page !== index) return;
				this.preview = p;
				// The neighbours, once this one is here: turning the page finds it ready.
				const last = this.views.reduce((most, v) => Math.max(most, v.index), index);
				if (index < last) pages.ahead(at(index + 1));
				if (index > 0) pages.ahead(at(index - 1));
			})
			// Not drawable: `PageImage` shows the error (a file moved or deleted, say) in its place.
			.catch((e) => {
				if (this.#page === index) this.preview = unreadPage(describeError(e, messages()));
			});
	}

	/** Makes a change once those asked for before it are made: each on what the one before left,
	 * and what must not act on answers about to change waits for them all (`mark`). The Undo of
	 * the change before is withdrawn: it would take this one back too. What `work` gives, or null
	 * when it failed, the error shown. */
	async change<T>(work: () => Promise<T>): Promise<T | null> {
		withdrawUndo(this.#corrections);
		this.error = null;
		const before = this.#changes;
		let settle: (made: boolean) => void = () => undefined;
		const own = new Promise<boolean>((resolve) => (settle = resolve));
		this.#changes = own;
		let made = (await before) ?? true;
		try {
			return await work();
		} catch (e) {
			made = false;
			this.error = describeError(e, messages());
			return null;
		} finally {
			settle(made);
			if (this.#changes === own) this.#changes = null;
		}
	}

	/** Says what the change just made did, with an Undo that puts the corrections it touched back
	 * whole, as they stood before it: until another change to the document (`change`), and not at
	 * all when one was asked for meanwhile. */
	undoable(said: string, undo: () => void): void {
		const action = { label: messages().common.undo, run: undo, whole: this.#corrections };
		toast(said, this.#changes ? {} : { action });
	}

	/** Waits for the changes asked for, made or not: what is opened to be corrected after it holds
	 * them, and saving it whole undoes none. */
	async settled(): Promise<void> {
		while (this.#changes) await this.#changes;
	}

	/** Stores a correction, or only whether a piece is reviewed. False when it failed, the error
	 * shown. */
	async save(c: Saved): Promise<boolean> {
		const before = this.#view(c.setup.id, c.index);
		const saved = await this.change(async () => {
			await this.#store(c);
			return true;
		});
		if (!saved) return false;
		const lost = this.#view(c.setup.id, c.index)?.times_lost;
		if (before && lost && !before.times_lost) {
			const { corrected_text: text, reviewed } = before;
			this.undoable(messages().transcripts.timesJustLost, () => {
				void this.save({ ...c, text, reviewed });
			});
		} else this.#sayKept();
		return true;
	}

	/** Says that a correction was kept and what follows: the result files, but for an imported
	 * transcript or XML extraction, which has none. */
	#sayKept(): void {
		const m = messages();
		toast(
			this.source?.imported || this.source?.imported_ocr ? m.transcripts.saved : m.review.saved
		);
	}

	/** Takes reading `text` into a piece's text as a correction, at place `e` of the text `view`
	 * shows. It is made on the text the changes asked for before it leave, the place found again
	 * there, so two readings used one right after the other both stay. Where one of those changes
	 * changed the words themselves nothing is replaced, and that is said. The place where the
	 * reading then starts; null when it was not taken. */
	async take(view: PieceView, e: Entry, text: string): Promise<number | null> {
		const { setup_id, index } = view;
		const at = await this.change(async () => {
			const place = this.placeNow(view, e);
			const now = this.#view(setup_id, index);
			if (!place || !now) throw new Error(messages().review.wordsChanged);
			const by = readingIn(shownText(now), { ...e, ...place }, text);
			await this.#store({
				setup: { id: setup_id },
				index,
				text: replace(shownText(now), by),
				reviewed: now.reviewed
			});
			const after = this.#view(setup_id, index);
			if (after) this.#became.set(now, { view: after, by });
			return by.start;
		});
		if (at !== null) this.#sayKept();
		return at;
	}

	/** Where a place of the text `view` shows stands in that piece's text as it is now, once the
	 * readings taken since are in it; null when they, or another change, changed its words. */
	placeNow(view: PieceView, at: Place): Place | null {
		let place: Place | null = at;
		let from = view;
		for (let next = this.#became.get(from); next && place; next = this.#became.get(from)) {
			place = placeAfter(place, next.by);
			from = next.view;
		}
		const now = this.#view(view.setup_id, view.index);
		return now && shownText(now) === shownText(from) ? place : null;
	}

	#view(setupId: string, index: number): PieceView | undefined {
		return this.views.find((v) => v.setup_id === setupId && v.index === index);
	}

	/** Keeps a correction and shows its piece as it now reads (the result files are written again
	 * a few seconds later). */
	async #store(c: Saved): Promise<void> {
		const saved = await api.saveCorrection({
			job_id: this.jobId,
			setup_id: c.setup.id,
			source_id: this.sourceId,
			index: c.index,
			text: c.text ?? null,
			fields: c.fields ?? undefined,
			reviewed: c.reviewed,
			updated_at: 0
		});
		// The one piece as it now reads, in place of every piece of the source read again.
		if (this.views.some((v) => samePiece(v, saved))) {
			this.views = corrected(this.views, saved);
			if (this.#scored) this.#rescoring.ask();
		} else await this.refresh();
	}

	/** Marks a piece reviewed, or not, with the text and answers it then holds: a change still
	 * being made (a cell just left for the button) is waited for, and when it fails the piece is
	 * left as it was, the reason still shown. */
	async mark(setup: Setup, index: number, reviewed: boolean): Promise<boolean> {
		while (this.#changes) if (!(await this.#changes)) return false;
		const view = this.#view(setup.id, index);
		if (!view) return false;
		return this.save({
			setup,
			index,
			text: view.corrected_text,
			fields: view.corrected_fields,
			reviewed
		});
	}

	/** Makes one change to a page's rows in a records analysis (a cell, a row added or
	 * removed), kept apart from the model's, and reads the pieces again. False when it failed,
	 * the error shown. */
	async editRows(setup: Setup, index: number, change: RowEdit): Promise<boolean> {
		const made = await this.change(async () => {
			await api.editRows(this.jobId, setup.id, this.sourceId, index, change);
			await this.refresh();
			return true;
		});
		return made ?? false;
	}

	/** Renames a listed name in every set-up that found it, or takes it out when `to` is null,
	 * all or none, and reads the pieces again. The set-ups' corrections as they stood, to put
	 * back with `putBack`; null when it failed, the error shown. */
	renameListed(
		index: number,
		key: string,
		from: string,
		to: string | null
	): Promise<Correction[] | null> {
		return this.change(async () => {
			const before = await api.renameListed(this.jobId, this.sourceId, index, key, from, to);
			await this.refresh();
			return before;
		});
	}

	/** Adds names or choices a model missed to a list answer in every set-up that read the
	 * piece, and reads the pieces again when any was added. What became of each item, with the
	 * set-ups' corrections as they stood to put back with `putBack`; null when it failed, the
	 * error shown. */
	addListed(index: number, key: string, text: string): Promise<ListedAdded | null> {
		return this.change(async () => {
			const result = await api.addListed(this.jobId, this.sourceId, index, key, [text]);
			if (result.before.length > 0) await this.refresh();
			return result;
		});
	}

	/** Puts corrections back as they stood, all or none, and reads the pieces again. False when
	 * it failed, the error shown. */
	async putBack(corrections: Correction[]): Promise<boolean> {
		const made = await this.change(async () => {
			await api.saveCorrections(corrections);
			await this.refresh();
			return true;
		});
		return made ?? false;
	}
}

/** Where each boundary between panes sits, as shares of the width, the panes left of `i`
 * and right of it each kept at least `min` wide. */
export function moveCut(cuts: number[], i: number, at: number, min: number): number[] {
	const lo = (cuts[i - 1] ?? 0) + min;
	const hi = (cuts[i + 1] ?? 1) - min;
	return cuts.map((c, j) => (j === i ? Math.min(Math.max(at, lo), hi) : c));
}

/** The grid columns for panes divided at `cuts`. */
export function columns(cuts: number[]): string {
	return [...cuts, 1].map((c, i) => `minmax(0, ${c - (cuts[i - 1] ?? 0)}fr)`).join(' ');
}

/** The narrowest share a pane may take: about 16rem, or less in a narrow window. */
export function minShare(width: number): number {
	return width > 0 ? Math.min(0.3, 260 / width) : 0.2;
}

const LAYOUT_KEY = 'kalamu.review.layout';
const TWO = 0.475;
const THREE: [number, number] = [0.33, 0.665];

type Stored = { two: number; three: [number, number]; compare: boolean };

function readLayout(s: unknown): Stored | null {
	const v = s as Partial<Stored> | null;
	if (typeof v?.two !== 'number' || !Array.isArray(v.three) || v.three.length !== 2) return null;
	return {
		two: v.two,
		three: [Number(v.three[0]), Number(v.three[1])],
		compare: v.compare === true
	};
}

/** The panes' boundaries, the same in every review: one beside the text, two while a compared
 * text is open beside it. Remembered on this computer, with whether that text is open. */
class Layout {
	two = $state(TWO);
	three = $state<[number, number]>([...THREE]);
	compare = $state(false);

	constructor() {
		const s = recall(LAYOUT_KEY, readLayout, null);
		if (s) {
			this.two = s.two;
			this.three = s.three;
			this.compare = s.compare;
		}
	}

	cuts(third: boolean): number[] {
		return third ? this.three : [this.two];
	}

	/** Moves boundary `i` to `at` in a review `width` pixels wide. */
	move(i: number, at: number, width: number, third: boolean) {
		const cuts = moveCut(this.cuts(third), i, at, minShare(width));
		if (third) this.three = [cuts[0], cuts[1]];
		else this.two = cuts[0];
		this.#keep();
	}

	/** Puts boundary `i` back where it starts. */
	reset(i: number, width: number, third: boolean) {
		this.move(i, third ? THREE[i] : TWO, width, third);
	}

	toggleCompare() {
		this.compare = !this.compare;
		this.#keep();
	}

	#keep() {
		keep(LAYOUT_KEY, { two: this.two, three: this.three, compare: this.compare });
	}
}

export const layout = new Layout();
