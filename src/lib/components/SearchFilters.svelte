<script lang="ts">
	// A project's word search: the filters beside the words themselves, folded behind a button that
	// counts those in use and names each. The request is the search's own, changed in place; what
	// a change does (searching again, resetting) is the search's to say.
	import Icon from './Icon.svelte';
	import type { MatchMode } from '#lib/bindings/MatchMode.js';
	import type { ReviewFilter } from '#lib/bindings/ReviewFilter.js';
	import type { SearchRequest } from '#lib/bindings/SearchRequest.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { messages } from '#lib/i18n/index.js';
	import { activeFilters as inUse } from '#lib/projectSearch.js';

	let {
		request = $bindable(),
		tags,
		tasks,
		noCollections,
		onchange,
		onreset
	}: {
		request: SearchRequest;
		tags: TagView[];
		/** The tasks whose results may be searched, as the request stands. */
		tasks: Task[];
		/** The project has no collection to choose, so the scope is said here. */
		noCollections: boolean;
		onchange: () => void;
		onreset: () => void;
	} = $props();
	const m = messages();
	const REVIEW: ReviewFilter[] = ['any', 'reviewed', 'not_reviewed'];
	const MODES: MatchMode[] = ['phrase', 'all_words', 'near'];
	const FILTERS_ID = 'project-search-filters';
	let open = $state(false);
	let toggle = $state<HTMLButtonElement | null>(null);
	const activeFilters = $derived(inUse(request, m));

	/** The button that shows them takes the focus. */
	export function focus() {
		toggle?.focus({ preventScroll: true });
	}
</script>

<div class="controls-bar">
	<button
		bind:this={toggle}
		type="button"
		class="btn sm filters-toggle"
		aria-expanded={open}
		aria-controls={open ? FILTERS_ID : undefined}
		onclick={() => (open = !open)}
	>
		<Icon name={open ? 'expand' : 'chevron'} size={14} />
		<span>{m.search.filters}</span>
		{#if activeFilters.length > 0}
			<span class="filter-count num">({activeFilters.length})</span>
		{/if}
	</button>

	{#if activeFilters.length > 0}
		<ul class="active-filters" aria-label={m.search.activeFilters}>
			{#each activeFilters as item (item.key)}
				<li class="chip active-filter">{item.label}</li>
			{/each}
		</ul>
		<button type="button" class="btn ghost sm" onclick={onreset}>
			{m.search.resetFilters}
		</button>
	{:else if noCollections}
		<span class="scope-note muted">
			{m.search.scope}{m.common.colon}
			{m.search.wholeProject}
		</span>
	{/if}
</div>

{#if open}
	<div id={FILTERS_ID} class="filters-panel" role="group" aria-label={m.search.filters}>
		<div class="table-filters">
			<label class="pick">
				<span>{m.search.mode}</span>
				<select bind:value={request.mode} {onchange}>
					{#each MODES as mode (mode)}
						<option value={mode}>{m.search.modes[mode]}</option>
					{/each}
				</select>
			</label>
			{#if request.mode === 'near'}
				<label class="pick">
					<span>{m.search.near}</span>
					<input
						class="distance num"
						type="number"
						min="0"
						max="100"
						bind:value={request.near}
						onchange={() => {
							request.near = Math.min(Math.max(Math.round(request.near) || 0, 0), 100);
							onchange();
						}}
					/>
					<span>{m.search.nearWords}</span>
				</label>
			{/if}
			{#if tags.length > 0}
				<label class="pick">
					<span>{m.search.tag}</span>
					<select bind:value={request.tag} {onchange}>
						<option value={null}>{m.search.anyTag}</option>
						{#each tags as t (t.name)}
							<option value={t.name}>{t.name}</option>
						{/each}
					</select>
				</label>
			{/if}
			<label class="pick">
				<span>{m.search.task}</span>
				<select bind:value={request.task} {onchange}>
					<option value={null}>{m.search.anyTask}</option>
					{#each tasks as t (t)}
						<option value={t}>{m.task[t]}</option>
					{/each}
				</select>
			</label>
			<label class="pick">
				<span>{m.search.review}</span>
				<select bind:value={request.review} {onchange}>
					{#each REVIEW as r (r)}
						<option value={r}>{m.search.reviewFilter[r]}</option>
					{/each}
				</select>
			</label>
			<label class="pick">
				<span>{m.search.results}</span>
				<select bind:value={request.results} {onchange}>
					<option value="preferred">{m.search.resultChoice.preferred}</option>
					<option value="all">{m.search.resultChoice.all}</option>
				</select>
			</label>
		</div>
		<label class="check">
			<input type="checkbox" bind:checked={request.generated} {onchange} />
			<span>{m.search.generated}</span>
		</label>
	</div>
{/if}

<style>
	.controls-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		min-width: 0;
	}
	.filters-toggle {
		gap: var(--space-1);
	}
	.filters-toggle[aria-expanded='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
	}
	.filter-count {
		color: var(--text-muted);
	}
	.active-filters {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
		margin: 0;
		padding: 0;
		list-style: none;
		min-width: 0;
	}
	.active-filter {
		white-space: normal;
		overflow-wrap: anywhere;
		max-width: 100%;
	}
	.scope-note {
		font-size: var(--type-xs);
	}
	.filters-panel {
		display: grid;
		gap: var(--space-3);
		padding: var(--space-3) 0;
		border-top: 1px solid var(--line);
		border-bottom: 1px solid var(--line);
		min-width: 0;
	}
	.distance {
		width: 4.5rem;
	}
	.check {
		display: inline-flex;
		align-items: flex-start;
		gap: var(--space-2);
		font-size: var(--type-sm);
		color: var(--text-secondary);
		max-width: 44rem;
	}
	.check input {
		margin-top: 0.2rem;
		flex: none;
	}
	.pick {
		display: inline-flex;
		flex-wrap: wrap;
		min-width: 0;
		max-width: 100%;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.pick select {
		min-width: 0;
		max-width: 100%;
	}
</style>
