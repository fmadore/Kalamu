<script lang="ts">
	// A name in a project's dictionary, in its row: the label, which opens its details, the
	// spellings gathered under it, the names it may be the same as and those it is kept apart from.
	import Icon from './Icon.svelte';
	import type { DictionaryRow } from '#lib/bindings/DictionaryRow.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		row,
		open,
		labelOf,
		ontoggle,
		onselect,
		onwithdraw
	}: {
		row: DictionaryRow;
		/** Whether its details are shown under the row. */
		open: boolean;
		/** The label of another row, by its key. */
		labelOf: (key: string) => string;
		ontoggle: () => void;
		/** Ticks this name with those it may be the same as. */
		onselect: () => void;
		/** Withdraws a decision to keep it apart from another. */
		onwithdraw: (other: string) => void;
	} = $props();
	const m = messages();
</script>

<button
	class="link label"
	aria-expanded={open}
	aria-label={m.dictionary.details(row.label)}
	onclick={ontoggle}
>
	{row.label}
</button>
{#if row.forms.length > 1 || (row.forms[0] && row.forms[0].form !== row.label)}
	<div class="forms">
		{#each row.forms as f (f.form)}
			<span class="chip">{f.form}</span>
		{/each}
	</div>
{/if}
{#if row.similar.length > 0}
	<p class="hint" title={m.dictionary.similarHint}>
		{m.dictionary.similar}
		{row.similar.map(labelOf).join(', ')} ·
		<button class="text-link" onclick={onselect}>{m.dictionary.selectSimilar}</button>
	</p>
{/if}
{#if row.apart.length > 0}
	<p class="hint">
		{m.dictionary.apart}
		{#each row.apart as other (other)}
			<span class="apart">
				{labelOf(other)}<button
					class="untie"
					aria-label={m.dictionary.withdraw(labelOf(other))}
					title={m.dictionary.withdraw(labelOf(other))}
					onclick={() => onwithdraw(other)}
				>
					<Icon name="close" size={11} />
				</button>
			</span>
		{/each}
	</p>
{/if}

<style>
	.label {
		font-weight: 500;
		color: var(--text-bright);
		text-align: start;
	}
	.forms {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		margin-top: var(--space-1);
	}
	.hint {
		margin: var(--space-1) 0 0;
	}
	.apart {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		margin-left: var(--space-1);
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
</style>
