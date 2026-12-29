<script lang="ts">
	// The differences of the text in a review, in its pane's bar: how many there are, ticked to
	// highlight them, and the buttons to the previous one and the next. The highlight is switched
	// where it is counted: a line of words of its own took a second row at 1280 px.
	import Icon from './Icon.svelte';
	import { messages } from '#lib/i18n/index.js';
	import { shifted } from '#lib/platform.js';

	let {
		count,
		compared,
		none,
		marked = $bindable(),
		onstep
	}: {
		count: number;
		/** Every other text has been compared: where none differs, the bar can say so. */
		compared: boolean;
		/** What it then says. */
		none: string;
		/** Whether the differences are highlighted. */
		marked: boolean;
		onstep: (delta: 1 | -1) => void;
	} = $props();
	const m = messages();
</script>

{#if count > 0}
	<label class="count" title={m.review.showDiff}>
		<input type="checkbox" bind:checked={marked} aria-label={m.review.showDifferences(count)} />
		<span class="swatch" aria-hidden="true"></span>{m.review.differences(count)}
	</label>
	<!-- `data-step`: pressing them leaves the readings open (`Readings.onPointerDown`). -->
	<button
		class="btn sm icon"
		aria-label={m.review.previousDifference}
		title="{m.review.previousDifference} ({shifted('F')})"
		data-step
		onclick={() => onstep(-1)}
	>
		<Icon name="up" size={14} />
	</button>
	<button
		class="btn sm icon"
		aria-label={m.review.nextDifference}
		title="{m.review.nextDifference} (F)"
		data-step
		onclick={() => onstep(1)}
	>
		<Icon name="down" size={14} />
	</button>
{:else if compared}
	<span class="count">{none}</span>
{/if}

<style>
	.count {
		white-space: nowrap;
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		min-height: 1.5rem;
		margin-right: var(--space-1);
		color: var(--text-secondary);
	}
	.swatch {
		width: 0.75rem;
		height: 0.75rem;
		border-radius: 2px;
		background: var(--marker);
	}
	@media (forced-colors: active) {
		.swatch {
			forced-color-adjust: none;
			background: Highlight;
			outline: 1px solid CanvasText;
		}
	}
</style>
