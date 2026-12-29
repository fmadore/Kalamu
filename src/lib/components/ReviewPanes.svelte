<script lang="ts">
	// Keep every pane mounted. In a single-pane view they occupy the same grid cell, so
	// switching never recreates a player, redraws a zero-width scan or discards a draft.
	import { tick, untrack, type Snippet } from 'svelte';
	import { messages } from '#lib/i18n/index.js';

	let {
		width = $bindable(0),
		columns,
		label,
		comparing,
		showResult,
		foundIn = null,
		searching,
		children
	}: {
		width: number;
		columns: string;
		label: string;
		comparing: boolean;
		showResult: boolean;
		/** What the result was just asked to show for a line of the source, another each time. */
		foundIn?: object | null;
		searching: boolean;
		children: Snippet;
	} = $props();

	const m = messages().review;
	type View = 'split' | 'source' | 'text' | 'third';
	let chosen = $state<View | null>(null);
	let controls = $state<HTMLElement | null>(null);
	const compact = $derived(width > 0 && width <= 960);
	const current = $derived(compact ? (chosen ?? (width < 780 ? 'text' : 'split')) : 'split');
	const stacked = $derived(current === 'split' && compact && (width < 780 || comparing));
	const options = $derived<{ id: View; name: string }[]>([
		{ id: 'split', name: m.split },
		{ id: 'source', name: m.source },
		{ id: 'text', name: label === m.readingText ? m.textPane : label },
		...(comparing ? [{ id: 'third' as const, name: m.compareWith }] : [])
	]);

	// Moving controls changes the work area's height. Wait for the next frame before
	// changing layout so a ResizeObserver notification never resizes its own target.
	function measure(node: HTMLElement) {
		width = node.clientWidth;
		let frame = 0;
		const observer = new ResizeObserver(() => {
			cancelAnimationFrame(frame);
			frame = requestAnimationFrame(() => (width = node.clientWidth));
		});
		observer.observe(node);
		return () => {
			cancelAnimationFrame(frame);
			observer.disconnect();
		};
	}

	async function select(view: View) {
		chosen = view;
		await tick();
		// At high interface zoom the header and the work area cannot both fit.
		controls?.scrollIntoView({ block: 'start' });
	}

	// Reveal a newly opened editor, search or comparison. The researcher can then look
	// back at the source without closing it. No change of view starts a workflow step.
	$effect.pre(() => {
		if ((showResult || searching) && untrack(() => current !== 'split' || stacked)) chosen = 'text';
	});
	// A line chosen where only the source shows: its words are in the result.
	$effect.pre(() => {
		if (foundIn && untrack(() => current === 'source')) chosen = 'text';
	});
	$effect.pre(() => {
		if (comparing && untrack(() => compact)) chosen = 'third';
		else if (!comparing && untrack(() => chosen) === 'third') chosen = 'text';
	});
</script>

{#if compact}
	<div class="views" role="group" aria-label={m.panes} bind:this={controls}>
		{#each options as option (option.id)}
			<button
				class="btn sm ghost"
				aria-pressed={current === option.id}
				onclick={() => select(option.id)}
			>
				{option.name}
			</button>
		{/each}
	</div>
{/if}

<div
	class={['work', { stacked, comparing }]}
	data-view={current}
	style:--columns={columns}
	{@attach measure}
>
	{@render children()}
</div>

<style>
	.views {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-3);
		border-bottom: 1px solid var(--line);
		background: var(--surface-1);
	}
	.views button[aria-pressed='true'] {
		background: var(--surface-2);
		border-color: var(--control-line-hover);
		color: var(--text-bright);
		font-weight: 600;
	}
	.work {
		flex: 1 1 0;
		min-height: 12rem;
		display: grid;
		grid-template-columns: var(--columns);
		position: relative;
	}
	.work:not([data-view='split']) {
		grid-template-columns: minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
		min-height: 17rem;
	}
	.work:not([data-view='split']) > :global(.pane) {
		grid-area: 1 / 1;
	}
	[data-view='text'] > :global(.pane:not(.text)),
	[data-view='source'] > :global(.pane:not(.source)),
	[data-view='third'] > :global(.pane:not(.third)) {
		visibility: hidden;
	}
	.work:not([data-view='split']) > :global(.splitter),
	.stacked > :global(.splitter) {
		display: none;
	}
	/* Keep at least 10rem for the scan and docked zoom bar, even at 150% (#388).
	   The panes scroll together if necessary, with the layout controls above them. */
	.stacked {
		--source-least: min(16rem, 26vh);
		--scan-least: 10rem;
		grid-template-columns: minmax(0, 1fr);
		grid-template-rows: minmax(auto, 36vh) minmax(16rem, 1fr);
		min-height: 16rem;
		overflow-y: auto;
	}
	.stacked.comparing {
		--source-least: min(14rem, 22vh);
		grid-template-rows: minmax(auto, 34vh) minmax(16rem, 1fr) minmax(12rem, 1fr);
	}
	.stacked > :global(.source) {
		border-right: 0;
		border-bottom: 1px solid var(--line);
	}
	.stacked > :global(.third) {
		border-left: 0;
		border-top: 1px solid var(--line);
	}
</style>
