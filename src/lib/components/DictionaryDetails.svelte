<script lang="ts">
	// One dictionary row opened: its label to rename, the forms it gathers (each can be taken
	// out again) and the results that listed them, each opening its review; with Pseudonyms on,
	// its replacement (#214).
	import Icon from './Icon.svelte';
	import PseudonymField from './PseudonymField.svelte';
	import TranslationField from './TranslationField.svelte';
	import type { DictionaryRow } from '#lib/bindings/DictionaryRow.js';
	import type { Evidence } from '#lib/bindings/Evidence.js';
	import { messages } from '#lib/i18n/index.js';
	import { shownLabel } from '#lib/importedWords.js';
	import { go } from '#lib/nav.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		row,
		evidence,
		act,
		pseudonymKind = null,
		language = $bindable()
	}: {
		projectId: string;
		row: DictionaryRow;
		evidence: Evidence[];
		act: (action: () => Promise<unknown>) => Promise<unknown>;
		/** With Pseudonyms on, the kind a suggested replacement starts with; none hides it. */
		pseudonymKind?: string | null;
		/** The language a translation was last given in, kept from row to row. */
		language: string;
	} = $props();
	const m = messages();

	let renaming = $state<string | null>(null);

	function rename(event: SubmitEvent) {
		event.preventDefault();
		if (!row.entry || renaming === null) return;
		const entry = row.entry;
		const label = renaming;
		renaming = null;
		void act(() => api.dictionaryRelabel(projectId, entry, label));
	}
</script>

{#if row.entry}
	{#if renaming !== null}
		<form class="rename" onsubmit={rename}>
			<input type="text" dir="auto" bind:value={renaming} aria-label={m.dictionary.label} />
			<button class="btn sm" type="submit" disabled={!renaming.trim()}>{m.dictionary.save}</button>
			<button class="btn ghost sm" type="button" onclick={() => (renaming = null)}>
				{m.dictionary.cancel}
			</button>
		</form>
	{:else}
		<button class="btn ghost sm" onclick={() => (renaming = row.label)}>
			<Icon name="edit" size={14} />{m.dictionary.rename}
		</button>
	{/if}
{/if}
{#if pseudonymKind !== null}
	<PseudonymField {projectId} {row} kind={pseudonymKind} {act} />
{/if}
<h3>{m.dictionary.forms}</h3>
<ul>
	{#each row.forms as f (f.form)}
		<li>
			<span>{f.form}</span>
			<span class="muted num">{m.dictionary.formDocuments(f.documents)}</span>
			{#if row.entry && row.forms.length > 1}
				<button
					class="untie"
					aria-label={m.dictionary.takeOut(f.form)}
					title={m.dictionary.takeOut(f.form)}
					onclick={() => act(() => api.dictionarySplit(projectId, row.entry ?? '', [f.form]))}
				>
					<Icon name="unlink" size={13} />
				</button>
			{/if}
		</li>
	{/each}
</ul>
<TranslationField {projectId} {row} {act} bind:language />
<h3>{m.dictionary.evidence}</h3>
{#if evidence.length === 0}
	<p class="muted">{m.dictionary.noEvidence}</p>
{:else}
	<ul>
		{#each evidence as e (`${e.job_id}/${e.source_id}/${e.setup_label}`)}
			<li>
				<button
					class="text-link"
					title={m.dictionary.openReview}
					onclick={() => go({ name: 'review', jobId: e.job_id, sourceId: e.source_id })}
				>
					{e.document}
				</button>
				<span class="muted">{e.job_name} · {shownLabel(e.setup_label, m)}</span>
				{#each e.forms as form (form)}
					{const yours = $derived(e.by_hand.includes(form))}
					<span class={['chip', { yours }]} title={yours ? m.dictionary.byHand : undefined}>
						{form}{#if yours}<span class="sr-only">({m.dictionary.byHand})</span>{/if}
					</span>
				{/each}
			</li>
		{/each}
	</ul>
{/if}

<style>
	h3 {
		margin: var(--space-3) 0 var(--space-1);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.rename {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-1);
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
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
	/* A spelling the researcher wrote, not the model: underlined in their blue. */
	.chip.yours {
		text-decoration: underline;
		text-decoration-color: var(--hand);
		text-decoration-thickness: 2px;
		text-underline-offset: 0.25em;
	}
</style>
