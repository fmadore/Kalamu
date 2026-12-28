<script lang="ts">
	// Where two works read as one are told apart: the reference's words one by one, a click on the
	// first word of the second cutting it there, so nothing is typed and no word can be lost. The
	// words are one tab stop, the arrow keys going from one to the next. A reference already in
	// several stretches is cut between two of them by the first word of the second, too.
	import { tick } from 'svelte';
	import type { CitedReference } from '#lib/bindings/CitedReference.js';
	import { wordsOf } from '#lib/bibliography.js';
	import { messages } from '#lib/i18n/index.js';
	import { rovingStop, rovingTarget } from '#lib/keys.js';

	let {
		reference,
		oncut,
		oncancel
	}: {
		reference: CitedReference;
		/** The row cut, and where in its words the second reference begins; 0 before its first. */
		oncut: (row: number, at: number) => void;
		oncancel: () => void;
	} = $props();
	const m = messages();
	const b = m.bibliography;

	const rows = $derived(reference.rows.map((row) => wordsOf(row.printed)));
	const named = (row: number, at: number) => `${row}/${at}`;
	/** Where it can be cut: before any word but the very first. */
	const cuts = $derived(rows.flatMap((words, r) => words.map((w) => named(r, w.at))).slice(1));
	let wanted = $state<string | null>(null);
	const stop = $derived(rovingStop(cuts, wanted));

	let box = $state<HTMLElement | null>(null);
	async function focusStop() {
		await tick();
		box?.querySelector<HTMLElement>('[tabindex="0"]')?.focus();
	}
	$effect(() => {
		if (box) void focusStop();
	});

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			return oncancel();
		}
		if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || stop === null) return;
		// Right to left, the next word is the one on the left.
		const mirrored: Record<string, string> = { ArrowLeft: 'ArrowRight', ArrowRight: 'ArrowLeft' };
		const mirror = box && getComputedStyle(box).direction === 'rtl';
		const key = mirror ? (mirrored[e.key] ?? e.key) : e.key;
		const to = rovingTarget(cuts, stop, key);
		if (to === null) return;
		e.preventDefault();
		wanted = to;
		void focusStop();
	}
</script>

<div class="split">
	<p class="ask">{b.splitWhere}<span class="sr-only"> {b.splitKeys}</span></p>
	<div class="words" role="group" aria-label={b.splitWords} dir="auto" bind:this={box}>
		{#each rows as words, r (r)}
			{#each words as { word, at } (at)}
				{const name = $derived(named(r, at))}
				{#if name === '0/0'}{word}{' '}{:else}<button
						type="button"
						class="word"
						tabindex={name === stop ? 0 : -1}
						{onkeydown}
						onfocus={() => (wanted = name)}
						onclick={() => oncut(r, at)}
					>
						{word}
					</button>{' '}{/if}
			{/each}
		{/each}
	</div>
	<button type="button" class="btn sm ghost" onclick={oncancel}>{m.common.cancel}</button>
</div>

<style>
	.split {
		display: grid;
		gap: var(--space-2);
		justify-items: start;
	}
	.ask {
		margin: 0;
		font-size: var(--type-sm);
		color: var(--text-bright);
	}
	.words {
		font-family: var(--font-text);
		font-size: var(--type-md);
		line-height: 1.9;
		color: var(--text-bright);
	}
	/* The cut stands before the word: a rule in the researcher's blue. */
	.word {
		padding: 0.1em 0.15em;
		border: 0;
		border-inline-start: 2px solid transparent;
		background: none;
		color: inherit;
		font: inherit;
		cursor: pointer;
	}
	.word:hover,
	.word:focus-visible {
		border-inline-start-color: var(--hand);
		background: var(--hand-wash);
		outline: none;
	}
</style>
