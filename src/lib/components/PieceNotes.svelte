<script lang="ts">
	// What the text of one page or part is warned of, above it, by reason: an answer that stopped
	// before its end, a quality warning (#466), minutes of a transcript without a word (#687), words in
	// letters of another alphabet (#607), lines whose times a correction lost (#674). With several
	// set-ups each note names those it is about by their letters.
	import { siglum } from '#lib/apparatus.js';
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		cutOffNotes,
		otherLettersNotes,
		resultWarningNotes,
		timesLostNotes,
		wordlessNotes
	} from '#lib/pieces.js';

	let {
		setups,
		views
	}: {
		setups: Setup[];
		/** Each set-up's reading of the piece shown. */
		views: PieceView[];
	} = $props();
	const m = messages();

	const notes = $derived(
		[cutOffNotes, resultWarningNotes, wordlessNotes, otherLettersNotes, timesLostNotes].flatMap(
			(of) =>
				of(
					setups.map((s) => s.id),
					views,
					m
				)
		)
	);
</script>

{#each notes as note (note.text)}
	<p role="note">
		{#if setups.length > 1}{#each note.setups as i (i)}<i class="siglum">
					{siglum(i)}
				</i>{/each}{/if}
		{note.text}
	</p>
{/each}

<style>
	p {
		display: flex;
		align-items: baseline;
		gap: var(--space-2);
		margin: 0 0 var(--space-4);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
</style>
