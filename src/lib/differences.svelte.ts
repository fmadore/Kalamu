// Where the review's text and each witness compared with it read differently: the shell works
// the differences out afresh whenever the text or the witnesses change, each witness's as it
// comes in, and an answer for a text no longer shown is dropped. Made while the review is set
// up, which its effect belongs to.

import { apparatus, type Entry } from './apparatus.js';
import type { DiffSpan } from './bindings/DiffSpan.js';
import type { Witness } from './compare.svelte.js';
import { untrack } from 'svelte';
import { api } from './tauri.js';

export class Differences {
	/** Each witness's differences from the text, by its key, once worked out. Replaced whole
	 * with each answer, never changed in place. */
	spans = $state.raw<Record<string, DiffSpan[]>>({});
	/** How many times the differences were worked out afresh. */
	rounds = $state(0);
	readonly #text: () => string;
	readonly #witnesses: () => Witness[];
	/** The places where a witness reads differently, with every reading, from those worked out. */
	readonly entries: Entry[] = $derived.by(() =>
		apparatus(
			this.#text(),
			this.#witnesses()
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
			const shown = this.#text();
			const list = this.#witnesses();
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
