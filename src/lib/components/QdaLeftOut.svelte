<script lang="ts">
	// What a REFI-QDA project could not hold, under the button that made it: each document with
	// why, kept in view until the next export rather than gone with the toast.
	import type { QdaExported } from '#lib/bindings/QdaExported.js';
	import { messages } from '#lib/i18n/index.js';
	import { leftOutLines } from '#lib/qda.js';

	let { exported }: { exported: QdaExported | null } = $props();
	const m = messages();
	const lines = $derived(leftOutLines(exported?.left_out ?? [], m));
</script>

<div class="left-out" role="status">
	{#if exported && lines.length > 0}
		<p>
			{exported.written ? m.qda.savedWithout(exported.left_out.length) : m.qda.nothingSaved}
		</p>
		<ul>
			{#each lines as line (line)}<li>{line}</li>{/each}
		</ul>
	{/if}
</div>

<style>
	.left-out {
		font-size: var(--type-sm);
	}
	.left-out:empty {
		display: none;
	}
	p,
	ul {
		margin: 0;
	}
	ul {
		padding-inline-start: var(--space-4);
	}
</style>
