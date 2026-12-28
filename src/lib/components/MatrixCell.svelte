<script lang="ts">
	// An answer in a comparison table, before it is opened: its first words, or its entries by
	// what each says first, the choices made of each in words (a source used told from one only
	// discussed) and how many passages show it. A field with no answer and one that was never
	// asked say which they are, never left blank.
	import type { Field } from '#lib/bindings/Field.js';
	import type { MatrixCell } from '#lib/bindings/MatrixCell.js';
	import { messages } from '#lib/i18n/index.js';
	import { shownOf } from '#lib/matrix.js';

	let {
		cell,
		field,
		open,
		stop,
		opens,
		onopen,
		onkeydown,
		onfocus
	}: {
		cell: MatrixCell;
		field: Field;
		open: boolean;
		/** It holds its row's tab stop. */
		stop: boolean;
		/** What it opens, named for the focus to come back to it. */
		opens: string;
		onopen: () => void;
		onkeydown: (e: KeyboardEvent) => void;
		onfocus: () => void;
	} = $props();
	const m = messages();
	const t = m.matrix;
	/** The entries a cell shows; the others are counted, and there once it is opened. */
	const SHOWN = 3;
	const shown = $derived(shownOf(cell, field));
	const corrected = $derived(cell.kind === 'answer' && cell.corrected === true);
</script>

<button
	type="button"
	class={['cell', { open }]}
	tabindex={stop ? 0 : -1}
	aria-expanded={open}
	aria-controls={open ? 'comparison-opened' : undefined}
	aria-describedby="comparison-keys"
	data-opens={opens}
	onclick={onopen}
	{onkeydown}
	{onfocus}
>
	{#if shown.kind === 'no_answer'}
		<span class="absent">{t.noAnswer}</span>
	{:else if shown.kind === 'not_asked'}
		<span class="absent">{t.notAsked}</span>
	{:else if shown.kind === 'text'}
		<span class={['text own-direction', { choice: field.kind.type === 'choice' }]}>
			{shown.text}
		</span>
	{:else if shown.kind === 'items'}
		<span class="text">
			{#each shown.items as item, i (i)}{#if i > 0}{m.common.semicolon}{/if}<bdi>{item}</bdi>{/each}
		</span>
	{:else}
		{#each shown.entries.slice(0, SHOWN) as entry, i (i)}
			<span class="entry">
				<span class="text own-direction">{entry.title}</span>
				{#if entry.marks.length > 0 || entry.passages}
					<span class="of">
						{#each entry.marks as mark, n (n)}<span class="chip">{mark}</span>{/each}
						{#if entry.passages}<span class="num">{t.passages(entry.passages)}</span>{/if}
					</span>
				{/if}
			</span>
		{/each}
		{#if shown.entries.length > SHOWN}
			<span class="of">{t.moreEntries(shown.entries.length - SHOWN)}</span>
		{/if}
		{#if shown.apart > 0}<span class="of">{t.apart(shown.apart)}</span>{/if}
	{/if}
	{#if corrected}<span class="of hand">{t.corrected}</span>{/if}
</button>

<style>
	.cell {
		display: grid;
		align-content: start;
		gap: var(--space-2);
		width: 100%;
		height: 100%;
		padding: var(--space-3) var(--space-2);
		border: 0;
		background: none;
		color: var(--text-body);
		font-size: var(--type-sm);
		line-height: 1.45;
		text-align: start;
		cursor: pointer;
	}
	.cell:hover {
		background: var(--wash);
	}
	.cell:focus-visible {
		outline-offset: calc(-1 * var(--focus-width));
	}
	/* The answer opened under the row: its cell and what it opened are one ground. */
	.cell.open {
		background: var(--wash);
		box-shadow: inset 0 2px 0 0 var(--text-bright);
	}
	.text {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 6;
		line-clamp: 6;
		font-family: var(--font-text);
		font-size: var(--type-md);
	}
	.text.choice {
		font-family: var(--font-ui);
		font-size: var(--type-sm);
	}
	.entry {
		display: grid;
		gap: var(--space-1);
	}
	.entry .text {
		-webkit-line-clamp: 3;
		line-clamp: 3;
	}
	.of {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.of .chip {
		white-space: normal;
	}
	.of.hand {
		color: var(--hand);
	}
	.absent {
		color: var(--text-muted);
	}
</style>
