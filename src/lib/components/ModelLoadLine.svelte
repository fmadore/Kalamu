<script lang="ts">
	// How a model runs on its server, as the server said once it was loaded (#375): one plain
	// sentence, a warning only where part of the model is out of the graphics memory, and the
	// context and the time it unloads beside it. After a trial in Settings › Ollama and other servers, and
	// on a running job's page.
	import type { ModelLoad } from '#lib/bindings/ModelLoad.js';
	import { messages } from '#lib/i18n/index.js';
	import { loadDetails, loadSentence } from '#lib/modelLoad.js';

	let { load }: { load: ModelLoad } = $props();

	const m = messages();
</script>

<div class={['load', { slowed: load.place === 'partly' }]} data-place={load.place}>
	<p>{loadSentence(m, load)}</p>
	{#if loadDetails(m, load).length > 0}
		<p class="muted">{loadDetails(m, load).join(' · ')}</p>
	{/if}
</div>

<style>
	.load {
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
		min-width: 0;
	}
	.load p {
		margin: 0;
		overflow-wrap: anywhere;
	}
	.load:not(.slowed) p:first-child {
		color: var(--text-secondary);
	}
	.slowed {
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		background: var(--warn-wash);
		border-radius: var(--radius-control);
	}
</style>
