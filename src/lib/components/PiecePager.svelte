<script lang="ts">
	// The text review's way between pieces: the previous one, a list of them all (each marked
	// once reviewed), the next one. Turning may wait on a correction being kept or let go, so the
	// list stays on the piece shown until the review turns.
	import Icon from './Icon.svelte';
	import type { StripItem } from './PageStrip.svelte';
	import { messages } from '#lib/i18n/index.js';

	let {
		items,
		index,
		onstep,
		ongoto
	}: {
		/** The pieces, in order. */
		items: StripItem[];
		/** The piece shown. */
		index: number;
		onstep: (delta: number) => void;
		ongoto: (index: number) => void;
	} = $props();
	const m = messages();
	const place = $derived(items.findIndex((item) => item.index === index));
</script>

<button
	class="btn sm icon ghost"
	aria-label={m.review.previous}
	title={m.review.previous}
	disabled={place <= 0}
	onclick={() => onstep(-1)}
>
	<Icon name="previous" />
</button>
<select
	class="pages"
	aria-label={m.review.title}
	value={index}
	onchange={(e) => {
		const list = e.currentTarget;
		ongoto(Number(list.value));
		// Kept on the piece shown while the researcher is asked about a correction.
		list.value = String(index);
	}}
>
	{#each items as item (item.index)}
		<option value={item.index}>
			{item.done ? m.review.pieceReviewed(item.label) : item.label}
		</option>
	{/each}
</select>
<button
	class="btn sm icon ghost"
	aria-label={m.review.next}
	title={m.review.next}
	disabled={place >= items.length - 1}
	onclick={() => onstep(1)}
>
	<Icon name="chevron" />
</button>

<style>
	.pages {
		min-height: var(--control-sm);
		max-width: 14rem;
		font-family: var(--font-mono);
		font-size: var(--type-xs);
	}
</style>
