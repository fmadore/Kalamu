<script lang="ts">
	// What is looked for in a comparison table: words, an answer the documents gave or lack, what
	// is said of their readings, each with how many it is said of whatever is looked for; which
	// columns are shown; then how many documents are left, and what they were asked for, each
	// taken back from its button.
	import Icon from './Icon.svelte';
	import MatrixColumns from './MatrixColumns.svelte';
	import type { MatrixPage } from '#lib/bindings/MatrixPage.js';
	import type { Comparing } from '#lib/comparing.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		answerGroups,
		answerKey,
		answerOf,
		askedWords,
		inOneEntry,
		shownColumns,
		STATES,
		TONE,
		type Compared
	} from '#lib/matrix.js';

	let { c, page, compared }: { c: Comparing; page: MatrixPage; compared: Compared[] } = $props();
	const m = messages();
	const t = m.matrix;
	const COLUMNS_ID = 'comparison-columns';

	let choosing = $state(false);
	const columns = $derived(compared.reduce((n, of) => n + of.columns.length, 0));
	const shown = $derived(compared.reduce((n, of) => n + shownColumns(of).length, 0));
	const groups = $derived(answerGroups(compared, m));
	const asked = $derived(new Set(c.filter.answers.map(answerKey)));
	/** Those said of a document, and those asked for even once they are said of none. */
	const states = $derived(STATES.filter((s) => page.states[s] > 0 || c.filter.states.includes(s)));

	function pick(e: Event & { currentTarget: HTMLSelectElement }) {
		const { value } = e.currentTarget;
		// The list goes back to its prompt: what was picked stands under it.
		e.currentTarget.value = '';
		if (value) c.askFor(answerOf(value));
	}
</script>

<div class="filters">
	<div class="table-filters">
		<label class="table-search">
			<Icon name="search" size={14} />
			<input
				type="text"
				dir="auto"
				bind:value={c.typed}
				data-find
				placeholder={t.findPlaceholder}
				aria-label={t.find}
			/>
		</label>
		{#if groups.length > 0}
			<select aria-label={t.withAnswer} onchange={pick}>
				<option value="">{t.withAnswer}</option>
				{#each groups as g (g.label)}
					<optgroup label={g.label}>
						{#each g.options as o (o.key)}
							<option value={o.key} disabled={asked.has(o.key)}>{o.label}</option>
						{/each}
					</optgroup>
				{/each}
			</select>
		{/if}
		<button
			type="button"
			class="btn sm"
			aria-expanded={choosing}
			aria-controls={choosing ? COLUMNS_ID : undefined}
			onclick={() => (choosing = !choosing)}
		>
			<Icon name={choosing ? 'expand' : 'chevron'} size={14} />{t.columns(shown, columns)}
		</button>
		<span class="found num" role="status">{t.shown(page.kept, page.selected)}</span>
		{#if c.filtered}
			<button type="button" class="btn ghost sm" onclick={() => c.clear()}>{t.clear}</button>
		{/if}
	</div>
	{#if choosing}<MatrixColumns id={COLUMNS_ID} {c} {compared} />{/if}

	<fieldset>
		<legend class="sr-only">{t.statesLegend}</legend>
		<div class="toggles">
			{#each states as s (s)}
				{const on = $derived(c.filter.states.includes(s))}
				<label
					class={['toggle', TONE[s], { on, zero: page.states[s] === 0 }]}
					title={t.stateHints[s]}
				>
					<input type="checkbox" checked={on} onchange={() => c.toggleState(s)} />
					<span class="dot" aria-hidden="true"></span>
					<span>{t.states[s]}</span>
					<span class="count num">{page.states[s]}</span>
				</label>
			{/each}
		</div>
	</fieldset>

	{#if c.filter.answers.length > 0}
		<div class="answers">
			{#each c.filter.answers as answer (answerKey(answer))}
				{const words = $derived(askedWords(answer, compared, m))}
				<button
					type="button"
					class="btn sm asked"
					aria-label={t.stopAsking(words)}
					onclick={() => c.stopAsking(answer)}
				>
					<span dir="auto">{words}</span><Icon name="close" size={12} />
				</button>
			{/each}
			{#if inOneEntry(c.filter.answers, compared)}<p class="hint">{t.sameEntry}</p>{/if}
		</div>
	{/if}
</div>

<style>
	.filters {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
		min-width: 0;
	}
	/* What an answer is asked of and the columns stand beside it in an ordinary window. */
	.table-search {
		flex-basis: 12rem;
		max-width: 17rem;
	}
	.found {
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-bright);
	}
	.answers {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.asked {
		max-width: 100%;
		height: auto;
		min-height: var(--control-sm);
		white-space: normal;
		text-align: start;
	}
	.hint {
		margin: 0;
	}
</style>
