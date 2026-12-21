<script lang="ts">
	// Collections and tags for the documents selected in a project's table, grouped behind the
	// selection bar's Organise button so the bar stays compact. Choosing a collection or tag runs
	// the action and closes the dialog; closing without acting leaves the selection intact and
	// returns focus to Organise (`Dialog`).
	import Dialog from './Dialog.svelte';
	import TagInput from './TagInput.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		count,
		collections,
		collectionId,
		tags,
		chosenTags,
		busy,
		onaddtocollection,
		onremovefromcollection,
		onaddtag,
		onremovetag,
		onclose
	}: {
		count: number;
		collections: CollectionView[];
		collectionId?: string;
		tags: TagView[];
		chosenTags: string[];
		busy: boolean;
		onaddtocollection: (id: string) => Promise<void>;
		onremovefromcollection: () => Promise<void>;
		onaddtag: (name: string) => Promise<void>;
		onremovetag: (name: string) => Promise<void>;
		onclose: () => void;
	} = $props();

	const m = messages();
	const titleId = $props.id();

	let target = $state('');
	let untagging = $state('');
	const otherCollections = $derived(collections.filter((c) => c.collection.id !== collectionId));
	const knownTags = $derived(tags.map((t) => t.name));

	async function pickCollection() {
		const id = target;
		target = '';
		if (!id) return;
		onclose();
		await onaddtocollection(id);
	}

	async function removeFromCollection() {
		onclose();
		await onremovefromcollection();
	}

	async function addTag(name: string) {
		onclose();
		await onaddtag(name);
	}

	async function pickRemoveTag() {
		const name = untagging;
		untagging = '';
		if (!name) return;
		onclose();
		await onremovetag(name);
	}
</script>

<Dialog
	labelledby={titleId}
	size="narrow"
	onescape={() => {
		if (!busy) onclose();
	}}
>
	<h2 id={titleId}>{m.projects.organiseTitle(count)}</h2>

	{#if otherCollections.length > 0 || collectionId}
		<section class="group">
			<h3>{m.projects.collections}</h3>
			{#if otherCollections.length > 0}
				<select
					bind:value={target}
					disabled={busy}
					aria-label={m.projects.addTo}
					onchange={() => void pickCollection()}
				>
					<option value="">{m.projects.addTo}</option>
					{#each otherCollections as c (c.collection.id)}
						<option value={c.collection.id}>{c.collection.name}</option>
					{/each}
				</select>
			{/if}
			{#if collectionId}
				<div>
					<button
						type="button"
						class="btn sm"
						disabled={busy}
						onclick={() => void removeFromCollection()}
					>
						{m.projects.removeFromCollection}
					</button>
				</div>
			{/if}
		</section>
	{/if}

	<section class="group">
		<h3>{m.projects.document.tags}</h3>
		<div class="tag-row">
			<TagInput known={knownTags} onadd={addTag} />
		</div>
		{#if chosenTags.length > 0}
			<select
				bind:value={untagging}
				disabled={busy}
				aria-label={m.projects.removeTag}
				onchange={() => void pickRemoveTag()}
			>
				<option value="">{m.projects.removeTag}</option>
				{#each chosenTags as name (name)}
					<option value={name}>{name}</option>
				{/each}
			</select>
		{/if}
	</section>

	<div class="actions">
		<button type="button" class="btn ghost sm" disabled={busy} onclick={onclose}>
			{m.common.close}
		</button>
	</div>
</Dialog>

<style>
	h2 {
		margin: 0;
		font-size: var(--type-lg);
	}
	.group {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
	}
	.group h3 {
		margin: 0;
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-secondary);
	}
	.group select {
		min-height: var(--control-sm);
		font-size: var(--type-xs);
		width: 100%;
		min-width: 0;
	}
	.tag-row :global(.tag-input) {
		display: flex;
		flex-wrap: wrap;
		width: 100%;
		gap: var(--space-2);
	}
	.tag-row :global(.tag-input input) {
		flex: 1 1 10rem;
		min-width: 0;
		width: auto;
		min-height: var(--control-sm);
		font-size: var(--type-xs);
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--space-2);
	}
</style>
