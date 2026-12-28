// A document's bibliography under review (#664): its references as the researcher leaves them, read
// again whenever its pages change; the one being read, the next to check, in this document and
// then in the job's others; and the changes, each made by the engine in the corrected answers of
// the page it is about, the model's kept apart. A reference is named by its key, which no
// correction moves, and its place on the page is looked up as the change is made: one asked for
// just before may have moved it. A change to the references themselves (one joined, cut in two,
// left out) is taken back from its toast by putting its page's correction back as it stood; a
// value is put back where it is. The focus, lost with what was joined or removed, goes where the
// researcher carries on.

import { tick } from 'svelte';
import { nextToCheck, onPage, printedWords } from './bibliography.js';
import type { CitedReference } from './bindings/CitedReference.js';
import type { Correction } from './bindings/Correction.js';
import type { DocumentReferences } from './bindings/DocumentReferences.js';
import type { PieceView } from './bindings/PieceView.js';
import type { ReferenceAt } from './bindings/ReferenceAt.js';
import type { ReferenceEdit } from './bindings/ReferenceEdit.js';
import { reveal } from './caret.js';
import { standing } from './citedAnswers.svelte.js';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { go } from './nav.svelte.js';
import type { Review } from './review.svelte.js';
import { referencesApi } from './tauriReferences.js';
import { toast } from './toast.svelte.js';

/** What can have the focus in a reference: its words, its first part, the button that says it
 * was checked, the one that leaves it out, the one that cuts a join; or, at the page's end, the
 * one that adds a reference. */
export type FocusOn = 'printed' | 'part' | 'check' | 'leave' | 'separate' | 'add';

/** A reference the model missed, being typed: after another, or at the end of the page. */
export interface Adding {
	after: string | null;
	words: string;
}

/** Opens a job's document in the review, at the page of its first reference to check. */
export async function openToCheck(
	at: { jobId: string; setupId: string; sourceId: string },
	how?: { replace: boolean }
): Promise<void> {
	const { references } = await referencesApi.documentReferences(at.jobId, at.setupId, at.sourceId);
	const index = references.find((r) => r.to_check)?.rows[0]?.index;
	go({ name: 'review', ...at, index }, how);
}

export class ReferencesReview {
	readonly #review: Review;
	readonly #pane: () => HTMLElement | null;
	/** None until read. */
	document = $state.raw<DocumentReferences | null>(null);
	readonly references = $derived<CitedReference[]>(this.document?.references ?? []);
	/** The page shown, by its place among the document's pieces. */
	index = $state(0);
	/** The reference being read, by its key: the one that has, or had last, the focus. */
	current = $state<string | null>(null);
	/** The one the pointer is over. */
	pointed = $state<string | null>(null);
	/** The one whose words are shown one by one, to choose where another begins. */
	splitting = $state<string | null>(null);
	adding = $state<Adding | null>(null);
	/** Reads what follows the last change, or the first opening; the same one asked twice. */
	#last: { views: PieceView[]; setupId: string; done: Promise<void> } | null = null;
	#setupId = '';

	constructor(review: Review, pane: () => HTMLElement | null) {
		this.#review = review;
		this.#pane = pane;
	}

	/** Reads the references under a set-up, unless they were since the pages last changed. */
	read(setupId: string): Promise<void> {
		const { views } = this.#review;
		if (this.#last?.views !== views || this.#last.setupId !== setupId) {
			// Another set-up's references are not shown as this one's meanwhile.
			if (this.#setupId !== setupId) this.document = null;
			this.#setupId = setupId;
			this.#last = { views, setupId, done: this.#fetch(setupId, views) };
		}
		return this.#last.done;
	}

	async #fetch(setupId: string, views: PieceView[]): Promise<void> {
		const { jobId, sourceId } = this.#review;
		const overtaken = () => this.#last?.views !== views || this.#last.setupId !== setupId;
		try {
			const document = await referencesApi.documentReferences(jobId, setupId, sourceId);
			if (!overtaken()) this.document = document;
		} catch (e) {
			if (!overtaken()) this.#review.error = describeError(e, messages());
		}
	}

	#find(key: string): CitedReference | undefined {
		return this.references.find((r) => r.key === key);
	}

	/** Its place in the document, from 1. */
	numberOf(key: string): number {
		return this.references.findIndex((r) => r.key === key) + 1;
	}

	/** Shows another page, with no reference of it being read yet. */
	turnTo(index: number): void {
		this.index = index;
		this.current = null;
		this.pointed = null;
		this.splitting = null;
	}

	/** Whether what is typed for a reference to add would be lost. */
	get unsaved(): boolean {
		return this.adding !== null && this.adding.words.trim() !== '';
	}

	discard(): void {
		this.adding = null;
	}

	/** Closes the reference being typed at the page's end, the focus on what opened it. */
	async cancelAdding(): Promise<void> {
		this.discard();
		await this.#stay(undefined, 'add');
	}

	/** Shows a reference, its page turned to when it is on another, and gives it the focus. */
	async goTo(key: string, on: FocusOn): Promise<void> {
		const row = this.#find(key)?.rows[0];
		if (!row) return;
		if (row.index !== this.index) this.turnTo(row.index);
		this.current = key;
		await this.#focus('[data-ref]', on, (card) => card.dataset.ref === key);
	}

	/** Gives the focus to a part of the first of these the pane holds, or to its words. */
	async #focus(
		these: string,
		on: FocusOn,
		which: (one: HTMLElement) => boolean = () => true
	): Promise<void> {
		await tick();
		const pane = this.#pane();
		const card = [...(pane?.querySelectorAll<HTMLElement>(these) ?? [])].find(which) ?? null;
		const part =
			card?.querySelector<HTMLElement>(`[data-on="${on}"]`) ??
			card?.querySelector<HTMLElement>('[data-on="printed"], [data-on="leave"]');
		part?.focus({ preventScroll: true });
		reveal(pane, card);
	}

	/** Gives the focus to a reference of the page shown or, for one that is not on it, to what
	 * adds one, at the page's end. */
	async #stay(key: string | undefined, on: FocusOn): Promise<void> {
		if (key !== undefined && this.#find(key)?.rows[0]?.index === this.index) {
			return this.goTo(key, on);
		}
		await this.#focus('[data-end]', 'add');
	}

	/** Goes to the next reference to check, or the one before; once the document has none left,
	 * to the next of the job's documents that has. */
	async step(delta: 1 | -1): Promise<void> {
		const next = nextToCheck(this.references, this.current, delta, this.index);
		if (next) await this.goTo(next.key, 'check');
		else if (delta > 0) await this.nextDocument();
	}

	/** Opens the job's next document with references to check, on the first of them. */
	async nextDocument(): Promise<void> {
		const { jobId, sourceId } = this.#review;
		const setupId = this.#setupId;
		try {
			const { documents } = await referencesApi.referenceCounts(jobId, setupId);
			const here = documents.findIndex((d) => d.source_id === sourceId);
			const others = [...documents.slice(here + 1), ...documents.slice(0, Math.max(here, 0))];
			const next = others.find((d) => d.counts.to_check > 0);
			if (!next) return toast(messages().bibliography.nothingLeft);
			await openToCheck({ jobId, setupId, sourceId: next.source_id }, { replace: true });
		} catch (e) {
			this.#review.error = describeError(e, messages());
		}
	}

	/** Makes one change, once those asked for before it are made, and reads the references again.
	 * The page's correction as it stood, to put back; null when it was refused, the error shown. */
	async #make(at: () => ReferenceAt | null, change: ReferenceEdit): Promise<Correction | null> {
		const review = this.#review;
		const setupId = this.#setupId;
		const before = await review.change(async () => {
			const place = at();
			const page = review.views.find((v) => v.setup_id === setupId && v.index === place?.index);
			if (!place || !page) throw new Error(messages().error['reference.none']);
			const stood = standing(review, page);
			await referencesApi.editReference(review.jobId, setupId, review.sourceId, place, change);
			await review.refresh();
			await this.read(setupId);
			return stood;
		});
		// Refused: what the page holds is read again, since it is not what was thought.
		if (!before) await review.refresh().catch(() => undefined);
		return before;
	}

	/** The place of one of a reference's rows as it is when the change is made. */
	readonly #at =
		(key: string, row = 0) =>
		(): ReferenceAt | null => {
			const at = this.#find(key)?.rows[row];
			return at ? { index: at.index, row: at.row } : null;
		};

	/** Offers to put the page's correction back, which shows the reference `key` as it was, or,
	 * for none, the page without the one added. */
	#undoable(said: string, before: Correction, key: string | null): void {
		const setupId = this.#setupId;
		this.#review.undoable(said, () => {
			void (async () => {
				if (!(await this.#review.putBack([before]))) return;
				await this.read(setupId);
				await (key === null ? this.#stay(undefined, 'add') : this.goTo(key, 'printed'));
			})();
		});
	}

	/** A value typed in the column of this key, or in the words of one row; kept in silence, the
	 * field showing it. */
	async set(key: string, column: string, value: string, row = 0): Promise<void> {
		await this.#make(this.#at(key, row), { kind: 'set', key: column, value });
	}

	/** The model's value again. */
	async putBack(key: string, column: string, row = 0): Promise<void> {
		await this.#make(this.#at(key, row), { kind: 'put_back', key: column });
	}

	async check(key: string, value: boolean): Promise<void> {
		await this.#make(this.#at(key), { kind: 'check', value });
	}

	async leaveOut(key: string, value: boolean): Promise<void> {
		const before = await this.#make(this.#at(key), { kind: 'leave_out', value });
		const { said } = messages().bibliography;
		if (before) this.#undoable(value ? said.leftOut : said.putIn, before, key);
	}

	/** Makes it the rest of the reference before it, the focus going where it can be cut off
	 * again: in that reference, or at the top of the page when that one begins on the page before. */
	async join(key: string): Promise<void> {
		const at = this.references.findIndex((r) => r.key === key);
		const into = this.references[at - 1]?.key;
		const before = await this.#make(this.#at(key), { kind: 'join' });
		if (!before) return;
		this.#undoable(messages().bibliography.said.joined, before, key);
		if (into && this.#find(into)?.rows[0]?.index === this.index) await this.goTo(into, 'separate');
		else await this.#focus('[data-rest]', 'separate');
	}

	/** Makes a reference of its own of the row `row` of another, with those after it. The page
	 * shown stays, whichever of the two is on it. */
	async separate(key: string, row: number): Promise<void> {
		const at = this.#find(key)?.rows[row];
		const before = await this.#make(this.#at(key, row), { kind: 'separate' });
		if (!before) return;
		this.#undoable(messages().bibliography.said.separated, before, key);
		const own = this.references.find(
			({ rows: [first] }) => first.index === at?.index && first.row === at.row
		);
		await this.goTo(own && at?.index === this.index ? own.key : key, 'printed');
	}

	/** Cuts a row in two where `second` begins, its own words from there on. */
	async split(key: string, row: number, second: string): Promise<void> {
		this.splitting = null;
		const at = this.references.findIndex((r) => r.key === key);
		const before = await this.#make(this.#at(key, row), { kind: 'split', second });
		if (!before) return;
		this.#undoable(messages().bibliography.said.split, before, key);
		const made = this.references[at + 1];
		if (made) await this.goTo(made.key, 'printed');
	}

	/** Puts in the reference typed, after another or at the end of the page shown. */
	async add(): Promise<void> {
		const { adding } = this;
		if (!adding || adding.words.trim() === '') return;
		const { index } = this;
		const known = new Set(this.references.map((r) => r.key));
		const place = (): ReferenceAt | null => {
			if (adding.after !== null) {
				const last = this.#find(adding.after)?.rows.at(-1);
				return last ? { index: last.index, row: last.row + 1 } : null;
			}
			const rows = this.references.flatMap((r) => r.rows).filter((row) => row.index === index);
			return { index, row: rows.length };
		};
		const before = await this.#make(place, { kind: 'add', printed: adding.words.trim() });
		if (!before) return;
		this.adding = null;
		const added = this.references.find((r) => !known.has(r.key));
		this.#undoable(messages().bibliography.said.added, before, adding.after);
		if (added) await this.goTo(added.key, 'part');
	}

	/** Takes out one the researcher added; the one after it on the page, or before, takes the
	 * focus. */
	async remove(key: string): Promise<void> {
		const at = onPage(this.references, this.index).begun.findIndex((r) => r.key === key);
		const before = await this.#make(this.#at(key), { kind: 'remove' });
		if (!before) return;
		this.#undoable(messages().bibliography.said.removed, before, key);
		const { begun } = onPage(this.references, this.index);
		await this.#stay(begun[Math.min(at, begun.length - 1)]?.key, 'printed');
	}

	/** The words of the reference pointed at, or being read, to mark where they stand in a text. */
	get marked(): string {
		const one = this.#find(this.pointed ?? this.current ?? '');
		return one ? printedWords(one) : '';
	}
}
