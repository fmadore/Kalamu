// Where the review's text and each witness compared with it read differently: the shell works
// the differences out afresh whenever the text or a witness's changes, each witness's as it
// comes in, and an answer for a text no longer shown is dropped. The review read again with the
// same texts, as when a page is marked reviewed, keeps those worked out. Made while the review
// is set up, which its effect belongs to.

import { apparatus, type Entry } from './apparatus.js';
import type { DiffSpan } from './bindings/DiffSpan.js';
import type { Witness } from './compare.svelte.js';
import { untrack } from 'svelte';
import { api } from './tauri.js';

/** A text and what it is compared with. */
export interface Compared {
	text: string;
	witnesses: Witness[];
}

/** `now`, or `before` itself when it compares the same texts, so what follows from them is not
 * worked out again. */
export function stillCompared(before: Compared | undefined, now: Compared): Compared {
	const same =
		before?.text === now.text &&
		before.witnesses.length === now.witnesses.length &&
		before.witnesses.every((w, i) => {
			const other = now.witnesses[i];
			return w.key === other.key && w.siglum === other.siglum && w.text === other.text;
		});
	return same ? before : now;
}

export class Differences {
	/** Each witness's differences from the text, by its key, once worked out. Replaced whole
	 * with each answer, never changed in place. */
	spans = $state.raw<Record<string, DiffSpan[]>>({});
	/** How many times the differences were worked out afresh. */
	rounds = $state(0);
	readonly #text: () => string;
	readonly #witnesses: () => Witness[];
	#before: Compared | undefined;
	/** The texts compared, the same object until one of them changes. */
	readonly #compared = $derived.by(
		() =>
			(this.#before = stillCompared(this.#before, {
				text: this.#text(),
				witnesses: this.#witnesses()
			}))
	);
	/** The places where a witness reads differently, with every reading, from those worked out. */
	readonly entries: Entry[] = $derived.by(() =>
		apparatus(
			this.#compared.text,
			this.#compared.witnesses
				.filter((w) => this.spans[w.key])
				.map((w) => ({ siglum: w.siglum, spans: this.spans[w.key] }))
		)
	);
	/** How many witnesses' differences are worked out. */
	readonly received = $derived(Object.keys(this.spans).length);

	constructor(text: () => string, witnesses: () => Witness[]) {
		this.#text = text;
		this.#witnesses = witnesses;
		$effect(() => {
			const { text: shown, witnesses: list } = this.#compared;
			this.spans = {};
			untrack(() => this.rounds++);
			// Set when the text or the witnesses change again, or the review closes: a late answer
			// for this round is dropped.
			let gone = false;
			for (const w of list) {
				api
					.diffTexts(shown, w.text)
					.then((d) => {
						if (!gone && this.#text() === shown) this.spans = { ...this.spans, [w.key]: d };
					})
					.catch(() => undefined);
			}
			return () => {
				gone = true;
			};
		});
	}
}
