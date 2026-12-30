<script lang="ts">
	// A document of the project found by the words of its title, its file or its tags: a box, and
	// the first of those that hold them, by title, in the list that opens under it.
	import FindBox from './FindBox.svelte';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import { messages } from '#lib/i18n/index.js';
	import { hasText, shownDocuments, sortDocuments } from '#lib/projects.js';

	let {
		documents,
		label,
		placeholder,
		onpick
	}: {
		documents: DocumentRow[];
		/** The box's accessible name. */
		label: string;
		placeholder: string;
		onpick: (id: string) => void;
	} = $props();
	const m = messages();
	const t = m.reuse;
	/** The most listed: a project can hold thousands, and a few letters find the others. */
	const LISTED = 50;

	let query = $state('');
	let open = $state(false);
	let box = $state<FindBox>();
	const sorted = $derived(sortDocuments(documents, 'title'));
	const found = $derived(open ? shownDocuments(sorted, undefined, query) : []);

	/** Puts the focus in the box. */
	export function focus() {
		box?.focus();
	}

	function pick(row: DocumentRow) {
		query = '';
		open = false;
		onpick(row.document.id);
	}

	function takeFirst(): boolean {
		const first = query.trim() ? found[0] : undefined;
		if (first) pick(first);
		return first !== undefined;
	}
</script>

<FindBox
	bind:this={box}
	bind:query
	bind:open
	{label}
	{placeholder}
	width="34rem"
	clipX
	onenter={takeFirst}
>
	{#if found.length === 0}
		<p class="muted caption">{t.noDocument}</p>
	{:else}
		<ul>
			{#each found.slice(0, LISTED) as row (row.document.id)}
				<li>
					<button type="button" class="find-item" onclick={() => pick(row)}>
						<span class="title" dir="auto">{row.document.title}</span>
						{#if !hasText(row)}<span class="muted caption">{t.noText}</span>{/if}
					</button>
				</li>
			{/each}
		</ul>
		{#if found.length > LISTED}
			<p class="muted caption num">
				{t.first(LISTED, found.length.toLocaleString(m.locale.tag))}
			</p>
		{/if}
	{/if}
</FindBox>

<style>
	/* A title on several lines keeps what is said of it on its first. */
	.find-item {
		align-items: baseline;
		gap: var(--space-3);
	}
	.title {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>
