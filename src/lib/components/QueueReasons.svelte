<script lang="ts">
	// The reasons *To check* lists a page for, each with how many carry it, ticked to be listed;
	// then the pages already reviewed, and the way back to the filter it opens with.
	import type { Signal } from '#lib/bindings/Signal.js';
	import { messages } from '#lib/i18n/index.js';
	import { REASONS, type QueueFilter } from '#lib/queue.js';

	let {
		filter = $bindable(),
		tally,
		onreset
	}: {
		filter: QueueFilter;
		/** How many items carry each reason, whatever is listed. */
		tally?: Partial<Record<Signal['kind'], number>>;
		/** Puts the filter back as it opens, offered when given. */
		onreset?: () => void;
	} = $props();
	const q = messages().queue;
	let root = $state<HTMLElement | null>(null);

	/** Takes the focus to the first reason. */
	export function focus() {
		root?.querySelector<HTMLElement>('input')?.focus();
	}

	function toggle(reason: Signal['kind']) {
		filter.reasons = filter.reasons.includes(reason)
			? filter.reasons.filter((r) => r !== reason)
			: [...filter.reasons, reason];
	}
</script>

<fieldset class="reasons" bind:this={root}>
	<legend class="sr-only">{q.show}</legend>
	<div class="toggles">
		{#each REASONS as r (r)}
			{const n = $derived(tally?.[r] ?? 0)}
			{const active = $derived(filter.reasons.includes(r))}
			<label
				class={[
					'toggle',
					{
						on: active && n > 0,
						zero: n === 0,
						danger: r === 'failed',
						warn: ['truncated', 'passages', 'references', 'stale'].includes(r),
						disagrees: r === 'disagrees'
					}
				]}
			>
				<input type="checkbox" checked={active} onchange={() => toggle(r)} />
				<span class="dot" aria-hidden="true"></span>
				<span>{q.reason[r]}</span>
				<span class="count num">{n}</span>
			</label>
		{/each}
		<label class="resolved">
			<input type="checkbox" bind:checked={filter.resolved} />
			<span>{q.showResolved}</span>
		</label>
		{#if onreset}
			<button type="button" class="btn ghost sm" onclick={onreset}>
				{q.resetFilters}
			</button>
		{/if}
	</div>
</fieldset>

<style>
	.reasons {
		margin: var(--space-1) 0 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	/* Two readings of a page that differ: the marker's yellow, as the review marks them. */
	.disagrees:not(.zero) .dot {
		width: 7px;
		height: 7px;
		border: 0;
		border-radius: 2px;
		background: var(--marker);
		box-shadow: inset 0 0 0 1px rgba(23, 22, 18, 0.22);
	}
	.disagrees.on {
		background: color-mix(in srgb, var(--marker) 28%, var(--surface-0));
		border-color: color-mix(in srgb, var(--marker) 70%, var(--line-strong));
	}
	:global([data-theme='dark']) .disagrees.on {
		background: color-mix(in srgb, var(--marker) 16%, var(--surface-0));
		border-color: color-mix(in srgb, var(--marker) 45%, var(--line-strong));
	}
	.disagrees.on .count {
		color: var(--text-bright);
	}
	.resolved {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		min-height: var(--control-sm);
		padding: 0 var(--space-1);
		color: var(--text-secondary);
		font-size: var(--type-xs);
		cursor: pointer;
	}
	@media (forced-colors: active) {
		.disagrees:not(.zero) .dot {
			forced-color-adjust: none;
			background: Highlight;
			border: 1px solid CanvasText;
		}
	}
</style>
