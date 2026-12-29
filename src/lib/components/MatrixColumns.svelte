<script lang="ts">
	// The columns of a comparison table, each shown or not, with how many documents have an
	// answer in it: under its analysis where several stand side by side. One that is hidden is
	// left out of the files too, and can still be asked of.
	import type { Comparing } from '#lib/comparing.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Compared } from '#lib/matrix.js';

	let { id, c, compared }: { id: string; c: Comparing; compared: Compared[] } = $props();
	const t = messages().matrix;
	const hidden = $derived(compared.some((of) => of.columns.some((x) => !x.column.shown)));
</script>

<div {id} class="panel" role="group" aria-label={t.columnsLegend}>
	{#each compared as of (of.analysis.id)}
		<div role="group" aria-label={of.name}>
			{#if compared.length > 1}<p class="label" dir="auto">{of.name}</p>{/if}
			<div class="columns">
				{#each of.columns as { column, field } (column.id)}
					<label>
						<input
							type="checkbox"
							checked={column.shown}
							onchange={() => c.toggleColumn(column.id)}
						/>
						<span>
							<span dir="auto">{field.label}</span>
							<small>{t.answeredBy(column.answered)}</small>
						</span>
					</label>
				{/each}
			</div>
		</div>
	{/each}
	{#if hidden}
		<div>
			<button type="button" class="link" onclick={() => c.choose({ hidden: [] })}>
				{t.everyColumn}
			</button>
		</div>
	{/if}
</div>

<style>
	.panel {
		display: grid;
		gap: var(--space-3);
		padding: var(--space-3) 0;
		border-top: 1px solid var(--line);
		border-bottom: 1px solid var(--line);
		min-width: 0;
	}
	.label {
		margin: 0 0 var(--space-1);
	}
	.columns {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(14rem, 100%), 1fr));
		gap: var(--space-2) var(--space-4);
	}
	label {
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		min-width: 0;
		font-size: var(--type-sm);
		color: var(--text-body);
		cursor: pointer;
	}
	label input {
		margin-top: 0.2rem;
		flex: none;
	}
	small {
		display: block;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
</style>
