<script lang="ts">
	// A project's documents over time (#482), by the dates of their descriptions: bars by year or
	// decade, an uncertain date lighter, a longer range as a line under them, documents with no
	// date listed. Up to five collections, tags or a concordance's documents compared, each in a
	// plot of its own on the same years and the same scale. Dates are read in Rust.
	import Icon from './Icon.svelte';
	import YearBars from './YearBars.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { Timeline } from '#lib/bindings/Timeline.js';
	import type { TimelineDocument } from '#lib/bindings/TimelineDocument.js';
	import type { TimelineGroup } from '#lib/bindings/TimelineGroup.js';
	import type { TimelineSeries } from '#lib/bindings/TimelineSeries.js';
	import type { TimeStep } from '#lib/bindings/TimeStep.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { keptFor, MAX_GROUPS, period } from '#lib/reading.svelte.js';
	import { readingApi } from '#lib/tauriReading.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		projectId,
		projectName,
		collections,
		tags
	}: {
		projectId: string;
		projectName: string;
		collections: CollectionView[];
		tags: TagView[];
	} = $props();
	const m = messages();
	const t = m.timeline;
	const STEPS: TimeStep[] = ['year', 'decade'];

	// svelte-ignore state_referenced_locally
	const kept = keptFor(projectId);
	let groups = $state<TimelineGroup[]>(kept.timeline?.groups ?? []);
	let step = $state<TimeStep>(kept.timeline?.step ?? 'year');
	let share = $state(kept.timeline?.share ?? false);
	let found = $state.raw<Timeline | null>(null);
	/** The bar whose documents are listed: its plot and its first year. */
	let chosen = $state<{ series: number; start: number } | null>(null);
	const action = new Action();
	const exporting = new Action();
	let ticket = 0;

	const showShare = $derived(groups.length > 1 && share);

	const percent = (n: number) =>
		n.toLocaleString(m.locale.tag, { style: 'percent', maximumFractionDigits: 1 });

	$effect(() => {
		kept.timeline = { groups: $state.snapshot(groups), step, share: showShare };
	});

	$effect(() => {
		const asked = $state.snapshot(groups);
		const by = step;
		const mine = ++ticket;
		void action.run(
			() => readingApi.timeline(projectId, asked, by),
			(answer) => {
				if (mine === ticket) found = answer;
			}
		);
	});

	function add(group: TimelineGroup) {
		if (groups.length < MAX_GROUPS) groups.push(group);
		chosen = null;
	}
	const has = (g: TimelineGroup) =>
		groups.some(
			(x) =>
				(x.kind === 'collection' && g.kind === 'collection' && x.id === g.id) ||
				(x.kind === 'tag' && g.kind === 'tag' && x.name === g.name)
		);
	const nameOf = (s: TimelineSeries) => s.name ?? t.whole;
	const groupName = (g: TimelineGroup) =>
		g.kind === 'collection'
			? (collections.find((c) => c.collection.id === g.id)?.collection.name ?? '')
			: g.kind === 'whole'
				? t.whole
				: g.name;

	/** One scale for every plot, so that they compare. */
	const most = $derived(
		Math.max(
			0,
			...(found?.series ?? []).flatMap((s) =>
				s.bars.map((b) => (showShare ? b.share : b.documents.length))
			)
		)
	);
	const start = (year: number) => (step === 'decade' ? Math.floor(year / 10) * 10 : year);
	const listed = $derived.by(() => {
		if (!found || !chosen) return null;
		const s = found.series[chosen.series];
		const bar = s?.bars.find((b) => b.start === chosen?.start);
		return bar && { title: t.documentsIn(nameOf(s), period(bar.start, found.step, m)), bar };
	});
	const barsOf = (s: TimelineSeries) =>
		s.bars.map((b) => {
			const n = b.documents.length;
			const label = t.bar(period(b.start, step, m), n, b.uncertain);
			return {
				start: b.start,
				value: showShare ? b.share : n,
				lighter: showShare ? (b.share * b.uncertain) / n : b.uncertain,
				label: showShare ? `${label}, ${t.shareOf(percent(b.share))}` : label
			};
		});
	const rangesOf = (s: TimelineSeries) =>
		s.ranges.flatMap((d) =>
			d.date
				? [
						{
							id: d.document_id,
							from: start(d.date.from.year),
							to: start(d.date.to.year),
							label: `${d.title}${m.common.colon} ${d.written}`
						}
					]
				: []
		);
	const anyUncertain = $derived(!!found?.series.some((s) => s.bars.some((b) => b.uncertain > 0)));
	const anyRange = $derived(!!found?.series.some((s) => s.ranges.length > 0));

	async function save() {
		const path = await pickTableSave(t.file(projectName));
		if (!path) return;
		await exporting.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(
				tableExported(
					t.exported,
					await readingApi.exportTimeline(projectId, $state.snapshot(groups), step, path)
				)
			);
		});
	}
</script>

{#snippet list(documents: TimelineDocument[])}
	<ul class="documents">
		{#each documents as d (d.document_id)}
			<li>
				<button
					type="button"
					class="link"
					onclick={() => go({ name: 'projects', projectId, documentId: d.document_id })}
				>
					{d.title}
				</button>
				{#if d.written}<span class="muted" dir="auto">{d.written}</span>{/if}
			</li>
		{/each}
	</ul>
{/snippet}

<div class="view">
	<p class="lede muted">{t.lede}</p>
	<div class="controls">
		{#if collections.length > 0}
			<select
				aria-label={t.addCollection}
				value=""
				disabled={groups.length >= MAX_GROUPS}
				onchange={(e) => {
					add({ kind: 'collection', id: e.currentTarget.value });
					e.currentTarget.value = '';
				}}
			>
				<option value="" disabled>{t.addCollection}</option>
				{#each collections as c (c.collection.id)}
					<option
						value={c.collection.id}
						disabled={has({ kind: 'collection', id: c.collection.id })}
					>
						{c.collection.name}
					</option>
				{/each}
			</select>
		{/if}
		{#if tags.length > 0}
			<select
				aria-label={t.addTag}
				value=""
				disabled={groups.length >= MAX_GROUPS}
				onchange={(e) => {
					add({ kind: 'tag', name: e.currentTarget.value });
					e.currentTarget.value = '';
				}}
			>
				<option value="" disabled>{t.addTag}</option>
				{#each tags as g (g.name)}
					<option value={g.name} disabled={has({ kind: 'tag', name: g.name })}>{g.name}</option>
				{/each}
			</select>
		{/if}
		<label>
			<span class="muted">{t.step}</span>
			<select bind:value={step} onchange={() => (chosen = null)}>
				{#each STEPS as s (s)}<option value={s}>{m.concordance.steps[s]}</option>{/each}
			</select>
		</label>
		{#if groups.length > 1}
			<label>
				<span class="muted">{t.measure}</span>
				<select bind:value={share}>
					<option value={false}>{t.measures.count}</option>
					<option value={true}>{t.measures.share}</option>
				</select>
			</label>
		{/if}
		<button type="button" class="btn sm" disabled={exporting.busy || !found?.span} onclick={save}>
			{t.export}
		</button>
	</div>
	{#if groups.length > 0}
		<ul class="groups" aria-label={t.compare}>
			{#each groups as g, i (i)}
				<li class="chip">
					<span>{groupName(g)}</span>
					<button
						type="button"
						class="remove"
						aria-label={t.remove(groupName(g))}
						onclick={() => {
							groups.splice(i, 1);
							if (groups.length <= 1) share = false;
							chosen = null;
						}}
					>
						<Icon name="close" size={12} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
	{#if groups.length >= MAX_GROUPS}<p class="muted note">{t.full}</p>{/if}
	{#if action.error || exporting.error}
		<p class="chip danger" role="alert">{action.error ?? exporting.error}</p>
	{/if}

	{#if found}
		{#if found.span}
			{#if anyUncertain || anyRange}
				<ul class="legend">
					<li><span class="swatch"></span>{t.certain}</li>
					{#if anyUncertain}<li><span class="swatch light"></span>{t.uncertain}</li>{/if}
					{#if anyRange}<li><span class="swatch line"></span>{t.range}</li>{/if}
				</ul>
			{/if}
			<p class="muted note">{t.keys}</p>
		{:else}
			<p>{t.nothing}</p>
		{/if}
		{#each found.series as s, i (i)}
			<section aria-label={nameOf(s)}>
				<h3>{nameOf(s)} <span class="muted num">{s.documents}</span></h3>
				{#if found.span}
					<YearBars
						label={nameOf(s)}
						bars={barsOf(s)}
						first={found.span[0]}
						last={found.span[1]}
						step={found.step === 'decade' ? 10 : 1}
						{most}
						whole={!showShare}
						ranges={rangesOf(s)}
						format={share ? percent : undefined}
						chosen={chosen?.series === i ? chosen.start : null}
						onpick={(at) =>
							(chosen =
								chosen?.series === i && chosen.start === at ? null : { series: i, start: at })}
					/>
				{/if}
				{#if listed && chosen?.series === i}
					<div class="listed" role="region" aria-label={listed.title}>
						<p class="listed-head">
							<strong>{listed.title}</strong>
							<button type="button" class="btn sm" onclick={() => (chosen = null)}>
								{t.close}
							</button>
						</p>
						{@render list(listed.bar.documents)}
					</div>
				{/if}
				{#if s.ranges.length > 0}
					<details>
						<summary>{t.ranges(s.ranges.length)}</summary>
						{@render list(s.ranges)}
					</details>
				{/if}
				{#if s.undated.length > 0}
					<details>
						<summary>{t.undated(s.undated.length)}</summary>
						{@render list(s.undated)}
					</details>
				{/if}
				{#if s.unread.length > 0}
					<details>
						<summary>{t.unread(s.unread.length)}</summary>
						<p class="muted note">{t.unreadNote}</p>
						{@render list(s.unread)}
					</details>
				{/if}
			</section>
		{/each}
	{/if}
</div>

<style>
	.view,
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		align-content: start;
		min-width: 0;
	}
	section {
		gap: var(--space-2);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.lede {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.note {
		max-width: 44rem;
		font-size: var(--type-xs);
	}
	.controls,
	.groups,
	.legend {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--type-sm);
	}
	.controls label,
	.legend li {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
	}
	.controls select {
		max-width: 14rem;
	}
	.remove {
		display: inline-flex;
		min-width: 1.5rem;
		min-height: 1.5rem;
		align-items: center;
		justify-content: center;
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
		cursor: pointer;
	}
	.legend {
		color: var(--text-secondary);
		font-size: var(--type-xs);
	}
	.swatch {
		width: 12px;
		height: 12px;
		border-radius: 2px;
		background: var(--text-secondary);
	}
	.swatch.light {
		background: var(--line-hover);
	}
	.swatch.line {
		height: 3px;
		background: var(--line-hover);
	}
	h3 {
		font-size: var(--type-lg);
	}
	.listed {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	.listed-head {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-2);
	}
	.documents {
		display: grid;
		gap: var(--space-1);
		max-height: 18rem;
		margin: 0;
		padding: 0;
		overflow: auto;
		list-style: none;
		font-size: var(--type-sm);
	}
	summary {
		width: fit-content;
		cursor: pointer;
		font-size: var(--type-sm);
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font: inherit;
		text-align: start;
		cursor: pointer;
	}
	.link:hover {
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
</style>
