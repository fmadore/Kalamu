<script lang="ts">
	// Why the model a form has chosen cannot run now, with the button that puts it right: the key
	// to add, the offline model to download. Nothing for a model that can. A review's request says
	// it in its own words (`AskStatus`), and a set-up's card beside each setting (`SetupCard`).
	import type { CannotRun } from '#lib/bindings/CannotRun.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';

	let {
		cannot,
		provider
	}: {
		/** As Rust said (`whyNot`). */
		cannot: CannotRun | null;
		/** The provider's name, whose key is asked for. */
		provider: string;
	} = $props();
	const m = messages();
</script>

{#if cannot}
	<p class="notice" role="status">
		{#if cannot === 'key_missing'}
			{m.newJob.noKey(provider)}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'keys' })}>
				{m.newJob.summary.openKeys}
			</button>
		{:else if cannot === 'not_downloaded'}
			{m.newJob.notDownloaded}
			<button class="btn sm" onclick={() => go({ name: 'settings', tab: 'offline' })}>
				{m.newJob.openSettings}
			</button>
		{:else}
			{m.newJob.cannotRunHere}
		{/if}
	</p>
{/if}
