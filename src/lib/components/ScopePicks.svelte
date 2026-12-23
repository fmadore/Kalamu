<script lang="ts">
	// Which documents a concordance or a check reads: a collection, a tag, the text of another
	// task, pages reviewed or not.
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { ReviewFilter } from '#lib/bindings/ReviewFilter.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { TextScope } from '#lib/bindings/TextScope.js';
	import { messages } from '#lib/i18n/index.js';
	import { TEXT_TASKS } from '#lib/profiles.js';

	let {
		scope = $bindable(),
		collections,
		tags,
		onchange
	}: {
		scope: TextScope;
		collections: CollectionView[];
		tags: TagView[];
		onchange: () => void;
	} = $props();
	const m = messages();
	const REVIEW: ReviewFilter[] = ['any', 'reviewed', 'not_reviewed'];
</script>

{#if collections.length > 0}
	<label>
		<span>{m.search.scope}</span>
		<select bind:value={scope.collection} {onchange}>
			<option value={null}>{m.search.wholeProject}</option>
			{#each collections as c (c.collection.id)}
				<option value={c.collection.id}>{c.collection.name}</option>
			{/each}
		</select>
	</label>
{/if}
{#if tags.length > 0}
	<label>
		<span>{m.search.tag}</span>
		<select bind:value={scope.tag} {onchange}>
			<option value={null}>{m.search.anyTag}</option>
			{#each tags as t (t.name)}<option value={t.name}>{t.name}</option>{/each}
		</select>
	</label>
{/if}
<label>
	<span>{m.concordance.text}</span>
	<select bind:value={scope.task} {onchange}>
		<option value={null}>{m.concordance.ownText}</option>
		{#each TEXT_TASKS as t (t)}<option value={t}>{m.task[t]}</option>{/each}
	</select>
</label>
<label>
	<span>{m.search.review}</span>
	<select bind:value={scope.review} {onchange}>
		{#each REVIEW as r (r)}<option value={r}>{m.search.reviewFilter[r]}</option>{/each}
	</select>
</label>

<style>
	label {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		max-width: 100%;
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	select {
		min-width: 0;
		max-width: 16rem;
	}
</style>
