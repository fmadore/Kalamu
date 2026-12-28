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

<fieldset class="reasons-filter" bind:this={root}>
	<legend class="sr-only">{q.show}</legend>
	<div class="reason-controls">
		{#each REASONS as r (r)}
			{const n = $derived(tally?.[r] ?? 0)}
			{const active = $derived(filter.reasons.includes(r))}
			<label
				class={[
					'reason-toggle',
					{
						active,
						'has-items': n > 0,
						zero: n === 0,
						failed: r === 'failed',
						truncated: r === 'truncated' || r === 'passages',
						stale: r === 'stale',
						disagrees: r === 'disagrees',
						'not-read': r === 'not_read',
						'not-reviewed': r === 'not_reviewed'
					}
				]}
			>
				<input type="checkbox" checked={active} onchange={() => toggle(r)} />
				<span class="swatch" aria-hidden="true"></span>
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
	.reasons-filter {
		margin: var(--space-1) 0 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	.reason-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
	}
	.reason-toggle {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		min-height: var(--control-sm);
		padding: 0 var(--space-2);
		border: 1px solid var(--line);
		border-radius: var(--radius-tag);
		background: var(--surface-0);
		color: var(--text-secondary);
		font-size: var(--type-xs);
		font-weight: 500;
		cursor: pointer;
		transition:
			background-color 120ms ease-out,
			border-color 120ms ease-out;
	}
	.reason-toggle:hover {
		border-color: var(--line-hover);
		color: var(--text-bright);
	}
	.reason-toggle input {
		margin: 0;
		flex: none;
	}
	.reason-toggle.zero {
		border-color: transparent;
		background: transparent;
		color: var(--text-muted);
		font-weight: 400;
	}
	.reason-toggle.zero:hover {
		border-color: var(--line);
		color: var(--text-secondary);
	}
	.reason-toggle .count {
		color: var(--text-muted);
	}
	.reason-toggle.active.has-items.failed {
		background: var(--danger-wash);
		border-color: var(--danger-border);
		color: var(--danger-text);
	}
	.reason-toggle.active.has-items.failed .count {
		color: var(--danger-text);
	}
	.reason-toggle.active.has-items.truncated,
	.reason-toggle.active.has-items.stale {
		background: var(--warn-wash);
		border-color: var(--warn-border);
		color: var(--warn-text);
	}
	.reason-toggle.active.has-items.truncated .count,
	.reason-toggle.active.has-items.stale .count {
		color: var(--warn-text);
	}
	.reason-toggle.active.has-items.disagrees {
		background: color-mix(in srgb, var(--marker) 28%, var(--surface-0));
		border-color: color-mix(in srgb, var(--marker) 70%, var(--line-strong));
		color: var(--text-bright);
	}
	:global([data-theme='dark']) .reason-toggle.active.has-items.disagrees {
		background: color-mix(in srgb, var(--marker) 16%, var(--surface-0));
		border-color: color-mix(in srgb, var(--marker) 45%, var(--line-strong));
	}
	.reason-toggle.active.has-items.disagrees .count {
		color: var(--text-bright);
	}
	.reason-toggle.active.has-items.not-read,
	.reason-toggle.active.has-items.not-reviewed {
		background: var(--chrome);
		border-color: var(--line-strong);
		color: var(--text-bright);
	}
	:global([data-theme='dark']) .reason-toggle.active.has-items.not-read,
	:global([data-theme='dark']) .reason-toggle.active.has-items.not-reviewed {
		background: var(--surface-2);
	}
	.reason-toggle.active.has-items.not-read .count,
	.reason-toggle.active.has-items.not-reviewed .count {
		color: var(--text-secondary);
	}
	.swatch {
		width: 6px;
		height: 6px;
		border-radius: 3px;
		flex: none;
	}
	.failed .swatch {
		background: var(--danger);
	}
	.truncated .swatch,
	.stale .swatch {
		background: var(--warn);
	}
	.disagrees .swatch {
		width: 7px;
		height: 7px;
		border-radius: 2px;
		background: var(--marker);
		box-shadow: inset 0 0 0 1px rgba(23, 22, 18, 0.22);
	}
	.not-read .swatch,
	.not-reviewed .swatch {
		background: transparent;
		border: 1.5px solid var(--text-muted);
	}
	.reason-toggle.zero .swatch {
		background: transparent;
		border: 1px solid var(--line-hover);
		box-shadow: none;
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
		.reason-toggle {
			border-color: ButtonBorder;
		}
		.reason-toggle.active.has-items {
			border-color: Highlight;
		}
		.swatch {
			forced-color-adjust: none;
			background: CanvasText;
		}
		.disagrees .swatch {
			background: Highlight;
			border: 1px solid CanvasText;
		}
		.not-read .swatch,
		.not-reviewed .swatch,
		.reason-toggle.zero .swatch {
			background: transparent;
			border-color: CanvasText;
		}
	}
</style>
