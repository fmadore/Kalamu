// The readings taken into the review's text as corrections, one after another without waiting for
// the last to be saved. Where the focus was in the readings, it goes back to the text once the
// reading is in it and the differences are worked out again: to its place, or to the next one if
// that place no longer differs.

import { tick, untrack } from 'svelte';
import type { Entry } from './apparatus.js';
import type { Differences } from './differences.svelte.js';
import { wordsIn, type Readings } from './readings.svelte.js';

export interface TakenPlaces {
	/** The pane of the text shown. */
	textPane: () => HTMLElement | null;
	/** How many other texts the one shown is compared with. */
	witnesses: () => number;
	/** Saves `text` at `e`'s place as a correction, and says where it now stands; null when it
	 * could not be. */
	take: (e: Entry, text: string) => Promise<number | null>;
}

/** Made as the review's component starts, whose effects it adds one to. */
export class ReadingsTaken {
	/** Where the focus goes back to, and after which round of comparisons. */
	#back = $state.raw<{ at: number; round: number } | null>(null);
	/** How many readings are still being saved. */
	#saving = $state(0);
	readonly #readings: Readings;
	readonly #differences: Differences;
	readonly #places: TakenPlaces;

	constructor(readings: Readings, differences: Differences, places: TakenPlaces) {
		this.#readings = readings;
		this.#differences = differences;
		this.#places = places;
		$effect(() => this.#giveBack());
	}

	#giveBack(): void {
		const want = this.#back;
		if (
			!want ||
			this.#saving > 0 ||
			this.#differences.rounds <= want.round ||
			this.#differences.received < this.#places.witnesses()
		)
			return;
		const entries = this.#differences.entries;
		const target = entries.find((x) => x.start >= want.at) ?? entries.at(-1);
		untrack(() => {
			this.#back = null;
			if (target) this.#readings.stepped = target.id;
		});
		void tick().then(() => {
			const pane = this.#places.textPane();
			const words = target ? wordsIn(pane, target.id) : null;
			if (words) words.focus({ preventScroll: true });
			else if (pane?.hasAttribute('tabindex')) pane.focus({ preventScroll: true });
		});
	}

	/** Takes a reading into the text as a correction; the model's own text stays. */
	async use(e: Entry, text: string): Promise<void> {
		const back = this.#readings.leave(e.id)
			? { at: e.start, round: this.#differences.rounds }
			: null;
		if (back) this.#back = back;
		this.#saving++;
		const at = await this.#places.take(e, text);
		this.#saving--;
		// Not taken, the focus still goes back when another reading changed the text meanwhile.
		if (!back || this.#back !== back) return;
		if (at !== null) this.#back = { ...back, at };
		else if (this.#differences.rounds === back.round) this.#back = null;
	}

	/** Forgets where the focus was to go, as on turning the page. */
	forget(): void {
		this.#back = null;
	}
}
