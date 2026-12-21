<script lang="ts">
	// Localized search across all seven Settings tabs: typing filters controls and synonyms,
	// arrow keys move through matches while keeping focus in the box, and Enter or clicking
	// opens the tab and moves focus to the target control.
	import Icon from './Icon.svelte';
	import { messages } from '#lib/i18n/index.js';
	import { searchSettings, type SettingsSearchEntry } from '#lib/settingsSearch.js';

	let {
		entries,
		onselect
	}: {
		entries: readonly SettingsSearchEntry[];
		onselect: (entry: SettingsSearchEntry) => void;
	} = $props();

	const m = messages();
	const id = $props.id();
	const listId = `${id}-list`;

	let query = $state('');
	let open = $state(false);
	let activeIndex = $state(0);
	let input = $state<HTMLInputElement | null>(null);
	let list = $state<HTMLElement | null>(null);

	const hasQuery = $derived(query.trim().length > 0);
	const results = $derived(hasQuery ? searchSettings(entries, query) : []);
	const showPopup = $derived(open && hasQuery);
	const showListbox = $derived(showPopup && results.length > 0);
	const optionId = (index: number) => `${id}-opt-${index}`;
	const activeId = $derived(
		showListbox && results[activeIndex] ? optionId(activeIndex) : undefined
	);

	$effect(() => {
		if (activeIndex >= results.length) activeIndex = 0;
	});

	function reveal(index: number) {
		const el = document.getElementById(optionId(index));
		if (!list || !el) return;
		const top = el.offsetTop;
		const bottom = top + el.offsetHeight;
		if (top < list.scrollTop) list.scrollTop = top;
		else if (bottom > list.scrollTop + list.clientHeight) {
			list.scrollTop = bottom - list.clientHeight;
		}
	}

	function pick(entry: SettingsSearchEntry) {
		query = '';
		open = false;
		activeIndex = 0;
		onselect(entry);
	}

	function clear() {
		query = '';
		open = false;
		activeIndex = 0;
		input?.focus();
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			if (!hasQuery) return;
			e.preventDefault();
			if (!open) {
				open = true;
				activeIndex = 0;
			} else if (results.length > 0) {
				activeIndex = (activeIndex + 1) % results.length;
			}
			queueMicrotask(() => reveal(activeIndex));
		} else if (e.key === 'ArrowUp') {
			if (!hasQuery) return;
			e.preventDefault();
			if (!open) {
				open = true;
				activeIndex = Math.max(0, results.length - 1);
			} else if (results.length > 0) {
				activeIndex = (activeIndex - 1 + results.length) % results.length;
			}
			queueMicrotask(() => reveal(activeIndex));
		} else if (e.key === 'Enter') {
			if (!open || e.isComposing) return;
			const chosen = results[activeIndex] ?? results[0];
			if (!chosen) return;
			e.preventDefault();
			pick(chosen);
		} else if (e.key === 'Escape') {
			if (showPopup) {
				e.preventDefault();
				e.stopPropagation();
				open = false;
			} else if (query) {
				e.preventDefault();
				e.stopPropagation();
				query = '';
				activeIndex = 0;
			}
		}
	}

	function onFocusOut(e: FocusEvent) {
		const to = e.relatedTarget as Node | null;
		if (!to || !(e.currentTarget as HTMLElement).contains(to)) open = false;
	}
</script>

<div class="settings-search" onfocusout={onFocusOut}>
	<div class="box">
		<span class="icon-wrap" aria-hidden="true"><Icon name="search" size={16} /></span>
		<input
			bind:this={input}
			bind:value={query}
			type="search"
			role="combobox"
			data-find
			autocomplete="off"
			spellcheck="false"
			placeholder={m.settings.searchPlaceholder}
			aria-label={m.settings.searchLabel}
			aria-autocomplete="list"
			aria-expanded={showListbox}
			aria-controls={showListbox ? listId : undefined}
			aria-activedescendant={activeId}
			onfocus={() => {
				if (hasQuery) open = true;
			}}
			oninput={() => {
				open = true;
				activeIndex = 0;
			}}
			onkeydown={onKey}
		/>
		{#if query}
			<button
				type="button"
				class="clear"
				aria-label={m.settings.searchClear}
				title={m.settings.searchClear}
				onclick={clear}
			>
				<Icon name="close" size={14} />
			</button>
		{/if}
	</div>

	<p class="sr-only" role="status" aria-live="polite">
		{#if showPopup}
			{results.length === 0 ? m.settings.searchNoMatch : m.settings.searchCount(results.length)}
		{/if}
	</p>

	{#if showListbox}
		<div
			bind:this={list}
			id={listId}
			class="list"
			role="listbox"
			aria-label={m.settings.searchResults}
		>
			{#each results as entry, i (entry.id)}
				<button
					type="button"
					id={optionId(i)}
					class="option"
					class:active={i === activeIndex}
					role="option"
					tabindex="-1"
					aria-selected={i === activeIndex}
					onmouseenter={() => (activeIndex = i)}
					onmousedown={(e) => e.preventDefault()}
					onclick={() => pick(entry)}
				>
					<span class="option-title">{entry.title}</span>
					<span class="option-section">{entry.section}</span>
					{#if entry.description}
						<span class="option-desc">{entry.description}</span>
					{/if}
				</button>
			{/each}
		</div>
	{:else if showPopup}
		<div class="list">
			<p class="empty">{m.settings.searchNoMatch}</p>
		</div>
	{/if}
</div>

<style>
	.settings-search {
		position: relative;
		min-width: 0;
		width: 100%;
	}
	.box {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		min-height: var(--control-md);
		padding: 0 var(--space-2) 0 var(--space-3);
		border: 1px solid var(--control-line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		color: var(--text-muted);
		transition:
			border-color 120ms ease-out,
			box-shadow 120ms ease-out;
	}
	.box:hover {
		border-color: var(--control-line-hover);
	}
	.box:focus-within {
		border-color: var(--text-bright);
		box-shadow: 0 0 0 3px var(--wash);
	}
	.icon-wrap {
		display: grid;
		flex: none;
	}
	.box input {
		flex: 1;
		min-width: 0;
		border: 0;
		padding: var(--space-1) 0;
		background: none;
		color: var(--text-bright);
		font-size: var(--type-sm);
		outline: none;
		box-shadow: none;
	}
	.box input::-webkit-search-cancel-button {
		-webkit-appearance: none;
		appearance: none;
	}
	.clear {
		display: grid;
		place-items: center;
		flex: none;
		width: 1.5rem;
		height: 1.5rem;
		padding: 0;
		border: 0;
		border-radius: var(--radius-tag);
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
	}
	.clear:hover {
		background: var(--wash);
		color: var(--text-bright);
	}
	.list {
		position: absolute;
		z-index: 10;
		top: calc(100% + var(--space-1));
		left: 0;
		right: 0;
		max-height: min(20rem, 58vh);
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: var(--space-1);
		background: var(--surface-2);
		border-radius: var(--radius-overlay);
		box-shadow: var(--shadow-pop);
	}
	.option {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: baseline;
		column-gap: var(--space-3);
		row-gap: 0.125rem;
		width: 100%;
		padding: var(--space-2) var(--space-3);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--text-body);
		font: inherit;
		font-size: var(--type-sm);
		text-align: start;
		cursor: pointer;
	}
	.option:hover,
	.option.active {
		background: var(--wash);
	}
	.option.active {
		box-shadow: inset 0 0 0 1.5px var(--text-bright);
	}
	.option-title {
		min-width: 0;
		overflow-wrap: anywhere;
		font-weight: 500;
		color: var(--text-bright);
	}
	.option-section {
		flex: none;
		font-size: var(--type-xs);
		color: var(--text-muted);
		white-space: nowrap;
	}
	.option-desc {
		grid-column: 1 / -1;
		min-width: 0;
		overflow-wrap: anywhere;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.empty {
		margin: 0;
		padding: var(--space-2) var(--space-3);
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	@media (forced-colors: active) {
		.list {
			border: 1px solid;
		}
		.option.active {
			outline: 2px solid Highlight;
			outline-offset: -2px;
		}
	}
</style>
