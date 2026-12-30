<script lang="ts">
	// The language data not downloaded yet, found by typing its name rather than scrolled
	// through: a search box over the list, each language with its size. Choosing one downloads
	// it. Its keys are the job's language picker's (`FindBox`): arrows move, Enter takes the first
	// found.
	import FindBox from './FindBox.svelte';
	import Icon from './Icon.svelte';
	import { messages } from '#lib/i18n/index.js';
	import { searchKey } from '#lib/languages.js';

	let {
		items,
		disabled = false,
		onpick
	}: {
		/** What can be downloaded, in the order shown. */
		items: { id: string; name: string; bytes: number }[];
		/** While another download runs. */
		disabled?: boolean;
		onpick: (id: string) => void;
	} = $props();

	const m = messages();

	let query = $state('');
	let open = $state(false);

	const found = $derived.by(() => {
		const q = searchKey(query.trim());
		return q === '' ? items : items.filter((i) => searchKey(i.name).includes(q));
	});

	function pick(id: string) {
		query = '';
		open = false;
		onpick(id);
	}

	/** Enter in the box downloads the first found, unless another download runs. */
	function takeFirst(): boolean {
		if (found.length === 0 || disabled) return false;
		pick(found[0].id);
		return true;
	}
</script>

<!-- The box sits at the foot of Settings: the list opened below it is scrolled into view. -->
<FindBox
	bind:query
	bind:open
	label={m.settings.findLanguageData}
	placeholder={m.settings.findLanguageData}
	width="26rem"
	clipX
	reveal
	onenter={takeFirst}
>
	{#if disabled}
		<p class="muted caption">{m.settings.oneDownload}</p>
	{/if}
	{#if found.length === 0}
		<p class="muted caption">{m.newJob.noLanguageFound}</p>
	{:else}
		<ul>
			{#each found as item (item.id)}
				<li>
					<button class="find-item" {disabled} onclick={() => pick(item.id)}>
						<span class="name">{item.name}</span>
						<span class="size num">{m.settings.size(item.bytes)}</span>
						<Icon name="download" size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</FindBox>

<style>
	.name {
		flex: 1;
		min-width: 0;
	}
	.size {
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
</style>
