// A project's reused passages (#672), as its search shows them: the document asked about, or one
// passage of it, the passages the others share with it, and what the researcher says of each.
// Found in Rust, in the local index; nothing is sent. The last search of each project is kept in
// memory (`keptFor`), so that going to the review and back finds it.

import { Action } from './action.svelte.js';
import type { ReusedPassage } from './bindings/ReusedPassage.js';
import type { ReusePlace } from './bindings/ReusePlace.js';
import type { ReuseReport } from './bindings/ReuseReport.js';
import type { ReuseRequest } from './bindings/ReuseRequest.js';
import type { ReuseVerdict } from './bindings/ReuseVerdict.js';
import type { TextScope } from './bindings/TextScope.js';
import { describeError } from './errors.js';
import { messages, type Messages } from './i18n/index.js';
import { pieceLabel } from './pieces.js';
import { blankScope, keptFor, placeOf } from './reading.svelte.js';
import type { ReuseAsk } from './state.svelte.js';
import { readingApi } from './tauriReading.js';

/** What a passage can be said to be, in the order the choices are shown. */
export const REUSE_VERDICTS: ReuseVerdict[] = [
	'likely_reuse',
	'boilerplate',
	'unrelated',
	'undecided'
];

/** The fewest words in common that can be asked for; Kalamu's own when none is. */
export const FEWEST_WORDS = [10, 15, 25, 50, 100];

/** Where a passage stands in a document: a page, the first and the last of several, a time. */
export function placesOf(p: ReusePlace, m: Messages): string {
	if (p.at_ms !== null || p.last_index === p.index) return placeOf(p, m);
	const { piece: from, last_piece: to } = p;
	return from.kind === 'page' && to.kind === 'page' && !from.half && !to.half
		? m.reuse.pages(from.number, to.number)
		: `${pieceLabel(from, m)} – ${pieceLabel(to, m)}`;
}

export class ReuseSearch {
	/** The document whose words are looked for in the others; null until one is chosen. */
	document = $state<string | null>(null);
	/** One passage of it, as it was selected in its review; null for the whole of it. */
	passage = $state<string | null>(null);
	/** The fewest words in common; null for Kalamu's own. */
	least = $state<number | null>(null);
	scope = $state<TextScope>(blankScope());
	/** Replaced whole by each search and by each decision, never changed in place. */
	report = $state.raw<ReuseReport | null>(null);
	busy = $state(false);
	error = $state<string | null>(null);
	/** Keeps what is said of a passage, and says what went wrong. */
	readonly saying = new Action();
	readonly #project: string;
	/** What was asked for the report shown, whatever is chosen since. */
	#asked: ReuseRequest | null = null;
	/** Raised by each search, so that only the newest one's answer is shown. */
	#ticket = 0;
	/** What was said last, still being kept: the next waits for it, so the last said stays. */
	#said: Promise<unknown> = Promise.resolve();

	/** As it was left, or, with `opening`, looking for what another screen asked. */
	constructor(project: string, opening?: ReuseAsk) {
		this.#project = project;
		if (opening) {
			this.document = opening.documentId;
			this.passage = opening.passage ?? null;
			this.scope.task = opening.task ?? null;
			void this.find();
			return;
		}
		const kept = keptFor(project).reused;
		if (!kept) return;
		this.#asked = kept.request;
		this.document = kept.request.document;
		this.passage = kept.request.passage;
		this.least = kept.request.least;
		this.scope = { ...kept.request.scope };
		this.report = kept.report;
	}

	/** Whether the passages shown are those of one passage alone. */
	get ofPassage(): boolean {
		return this.#asked?.passage != null;
	}

	/** Looks for the passages the document chosen shares with the others. */
	async find(): Promise<void> {
		if (!this.document) return;
		const mine = ++this.#ticket;
		const request: ReuseRequest = {
			document: this.document,
			passage: this.passage,
			scope: $state.snapshot(this.scope),
			least: this.least
		};
		this.busy = true;
		this.error = null;
		try {
			const report = await readingApi.reused(this.#project, request);
			if (mine !== this.#ticket) return;
			this.#asked = request;
			this.#show(report);
		} catch (e) {
			// A newer search replaced this one; its answer comes on its own.
			if (mine !== this.#ticket || (e as { id?: string })?.id === 'search.stopped') return;
			// What was found before was for something else.
			this.#forget();
			this.error = describeError(e, messages());
		} finally {
			if (mine === this.#ticket) this.busy = false;
		}
	}

	/** Chooses a document and looks for its passages, or none, and forgets those shown. */
	choose(document: string | null): void {
		this.document = document;
		this.passage = null;
		if (document) {
			void this.find();
			return;
		}
		this.#ticket++;
		this.busy = false;
		this.error = null;
		this.#forget();
	}

	/** Looks for the whole document once a passage of it alone was looked for. */
	whole(): void {
		this.passage = null;
		void this.find();
	}

	/** An option changed looks again for what was looked for. */
	again(): void {
		if (this.document) void this.find();
	}

	/** Keeps what the researcher says of a passage, or, with no verdict, takes it back. */
	say(passage: ReusedPassage, verdict: ReuseVerdict | null, note: string): Promise<unknown> {
		const task = this.#asked?.scope.task ?? null;
		const work = () =>
			this.saying.run(async () => {
				const said = { passage, task, verdict, note: note.trim() };
				const mark = await readingApi.sayReused(this.#project, said);
				const report = this.report;
				if (!report) return;
				const passages = report.passages.map((p) => (p.id === passage.id ? { ...p, mark } : p));
				this.#show({ ...report, passages });
			});
		return (this.#said = this.#said.then(work));
	}

	#show(report: ReuseReport): void {
		this.report = report;
		if (this.#asked) keptFor(this.#project).reused = { request: this.#asked, report };
	}

	#forget(): void {
		this.report = null;
		this.#asked = null;
		keptFor(this.#project).reused = undefined;
	}
}
