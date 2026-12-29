<script lang="ts">
	// *Comparison table* (#675): a project's documents side by side with what its analyses
	// answered of each, a row for each document. Which documents and which analyses are compared
	// and what is looked for are chosen above it; what an analysis still lacks goes to the reviewed
	// selection; an answer opens under its row with the passages it rests on, each a step from its
	// place in the text of its review. All of it is Rust's (`answer_matrix`), as the command line
	// shows it: opening the table asks no model anything, and nothing of it is kept.
	import { onMount, tick, untrack } from 'svelte';
	import MatrixChoices from './MatrixChoices.svelte';
	import MatrixExport from './MatrixExport.svelte';
	import MatrixFilters from './MatrixFilters.svelte';
	import MatrixLacking from './MatrixLacking.svelte';
	import MatrixTable from './MatrixTable.svelte';
	import type { MatrixSource } from '#lib/bindings/MatrixSource.js';
	import type { ProjectView } from '#lib/bindings/ProjectView.js';
	import { Action } from '#lib/action.svelte.js';
	import { Comparing, STEP } from '#lib/comparing.svelte.js';
	import { messages, presetName } from '#lib/i18n/index.js';
	import { comparedOf } from '#lib/matrix.js';
	import { go } from '#lib/nav.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		view,
		collectionId,
		onchange
	}: {
		view: ProjectView;
		/** The collection the project's page was on: its documents are compared first. */
		collectionId?: string;
		/** Reads the project again, after a reading chosen here. */
		onchange: () => Promise<void>;
	} = $props();
	const m = messages();
	const t = m.matrix;
	/** How long the words looked for wait for the next letter. */
	const SETTLE_MS = 250;

	const projectId = $derived(view.project.id);
	// The pane is made anew for each project.
	// svelte-ignore state_referenced_locally
	const c = new Comparing(view, collectionId);
	const action = new Action();
	/** Where the table is scrolled to, for the way back from a review. */
	let scrolled = c.scroll;

	const page = $derived(c.page);
	const all = $derived(comparedOf(page?.analyses ?? [], m));
	const compared = $derived(all.filter((of) => of.analysis.shown));

	/** The reading of the table under way, which a reading chosen here waits for. */
	let reading: Promise<void> = Promise.resolve();
	// Asked again at every choice, and whenever the project's documents are read again.
	$effect(() => {
		void c.asked;
		void view.documents;
		untrack(() => {
			reading = c.load();
		});
	});
	$effect(() => {
		const words = c.typed;
		if (words === untrack(() => c.filter.words)) return;
		const timer = setTimeout(() => c.look({ words }), SETTLE_MS);
		return () => clearTimeout(timer);
	});
	onMount(() => () => c.leave(scrolled));

	/** Asks for the next rows. */
	async function more() {
		c.limit += STEP;
		await tick();
		await reading;
	}

	/** The reading of a document that stands from now on: the one the project prefers. */
	const choose = (document: string, of: MatrixSource) =>
		action.run(async () => {
			await api.setPreferred(projectId, document, 'analysis', of.job_id, of.setup_id);
			await onchange();
			await tick();
			await reading;
		}, null);

	const toSelection = () =>
		go({
			name: 'projects',
			projectId,
			pane: 'handoff',
			...(c.chosen.collection ? { collectionId: c.chosen.collection } : {})
		});
</script>

<div class="comparison">
	<div class="head">
		<div class="about">
			<h2>{t.title}</h2>
			<p class="muted lede">{t.lede}</p>
		</div>
		{#if page && compared.length > 0 && !c.error}
			<MatrixExport {c} projectName={view.project.name} {compared} {action} />
		{/if}
	</div>

	{#if c.error}<p class="chip danger" role="alert">{c.error}</p>{/if}
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}

	{#if page}
		<div class="set">
			<MatrixChoices {c} {page} {all} collections={view.collections} tags={view.tags} />
			{#if compared.length > 0 && page.selected > 0}
				<MatrixFilters {c} {page} {compared} />
				{#if !c.error}<MatrixLacking {c} {projectId} {compared} {action} />{/if}
			{/if}
		</div>
		{#if c.error}
			<!-- What was asked could not be read: the last table, which answers something else, is not
			     shown in its place; what is chosen above can be changed. -->
		{:else if page.selected === 0}
			<p class="muted">{t.noDocument}</p>
		{:else if page.kept === 0 && compared.length > 0}
			<p class="muted">{t.noMatch}</p>
		{:else if compared.length === 0}
			<div class="empty">
				<p>
					{t.empty(presetName('analysis.literature_evidence', 'Evidence for a literature review'))}
				</p>
				<button type="button" class="btn" onclick={toSelection}>{m.handoff.title}</button>
			</div>
		{:else}
			<MatrixTable
				{c}
				{projectId}
				{page}
				{compared}
				busy={action.busy}
				from={c.scroll}
				onscroll={(to) => (scrolled = to)}
				onmore={more}
				onchoose={choose}
			/>
		{/if}
	{:else if c.loading}
		<p class="muted" role="status">{t.loading}</p>
	{/if}
</div>

<style>
	.comparison {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
	}
	/* What is chosen of the table, close together: the table is what the page is for. */
	.set {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.head {
		align-items: flex-start;
	}
	h2 {
		font-size: var(--type-lg);
	}
	p {
		margin: 0;
	}
	.about {
		display: grid;
		gap: var(--space-2);
	}
	.lede {
		max-width: 75ch;
	}
	.empty {
		display: grid;
		justify-items: start;
		gap: var(--space-3);
		max-width: 65ch;
	}
</style>
