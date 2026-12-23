<script lang="ts">
	// One dictionary row's translations (#167): the one wanted in each language, for a
	// translation's glossary. A form no entry holds becomes an entry of its own to carry one.
	import type { DictionaryRow } from '#lib/bindings/DictionaryRow.js';
	import { itemOf } from '#lib/dictionary.js';
	import { messages, readerOrder } from '#lib/i18n/index.js';
	import { languageLabel } from '#lib/languages.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import Icon from './Icon.svelte';

	let {
		projectId,
		row,
		act,
		language = $bindable()
	}: {
		projectId: string;
		row: DictionaryRow;
		act: (action: () => Promise<unknown>) => Promise<unknown>;
		/** The language last chosen, kept from row to row. */
		language: string;
	} = $props();
	const m = messages();

	const nameOf = (code: string) => (app.catalog ? languageLabel(app.catalog, code) : code);
	const languages = $derived(
		(app.catalog?.languages ?? [])
			.map((l) => ({ code: l.code, name: nameOf(l.code) }))
			.sort((a, b) => readerOrder().compare(a.name, b.name))
	);
	const kept = $derived(
		Object.entries(row.translations ?? {}).filter((t): t is [string, string] => !!t[1])
	);
	/** The translation as typed, from the one kept in the language chosen until then. */
	let typed = $derived(row.translations?.[language] ?? '');
	const changed = $derived(
		!!language && !!typed.trim() && typed.trim() !== (row.translations?.[language] ?? '')
	);

	const set = (code: string, text: string | null) =>
		void act(() => api.dictionarySetTranslation(projectId, row.namespace, itemOf(row), code, text));

	function save(event: SubmitEvent) {
		event.preventDefault();
		set(language, typed);
	}
</script>

<h3>{m.dictionary.translations.title}</h3>
{#if kept.length > 0}
	<ul>
		{#each kept as [code, text] (code)}
			<li>
				<span class="muted">{nameOf(code)}</span>
				<span dir="auto" lang={code}>{text}</span>
				<button
					class="untie"
					type="button"
					aria-label={m.dictionary.translations.remove(nameOf(code))}
					title={m.dictionary.translations.remove(nameOf(code))}
					onclick={() => set(code, null)}
				>
					<Icon name="close" size={13} />
				</button>
			</li>
		{/each}
	</ul>
{/if}
<form onsubmit={save}>
	<select bind:value={language} aria-label={m.dictionary.translations.language}>
		<option value="">{m.dictionary.translations.language}</option>
		{#each languages as l (l.code)}<option value={l.code}>{l.name}</option>{/each}
	</select>
	<input
		type="text"
		dir="auto"
		bind:value={typed}
		disabled={!language}
		aria-label={m.dictionary.translations.field}
	/>
	<button
		class="btn sm"
		type="submit"
		disabled={!changed}
		aria-label={m.dictionary.translations.save}
	>
		{m.dictionary.save}
	</button>
</form>
<p class="hint">{m.dictionary.translations.hint}</p>

<style>
	h3 {
		margin: var(--space-3) 0 var(--space-1);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	ul {
		list-style: none;
		margin: 0 0 var(--space-2);
		padding: 0;
		display: grid;
		gap: var(--space-1);
	}
	li,
	form {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	select {
		max-width: 14rem;
	}
	.untie {
		display: inline-flex;
		padding: 0 2px;
		border: 0;
		background: none;
		color: var(--text-muted);
		cursor: pointer;
	}
	.untie:hover {
		color: var(--text-bright);
	}
	.hint {
		margin: var(--space-1) 0 0;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
</style>
