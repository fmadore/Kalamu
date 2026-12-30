<script lang="ts">
	// The passages a document shares with the others of its project (#672): a document chosen by
	// its title, or handed by its page, its menu or its review, which can hand one passage of it;
	// what is found, set side by side; and, with no document chosen, what was said so far. Looked
	// for in Rust; nothing is sent.
	import { onMount, tick } from 'svelte';
	import DocumentPicker from './DocumentPicker.svelte';
	import ReuseCard from './ReuseCard.svelte';
	import ReuseDecisions from './ReuseDecisions.svelte';
	import ScopePicks from './ScopePicks.svelte';
	import TextCoverageNote from './TextCoverageNote.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import type { ReusePlace } from '#lib/bindings/ReusePlace.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { back, go, previousView } from '#lib/nav.svelte.js';
	import { keptFor } from '#lib/reading.svelte.js';
	import { FEWEST_WORDS, ReuseSearch } from '#lib/reuse.svelte.js';
	import type { ReuseAsk } from '#lib/state.svelte.js';
	import { readingApi } from '#lib/tauriReading.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		projectId,
		documents,
		collections,
		tags,
		opening
	}: {
		projectId: string;
		documents: DocumentRow[];
		collections: CollectionView[];
		tags: TagView[];
		/** What another screen asked to look for, in place of what was looked for last. */
		opening?: ReuseAsk;
	} = $props();
	const m = messages();
	const t = m.reuse;
	/** How many passages are drawn at first, and with each press of *Show more*. */
	const DRAWN = 20;

	// svelte-ignore state_referenced_locally
	const search = new ReuseSearch(projectId, opening);
	const exporting = new Action();
	let drawn = $state(DRAWN);
	let root = $state<HTMLDivElement | null>(null);
	let picker = $state<DocumentPicker | null>(null);
	const report = $derived(search.report);
	const chosen = $derived(documents.find((d) => d.document.id === search.document)?.document);

	function show(ask: ReuseAsk) {
		drawn = DRAWN;
		search.scope.task = ask.task ?? null;
		search.choose(ask.documentId);
	}

	async function another() {
		search.choose(null);
		await tick();
		picker?.focus();
	}

	function open(p: ReusePlace, target: string) {
		keptFor(projectId).opened = target;
		go({
			name: 'review',
			jobId: p.job_id,
			sourceId: p.source_id,
			find: {
				query: p.words,
				setupId: p.setup_id,
				index: p.index,
				nth: p.nth,
				field: null,
				entry: null
			}
		});
	}

	async function save() {
		const what = report;
		if (!what) return;
		const path = await pickTableSave(t.file(what.title));
		if (!path) return;
		await exporting.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(tableExported(t.exported, await readingApi.exportReused(what, path)));
		});
	}

	onMount(() => {
		const kept = keptFor(projectId);
		const opened = kept.opened;
		kept.opened = undefined;
		if (!opened) return;
		// Drawn as far as the passage gone from, which can be past the first ones.
		const at = report?.passages.findIndex((p) => opened.startsWith(`reuse:${p.id}:`)) ?? -1;
		drawn = Math.max(DRAWN, at + 1);
		void tick().then(() =>
			root
				?.querySelector<HTMLElement>(`[data-return-target="${CSS.escape(opened)}"]`)
				?.focus({ preventScroll: true })
		);
	});
</script>

<div class="view" bind:this={root}>
	<p class="lede muted">{t.lede}</p>
	{#if chosen}
		<div class="chosen">
			<h3>
				<button
					type="button"
					class="link"
					dir="auto"
					onclick={() => go({ name: 'projects', projectId, documentId: chosen.id })}
				>
					{chosen.title}
				</button>
			</h3>
			<button type="button" class="btn sm" onclick={another}>{t.another}</button>
			<!-- A project has no Back of its own, and this one was left for a passage of it. -->
			{#if previousView()?.name === 'review'}
				<button type="button" class="btn sm" onclick={back}>{t.backToReview}</button>
			{/if}
		</div>
		{#if search.passage}
			<div class="alone">
				<p class="muted small">{t.onlyThis}{m.common.colon}</p>
				<blockquote class="quotation" dir="auto">{search.passage}</blockquote>
				<button type="button" class="btn sm" onclick={() => search.whole()}>{t.whole}</button>
			</div>
		{/if}
	{:else}
		<DocumentPicker
			bind:this={picker}
			{documents}
			label={t.document}
			placeholder={t.placeholder}
			onpick={(id) => show({ documentId: id, task: search.scope.task })}
		/>
	{/if}
	<details class="options">
		<summary>{m.concordance.options}</summary>
		<div class="picks">
			<ScopePicks bind:scope={search.scope} {collections} {tags} onchange={() => search.again()} />
			<label>
				<span>{t.least}</span>
				<select
					bind:value={search.least}
					aria-describedby="reuse-least-hint"
					onchange={() => search.again()}
				>
					<option value={null}>{t.automatic}</option>
					{#each FEWEST_WORDS as n (n)}<option value={n}>{n}</option>{/each}
				</select>
			</label>
		</div>
		<p id="reuse-least-hint" class="muted note">{t.leastHint}</p>
	</details>
	{#if search.error}<p class="chip danger" role="alert">{search.error}</p>{/if}
	{#if search.busy}<p class="muted" role="status">{m.concordance.reading}</p>{/if}

	{#if report}
		<section class={{ stale: search.busy }} aria-label={m.meaning.kinds.reuse}>
			<div class="summary" aria-live="polite">
				<p class="total num">
					{report.found === 0 ? t.none : t.total(report.found, report.documents)}
				</p>
				<p class="muted note">
					{report.found === 0 ? t.noneHint : t.tolerances(report.least, report.gap)}
				</p>
				<TextCoverageNote {projectId} coverage={report.coverage} />
			</div>
			{#if report.found > 0}
				<div class="actions">
					<button type="button" class="btn sm" disabled={exporting.busy} onclick={save}>
						{t.export}
					</button>
				</div>
				{#if exporting.error}<p class="chip danger" role="alert">{exporting.error}</p>{/if}
				{#if search.saying.error}
					<p class="chip danger" role="alert">{search.saying.error}</p>
				{/if}
				<ol>
					{#each report.passages.slice(0, drawn) as p, i (p.id)}
						<ReuseCard
							passage={p}
							number={i + 1}
							ofPassage={search.ofPassage}
							onsay={(verdict, note) => void search.say(p, verdict, note)}
							onopen={open}
						/>
					{/each}
				</ol>
				{#if report.passages.length > drawn}
					{const left = $derived(Math.min(DRAWN, report.passages.length - drawn))}
					<div class="actions">
						<button type="button" class="btn sm" onclick={() => (drawn += DRAWN)}>
							{t.more(left)}
						</button>
					</div>
				{:else if report.found > report.passages.length}
					<p class="muted note num">{t.unlisted(report.found - report.passages.length)}</p>
				{/if}
			{/if}
		</section>
	{:else if !search.document}
		<ReuseDecisions {projectId} onshow={show} />
	{/if}
</div>

<style>
	.view,
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		min-width: 0;
	}
	.lede {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.note {
		max-width: 44rem;
		font-size: var(--type-xs);
	}
	.chosen {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	h3 {
		min-width: 0;
		font-size: var(--type-lg);
		overflow-wrap: anywhere;
	}
	h3 .link {
		font-weight: inherit;
	}
	.alone {
		display: grid;
		justify-items: start;
		gap: var(--space-2);
		max-width: 44rem;
	}
	.alone .quotation {
		max-height: 9rem;
		overflow-y: auto;
	}
	.options {
		font-size: var(--type-sm);
	}
	.picks {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
		padding-block: var(--space-3) var(--space-2);
	}
	.picks > label {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--text-secondary);
	}
	.summary {
		display: grid;
		gap: var(--space-1);
	}
	.total {
		color: var(--text-bright);
		font-weight: 500;
	}
	.stale {
		opacity: 0.55;
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}
</style>
