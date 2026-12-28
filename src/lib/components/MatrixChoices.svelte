<script lang="ts">
	// Which documents a comparison table takes (a collection's, those decided so, those of a tag)
	// and in what order; which analyses stand side by side; and, where one read a document several
	// times, which of its readings is compared.
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { MatrixDecision } from '#lib/bindings/MatrixDecision.js';
	import type { MatrixOrder } from '#lib/bindings/MatrixOrder.js';
	import type { MatrixPage } from '#lib/bindings/MatrixPage.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import { ORDERS, type Comparing } from '#lib/comparing.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { kindWords, type Compared } from '#lib/matrix.js';
	import { app } from '#lib/state.svelte.js';

	let {
		c,
		page,
		all,
		collections,
		tags
	}: {
		c: Comparing;
		page: MatrixPage;
		/** Every analysis that read some of the documents, shown or not. */
		all: Compared[];
		collections: CollectionView[];
		tags: TagView[];
	} = $props();
	const m = messages();
	const t = m.matrix;
	const DECISIONS: MatrixDecision[] = ['kept', 'set_aside', 'undecided', 'all'];

	const shown = $derived(all.filter((of) => of.analysis.shown));
	/** The analyses that read a document several times, whose standing reading is to be said. */
	const several = $derived(
		shown.filter(
			({ analysis }) => analysis.counts.to_choose > 0 || analysis.kinds.some((k) => k.stands)
		)
	);
</script>

<div class="table-filters">
	<select
		aria-label={m.handoff.scope}
		value={c.chosen.collection}
		onchange={(e) => c.take({ collection: e.currentTarget.value })}
	>
		<option value="">{m.handoff.wholeProject}</option>
		{#each collections as x (x.collection.id)}
			<option value={x.collection.id}>{x.collection.name}</option>
		{/each}
	</select>
	<select
		aria-label={m.handoff.columns.decision}
		value={page.decision}
		onchange={(e) => c.take({ decision: e.currentTarget.value as MatrixDecision })}
	>
		{#each DECISIONS as d (d)}
			{const n = $derived(page.decisions[d])}
			<option value={d} disabled={n === 0 && d !== page.decision}>{t.decisions[d](n)}</option>
		{/each}
	</select>
	{#if tags.length > 0}
		<select
			aria-label={m.projects.tagFilter}
			value={c.chosen.tag}
			onchange={(e) => c.take({ tag: e.currentTarget.value })}
		>
			<option value="">{m.projects.anyTag}</option>
			{#each tags as x (x.name)}
				<option value={x.name}>{m.projects.tagCount(x.name, x.documents)}</option>
			{/each}
		</select>
	{/if}
	{#each several as of (of.analysis.id)}
		<label class="inline several" title={t.standsHint}>
			<span>{shown.length > 1 ? t.standsFor(of.name) : t.stands}</span>
			<select
				value={of.analysis.kinds.find((k) => k.stands)?.id ?? ''}
				onchange={(e) => c.stand(of.analysis, e.currentTarget.value)}
			>
				<option value="">{t.oneByOne}</option>
				{#each of.analysis.kinds as k (k.id)}
					<option value={k.id}>{kindWords(of.analysis, k, app.catalog, m)}</option>
				{/each}
			</select>
		</label>
	{/each}
	{#if shown.length > 0}
		<label class="inline">
			<span>{m.projects.sortBy}</span>
			<select
				value={c.chosen.order}
				onchange={(e) => c.take({ order: e.currentTarget.value as MatrixOrder })}
			>
				{#each ORDERS as o (o)}<option value={o}>{t.orders[o]}</option>{/each}
			</select>
		</label>
	{/if}
</div>

{#if all.length > 1}
	<div class="analyses" role="group" aria-labelledby="compared-analyses">
		<span class="named" id="compared-analyses">{t.analyses}</span>
		<div class="toggles">
			{#each all as of (of.analysis.id)}
				{const { shown: on, counts } = $derived(of.analysis)}
				<label class={['toggle', { on }]}>
					<input
						type="checkbox"
						checked={on}
						disabled={on && shown.length === 1}
						onchange={() => c.toggleAnalysis(of.analysis.id)}
					/>
					<span dir="auto">{of.name}</span>
					<span class="count num">{t.readOf(counts.read, counts.documents)}</span>
				</label>
			{/each}
		</div>
	</div>
{/if}

<style>
	/* On one line of an ordinary window. */
	.table-filters {
		gap: var(--space-2);
	}
	.several select {
		width: 9rem;
	}
	.inline {
		min-width: 0;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.analyses {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	.named {
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
</style>
