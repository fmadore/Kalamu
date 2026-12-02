<script lang="ts">
	// One dictionary row's replacement, for a pseudonymised copy (#214): typed by the researcher,
	// or suggested by rule (the kind of name and the next free number, nothing sent), saved, or
	// taken away. A form no entry holds becomes an entry of its own to carry it.
	import type { DictionaryRow } from '#lib/bindings/DictionaryRow.js';
	import { itemOf } from '#lib/dictionary.js';
	import { messages } from '#lib/i18n/index.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		row,
		kind,
		act
	}: {
		projectId: string;
		row: DictionaryRow;
		/** What a suggestion starts with: Person, Place, or the field's name. */
		kind: string;
		act: (action: () => Promise<unknown>) => Promise<unknown>;
	} = $props();
	const m = messages();

	/** The replacement as typed, from the one kept until the researcher types. */
	let typed = $derived(row.replacement ?? '');
	const changed = $derived(typed.trim() !== '' && typed.trim() !== (row.replacement ?? ''));

	function save(event: SubmitEvent) {
		event.preventDefault();
		const text = typed;
		void act(() => api.dictionarySetReplacement(projectId, row.namespace, itemOf(row), text));
	}

	/** Fills the field only: nothing is kept until Save, so the dictionary is not read again
	 * (which would put back the replacement kept). A failure is said as the others are. */
	async function suggest() {
		try {
			typed = await api.dictionarySuggestReplacement(projectId, kind);
		} catch (e) {
			void act(() => Promise.reject(e));
		}
	}

	function remove() {
		void act(() => api.dictionarySetReplacement(projectId, row.namespace, itemOf(row), null));
	}
</script>

<h3>{m.pseudonyms.label}</h3>
<form class="replacement" onsubmit={save}>
	<input type="text" dir="auto" bind:value={typed} aria-label={m.pseudonyms.label} />
	<button class="btn ghost sm" type="button" title={m.pseudonyms.suggestHint} onclick={suggest}>
		{m.pseudonyms.suggest}
	</button>
	<button class="btn sm" type="submit" disabled={!changed}>{m.pseudonyms.save}</button>
	{#if row.replacement !== null}
		<button class="btn ghost sm" type="button" onclick={remove}>{m.pseudonyms.remove}</button>
	{/if}
</form>

<style>
	h3 {
		margin: var(--space-3) 0 var(--space-1);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.replacement {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
</style>
