// A project's comparison table (#675): which documents and which analyses it compares and how
// they are laid out, remembered for the project; what is looked for in it; the page Rust
// gathered, asked for again at every choice and whenever the project changes; and what is opened
// under a row. Rust says which documents are selected, what became of each and which reading
// stands: this holds the choices, and drops a slower answer to an earlier asking. The table left
// for a review is found on the way back as it was, for as long as Kalamu runs.

import type { MatrixAnalysis } from './bindings/MatrixAnalysis.js';
import type { MatrixAnswer } from './bindings/MatrixAnswer.js';
import type { MatrixAsk } from './bindings/MatrixAsk.js';
import type { MatrixDecision } from './bindings/MatrixDecision.js';
import type { MatrixFilter } from './bindings/MatrixFilter.js';
import type { MatrixOrder } from './bindings/MatrixOrder.js';
import type { MatrixPage } from './bindings/MatrixPage.js';
import type { MatrixState } from './bindings/MatrixState.js';
import type { ProjectView } from './bindings/ProjectView.js';
import { describeError } from './errors.js';
import { messages } from './i18n/index.js';
import { answerKey, isOf } from './matrix.js';
import { keepFor, recallFor } from './stored.js';
import { matrixApi } from './tauriMatrix.js';

/** The choices last made in each project, on this computer. */
const KEY = 'kalamu.project.compare';

/** Documents drawn at first, and added each time more are asked for: their rows are tall. */
export const STEP = 50;

/** Which documents and which analyses, and how they are laid out. */
export interface Choices {
	/** A collection's id; empty for the whole project. */
	collection: string;
	tag: string;
	/** Empty until one is chosen: those kept if any is, else all of them. */
	decision: MatrixDecision | '';
	/** The analyses shown, by their ids; none for the one that read the most. */
	analyses: string[];
	/** Where a document was read several times, the kinds of reading that stand. */
	stands: string[];
	/** The columns not shown. */
	hidden: string[];
	order: MatrixOrder;
}

const FIRST: Choices = {
	collection: '',
	tag: '',
	decision: '',
	analyses: [],
	stands: [],
	hidden: [],
	order: 'title'
};

const DECISIONS: (MatrixDecision | '')[] = ['', 'kept', 'set_aside', 'undecided', 'all'];
export const ORDERS: MatrixOrder[] = ['title', 'author', 'year'];

/** What was remembered, each choice that no longer reads as one left out. */
function remembered(stored: unknown): Choices | null {
	if (typeof stored !== 'object' || stored === null) return null;
	const v = stored as Record<string, unknown>;
	const text = (of: unknown) => (typeof of === 'string' ? of : '');
	const ids = (of: unknown) =>
		Array.isArray(of) ? of.filter((id): id is string => typeof id === 'string') : [];
	return {
		collection: text(v.collection),
		tag: text(v.tag),
		decision: DECISIONS.find((d) => d === v.decision) ?? '',
		analyses: ids(v.analyses),
		stands: ids(v.stands),
		hidden: ids(v.hidden),
		order: ORDERS.find((o) => o === v.order) ?? 'title'
	};
}

const NOTHING: MatrixFilter = { words: '', states: [], answers: [] };

/** What is opened under a document's row: an answer, the researcher's memos on it, or the
 * readings an analysis made of it. */
export type Opened = { document: string } & (
	| { what: 'answer'; analysis: string; column: string }
	| { what: 'memos' }
	| { what: 'readings'; analysis: string }
);

/** A table as it was left. */
interface Left {
	given: string | undefined;
	chosen: Choices;
	filter: MatrixFilter;
	limit: number;
	page: MatrixPage | null;
	opened: Opened | null;
	scroll: { top: number; left: number };
}
const left = new Map<string, Left>();

export class Comparing {
	readonly #project: string;
	/** The collection the project's page was on when the table opened. */
	readonly #given: string | undefined;
	/** Raised by each asking, so a slower answer to an earlier one is dropped. */
	#ticket = 0;

	chosen = $state.raw<Choices>(FIRST);
	filter = $state.raw<MatrixFilter>(NOTHING);
	/** The words as they are typed; those looked for follow once typing settles. */
	typed = $state('');
	limit = $state(STEP);
	/** The table as Rust last answered it; null before the first answer. With `error` it answers
	 * what was asked before. */
	page = $state.raw<MatrixPage | null>(null);
	opened = $state.raw<Opened | null>(null);
	loading = $state(false);
	error = $state<string | null>(null);
	/** Where the table was scrolled to when it was left. */
	readonly scroll: { top: number; left: number };

	/** What is asked of Rust, as the choices stand. */
	readonly ask = $derived.by<MatrixAsk>(() => {
		const { collection, tag, decision, analyses, stands, hidden, order } = this.chosen;
		return {
			project: this.#project,
			...(collection ? { collection } : {}),
			...(tag ? { tag } : {}),
			...(decision ? { decision } : {}),
			...(analyses.length > 0 ? { analyses } : {}),
			...(stands.length > 0 ? { stands } : {}),
			...(hidden.length > 0 ? { columns: { kind: 'but' as const, columns: hidden } } : {}),
			filter: this.filter,
			order
		};
	});
	/** The same as one value, which changes only when a choice does. */
	readonly asked = $derived(JSON.stringify([this.ask, this.limit]));

	/** `given` is the collection the project's page was on: its documents are compared first,
	 * whatever was compared last, but another one chosen since is not undone by coming back. */
	constructor(view: ProjectView, given: string | undefined) {
		this.#project = view.project.id;
		this.#given = given;
		const before = left.get(this.#project);
		const chosen = before?.chosen ?? recallFor(KEY, this.#project, remembered) ?? FIRST;
		const collection = given && given !== before?.given ? given : chosen.collection;
		this.chosen = {
			...chosen,
			// One no longer in the project, or a tag no document carries any longer, asks nothing.
			collection: view.collections.some((c) => c.collection.id === collection) ? collection : '',
			tag: view.tags.some((t) => t.name === chosen.tag) ? chosen.tag : ''
		};
		this.filter = before?.filter ?? NOTHING;
		this.typed = this.filter.words;
		this.limit = before?.limit ?? STEP;
		this.page = before?.page ?? null;
		this.opened = before?.opened ?? null;
		this.scroll = before?.scroll ?? { top: 0, left: 0 };
	}

	/** Keeps the table as it stands, for the way back to find it so. */
	leave(scroll: { top: number; left: number }): void {
		const { chosen, filter, limit, page, opened } = this;
		left.set(this.#project, { given: this.#given, chosen, filter, limit, page, opened, scroll });
	}

	/** Changes how the table is laid out, and remembers it for the project. */
	choose(part: Partial<Choices>): void {
		this.chosen = { ...this.chosen, ...part };
		keepFor(KEY, this.#project, this.chosen, 100);
	}

	/** Compares other documents: from the first of them. */
	take(part: Pick<Partial<Choices>, 'collection' | 'tag' | 'decision' | 'order'>): void {
		this.limit = STEP;
		this.choose(part);
	}

	/** Shows an analysis or takes it out, one always staying. The answers asked of one taken out
	 * go with it: with its columns gone, no document would have them. */
	toggleAnalysis(id: string): void {
		const shown = (this.page?.analyses ?? []).filter((a) => (a.id === id ? !a.shown : a.shown));
		if (shown.length === 0) return;
		const columns = shown.flatMap((a) => a.columns.map((c) => c.id));
		const answers = this.filter.answers.filter((a) => columns.some((c) => isOf(a.of, c)));
		if (answers.length < this.filter.answers.length) this.look({ answers });
		this.choose({ analyses: shown.map((a) => a.id) });
	}

	/** Where `analysis` read a document several times, the kind of reading that stands; empty to
	 * be asked for each. */
	stand(analysis: MatrixAnalysis, kind: string): void {
		const others = this.chosen.stands.filter((s) => !analysis.kinds.some((k) => k.id === s));
		this.choose({ stands: kind ? [...others, kind] : others });
	}

	toggleColumn(id: string): void {
		const { hidden } = this.chosen;
		this.choose({
			hidden: hidden.includes(id) ? hidden.filter((c) => c !== id) : [...hidden, id]
		});
	}

	/** Looks for something else in the table: from the first document that has it. */
	look(part: Partial<MatrixFilter>): void {
		this.limit = STEP;
		this.filter = { ...this.filter, ...part };
	}

	toggleState(state: MatrixState): void {
		const { states } = this.filter;
		this.look({
			states: states.includes(state) ? states.filter((s) => s !== state) : [...states, state]
		});
	}

	/** Asks for an answer too; the same twice asks once. */
	askFor(answer: MatrixAnswer): void {
		const others = this.filter.answers.filter((a) => answerKey(a) !== answerKey(answer));
		this.look({ answers: [...others, answer] });
	}

	stopAsking(answer: MatrixAnswer): void {
		this.look({
			answers: this.filter.answers.filter((a) => answerKey(a) !== answerKey(answer))
		});
	}

	/** Whether anything is looked for. */
	get filtered(): boolean {
		const { words, states, answers } = this.filter;
		return words.trim() !== '' || states.length > 0 || answers.length > 0;
	}

	/** Every document compared, whatever was looked for. */
	clear(): void {
		this.typed = '';
		this.look(NOTHING);
	}

	/** Opens something under a row, in place of what was; the same again closes it. */
	toggle(what: Opened): void {
		this.opened = JSON.stringify(what) === JSON.stringify(this.opened) ? null : what;
	}

	/** Asks Rust for the table. The one shown stays until the answer comes. */
	async load(): Promise<void> {
		const mine = ++this.#ticket;
		this.loading = true;
		try {
			const read = await matrixApi.answerMatrix(this.ask, 0, this.limit, messages().locale.tag);
			if (mine !== this.#ticket) return;
			this.page = read;
			this.error = null;
		} catch (e) {
			if (mine !== this.#ticket) return;
			this.error = describeError(e, messages());
		} finally {
			if (mine === this.#ticket) this.loading = false;
		}
	}
}
