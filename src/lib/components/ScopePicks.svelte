<script lang="ts">
	// Which documents are read as a whole: a collection, a tag; and for a concordance, a check or
	// reused passages, the dates of their descriptions, the text of another task, pages reviewed
	// or not.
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
		documentsOnly = false,
		onchange = () => {}
	}: {
		scope: TextScope;
		collections: CollectionView[];
		tags: TagView[];
		/** The collection and the tag alone. */
		documentsOnly?: boolean;
		onchange?: () => void;
	} = $props();
	const m = messages();
	const REVIEW: ReviewFilter[] = ['any', 'reviewed', 'not_reviewed'];

	function dated(which: 'from' | 'to', e: Event & { currentTarget: HTMLInputElement }) {
		const written = e.currentTarget.value.trim() || null;
		if (written === scope[which]) return;
		scope[which] = written;
		onchange();
	}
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
{#if !documentsOnly}
	<span class="dates">
		{#each ['from', 'to'] as const as which (which)}
			<label>
				<span>{m.concordance[which]}</span>
				<input
					type="text"
					value={scope[which] ?? ''}
					placeholder={m.concordance.anyDate}
					title={m.concordance.dateHint}
					onchange={(e) => dated(which, e)}
				/>
			</label>
		{/each}
	</span>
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
{/if}

<style>
	label {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		max-width: 100%;
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	.dates {
		display: inline-flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	input {
		width: 8.5rem;
		min-width: 0;
	}
	select {
		min-width: 0;
		max-width: 16rem;
	}
</style>
