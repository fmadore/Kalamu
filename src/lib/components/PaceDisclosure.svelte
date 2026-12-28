<script lang="ts">
	// New job's pace, folded to a line that says it and what economy mode would save, and open
	// whenever economy mode is on, chosen here or by a pipeline.
	import PaceStep from './PaceStep.svelte';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { Pace } from '#lib/bindings/Pace.js';
	import { messages } from '#lib/i18n/index.js';
	import type { JobCost } from '#lib/newJobCost.svelte.js';

	let {
		pace = $bindable(),
		cost,
		catalog
	}: { pace: Pace; cost: JobCost; catalog: Catalog } = $props();
	const m = messages();

	let open = $state(false);
	$effect(() => {
		if (pace === 'economy') open = true;
	});
</script>

<details class="pace-disclosure" bind:open>
	<summary>
		<span>{m.newJob.batchDisclosure}</span>
		<span class="disclosure-meta">{cost.paceSummary}</span>
	</summary>
	<div class="pace-body">
		<PaceStep bind:pace estimates={cost.rows} {catalog} totalFor={cost.totalFor} />
	</div>
</details>

<style>
	.pace-disclosure {
		margin-left: 2.75rem;
		min-width: 0;
		max-width: calc(100% - 2.75rem);
	}
	.pace-disclosure summary {
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-2);
		min-height: var(--control-sm);
		font-weight: 500;
	}
	.disclosure-meta {
		font-size: var(--type-xs);
		font-weight: 400;
		color: var(--text-muted);
	}
	.pace-body {
		margin-top: var(--space-3);
	}
	.pace-body :global(.step) {
		padding-left: 0;
	}
	.pace-body :global(.step::before) {
		content: none;
		counter-increment: none;
	}
</style>
