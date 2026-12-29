// The player's place followed in a recording's transcript, from the text review's set-up: the
// passage the player is at is marked in the text, drawn again with the text, and kept in view
// while it plays, unless the researcher has just scrolled the text away (`heard.ts` finds it).

import { tick } from 'svelte';
import { reveal } from './caret.js';
import { clearSpan, markSpan } from './found.js';
import { placeLines } from './heard.js';
import type { TextSide } from './regions.svelte.js';

/** How long after the researcher scrolled the text the player's place is followed again. */
const PAUSE_MS = 4_000;

/** Where the player is: its turn (from 0, -1 for none) and whether it plays. `chosen` where there
 * is nothing to play and the researcher chose the turn: the text goes to it, once. */
export interface Heard {
	line: number;
	playing: boolean;
	chosen?: boolean;
}

/** What the review gives the player's place: the text pane, besides whether a recording is
 * shown, the player's turns, and where it is. */
export interface Listening extends TextSide {
	recording: () => boolean;
	turns: () => string[];
	heard: () => Heard;
}

export function followHeard(side: Listening): void {
	/** Where each of the player's turns stands in the text shown, corrections included. */
	const placed = $derived(side.recording() ? placeLines(side.text(), side.turns()) : []);
	/** When the researcher last scrolled the text. */
	let scrolledAt = 0;
	/** The turn chosen that the text went to: drawn again, the text stays where it was read. */
	let gone: Heard | null = null;
	$effect(() => {
		const pane = side.pane();
		if (!pane) return;
		const scrolled = () => (scrolledAt = Date.now());
		const events = ['wheel', 'touchmove', 'keydown'] as const;
		for (const name of events) pane.addEventListener(name, scrolled, { passive: true });
		return () => events.forEach((name) => pane.removeEventListener(name, scrolled));
	});
	$effect(() => {
		const heard = side.heard();
		const span = side.editing() ? null : (placed[heard.line] ?? null);
		const { playing, chosen } = heard;
		const pane = side.pane();
		void side.redrawn();
		if (!pane || !side.recording()) return;
		let ended = false;
		void tick().then(() => {
			if (ended) return;
			const at = markSpan('heard', pane, '.t', span);
			const goes = chosen ? gone !== heard : playing && Date.now() - scrolledAt > PAUSE_MS;
			if (!at || !goes) return;
			if (chosen) gone = heard;
			reveal(pane, at);
		});
		return () => {
			ended = true;
			clearSpan('heard');
		};
	});
}
