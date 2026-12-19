<script lang="ts">
	// Larger curated offline language models, grouped by recommended computer memory (16 GB,
	// 32 GB, 64 GB), following LanguageDataPicker's FindBox pattern so Settings stays uncluttered
	// while researchers with 16–64+ GB machines can download stronger models in one click.
	import FindBox from './FindBox.svelte';
	import Icon from './Icon.svelte';
	import UsabilityBadge from './UsabilityBadge.svelte';
	import type { ModelUsability } from '#lib/bindings/ModelUsability.js';
	import { messages } from '#lib/i18n/index.js';
	import { searchKey } from '#lib/languages.js';

	export interface LanguageModelItem {
		id: string;
		name: string;
		summary: string;
		bytes: number;
		recommendedMemoryGb: number;
		usability?: ModelUsability;
	}

	let {
		items,
		disabled = false,
		onpick
	}: {
		items: LanguageModelItem[];
		disabled?: boolean;
		onpick: (id: string) => void;
	} = $props();

	const m = messages();

	let query = $state('');
	let open = $state(false);

	const found = $derived.by(() => {
		const q = searchKey(query.trim());
		return q === ''
			? items
			: items.filter(
					(i) =>
						searchKey(i.name).includes(q) ||
						searchKey(i.summary).includes(q) ||
						String(i.recommendedMemoryGb).includes(q)
				);
	});

	/** Filtered models grouped by recommended RAM tier, ascending (16 GB, 32 GB, 64 GB). */
	const groups = $derived.by(() => {
		const map = new Map<number, LanguageModelItem[]>();
		for (const item of found) {
			const list = map.get(item.recommendedMemoryGb) ?? [];
			list.push(item);
			map.set(item.recommendedMemoryGb, list);
		}
		return [...map.entries()].sort((a, b) => a[0] - b[0]);
	});

	function pick(id: string) {
		query = '';
		open = false;
		onpick(id);
	}

	function takeFirst(): boolean {
		if (found.length === 0 || disabled) return false;
		pick(found[0].id);
		return true;
	}
</script>

<FindBox
	bind:query
	bind:open
	label={m.settings.findLanguageModel}
	placeholder={m.settings.findLanguageModel}
	items="button"
	width="34rem"
	clipX
	reveal
	onenter={takeFirst}
>
	{#if disabled}
		<p class="muted note">{m.settings.oneDownload}</p>
	{/if}
	{#if found.length === 0}
		<p class="muted note">{m.settings.noLanguageModelFound}</p>
	{:else}
		{#each groups as [ramGb, tierItems] (ramGb)}
			<div class="tier">
				<div class="tier-head">{m.settings.memoryTier(ramGb)}</div>
				<ul>
					{#each tierItems as item (item.id)}
						<li>
							<button {disabled} onclick={() => pick(item.id)}>
								<span class="main">
									<span class="top">
										<span class="name">{item.name}</span>
										{#if item.usability}
											<UsabilityBadge usability={item.usability} />
										{/if}
									</span>
									{#if item.summary}
										<span class="summary">{item.summary}</span>
									{/if}
								</span>
								<span class="size num">{m.settings.size(item.bytes)}</span>
								<Icon name="download" size={14} />
							</button>
						</li>
					{/each}
				</ul>
			</div>
		{/each}
	{/if}
</FindBox>

<style>
	.tier + .tier {
		border-top: 1px solid var(--line);
	}
	.tier-head {
		padding: var(--space-2) var(--space-3) var(--space-1);
		font-size: var(--type-xs);
		font-weight: 600;
		color: var(--text-muted);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}
	button {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		width: 100%;
		padding: var(--space-2) var(--space-3);
		border: 0;
		background: none;
		cursor: pointer;
		color: var(--text-body);
		font-size: var(--type-sm);
		text-align: left;
	}
	button:hover:not(:disabled) {
		background: var(--wash);
		color: var(--text-bright);
	}
	button:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: calc(-1 * var(--focus-width));
		color: var(--text-bright);
	}
	button:disabled {
		color: var(--text-muted);
		cursor: default;
	}
	.main {
		flex: 1;
		min-width: 0;
		display: grid;
		gap: 0.15rem;
	}
	.top {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		flex-wrap: wrap;
	}
	.name {
		font-weight: 500;
	}
	.summary {
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.size {
		color: var(--text-muted);
		font-size: var(--type-xs);
		white-space: nowrap;
	}
	.note {
		margin: var(--space-2) var(--space-3);
		font-size: var(--type-xs);
	}
</style>
