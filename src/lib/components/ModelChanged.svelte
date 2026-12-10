<script lang="ts">
	// Above a job whose pages failed (#372): when a model it reads with, on a server of the
	// researcher's own, is no longer the one tried (its digest changed since its trial), that
	// may be why, and the trial is offered. Ollama's own failures are not diagnosed here.
	import { changedModels, namesOf, usedBy, type ChangedModel } from '#lib/changedModels.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/state.svelte.js';

	let { setups, failed }: { setups: Setup[]; failed: number } = $props();

	const s = messages().servers;
	let changed = $state<ChangedModel[]>([]);

	// Asked again when more pages fail, quietly: a server that does not answer says nothing.
	$effect(() => {
		const used = usedBy(setups);
		if (failed === 0) {
			changed = [];
			return;
		}
		let current = true;
		void changedModels(used).then((found) => {
			if (current) changed = found;
		});
		return () => {
			current = false;
		};
	});
</script>

{#if changed.length > 0}
	<p class="banner" role="status">
		{s.changedFailed(namesOf(changed), changed.length)}
		<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'servers' })}>
			{s.openServers}
		</button>
	</p>
{/if}

<style>
	/* As the job's other notices above its files. */
	.banner {
		margin: 0;
		padding: var(--space-3) var(--space-5);
		background: var(--warn-wash);
		border-bottom: 1px solid var(--warn-border);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
</style>
