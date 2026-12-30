<script module lang="ts">
	/** The match or document opened last from a project's word search, so Back returns focus to
	 * it once the view mounts again. Kept in memory only. */
	const lastOpened = new Map<string, string>();
</script>

<script lang="ts">
	// A project's search: every passage of its documents that holds some words, in the text as the
	// researcher corrected it, grouped by document and by reading, each opening its review where
	// it stands. What was searched is said beside the matches, so that finding nothing is not read
	// as absence. The search runs in Rust on a local copy of the results' text, prepared as soon as
	// the search opens, its progress shown whichever way one looks there. Above it, the choice of
	// the other ways to look: a word in context (`ConcordanceView`), quotations checked
	// (`QuotationsView`), the passages documents share (`ReuseView`) and the search by meaning
	// (`MeaningSearch`), the words staying the default.
	import { onMount, tick } from 'svelte';
	import Icon from './Icon.svelte';
	import ConcordanceView from './ConcordanceView.svelte';
	import QuotationsView from './QuotationsView.svelte';
	import ReuseView from './ReuseView.svelte';
	import TermLink from './TermLink.svelte';
	import MeaningSearch from './MeaningSearch.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import SearchFilters from './SearchFilters.svelte';
	import SearchHits from './SearchHits.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import type { SearchRequest } from '#lib/bindings/SearchRequest.js';
	import type { SearchView } from '#lib/bindings/SearchView.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { Task } from '#lib/bindings/Task.js';
	import lists from '#lib/coreLists.json';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { settle } from '#lib/nav.svelte.js';
	import { TEXT_TASKS } from '#lib/profiles.js';
	import {
		activeFilters,
		blankRequest,
		keepSearch,
		lastSearch,
		searchableQuery
	} from '#lib/projectSearch.js';
	import { toast } from '#lib/toast.svelte.js';
	import { handToTimeline } from '#lib/reading.svelte.js';
	import { app, type ReuseAsk } from '#lib/state.svelte.js';
	import { keepFor, recallFor } from '#lib/stored.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';

	let {
		projectId,
		documents,
		collections,
		tags,
		reuse,
		ontimeline,
		unread = false
	}: {
		projectId: string;
		documents: DocumentRow[];
		collections: CollectionView[];
		tags: TagView[];
		/** A document whose reused passages another screen asks for. */
		reuse?: ReuseAsk;
		/** The documents found were handed to the timeline. */
		ontimeline: () => void;
		/** Nothing in the project has been read yet, so there is no text to search. */
		unread?: boolean;
	} = $props();
	const m = messages();
	/** The tasks whose results the model writes (an analysis's fields, a table of contents'
	 *  entries) rather than a text: those `Task::yields_text` leaves out, from Rust. A quick
	 *  decision's answers are probabilities, with nothing to search. */
	const GENERATED_TASKS = (lists.tasks as Task[]).filter(
		(t) => !TEXT_TASKS.includes(t) && t !== 'quick_decision'
	);
	const KINDS = ['words', 'context', 'quotations', 'reuse', 'meaning'] as const;
	type Kind = (typeof KINDS)[number];
	const KIND_KEY = 'kalamu.search.kind';
	/** The kind last chosen for this project on this computer; words at first. */
	let kind = $state<Kind>(
		// svelte-ignore state_referenced_locally
		reuse
			? 'reuse'
			: (recallFor(KIND_KEY, projectId, (v) => KINDS.find((k) => k === v) ?? null) ?? 'words')
	);
	function chooseKind(to: Kind) {
		kind = to;
		keepFor(KIND_KEY, projectId, to, 100);
	}

	// svelte-ignore state_referenced_locally
	const kept = lastSearch(projectId);
	let request = $state<SearchRequest>(kept?.request ?? blankRequest());
	// Replaced whole by each search, never changed in place.
	let view = $state.raw<SearchView | null>(kept?.view ?? null);
	let error = $state<string | null>(null);
	let busy = $state(false);
	/** How far the project's text is prepared for searching, while it is. */
	let preparing = $state<{ done: number; total: number } | null>(null);

	let root = $state<HTMLDivElement | null>(null);
	let searchInput = $state<HTMLInputElement | null>(null);
	let scopeSelect = $state<HTMLSelectElement | null>(null);
	let filters = $state<{ focus: () => void } | null>(null);

	const tasks = $derived(request.generated ? [...TEXT_TASKS, ...GENERATED_TASKS] : TEXT_TASKS);
	const ready = $derived(searchableQuery(request.query, request.mode));

	const filtered = $derived(activeFilters(request, m).length > 0);

	/** Raised by each search, so only the newest one's answer, failure or end is shown. */
	let ticket = 0;
	let timer: ReturnType<typeof setTimeout> | undefined;

	async function run() {
		clearTimeout(timer);
		if (!ready) return;
		const asked = $state.snapshot(request);
		const mine = ++ticket;
		busy = true;
		error = null;
		try {
			const found = await api.projectSearch(projectId, asked);
			if (mine !== ticket) return;
			view = found;
			keepSearch(projectId, asked, found);
			preparing = null;
		} catch (e) {
			// A newer search replaced this one; its answer comes on its own.
			if (mine !== ticket || (e as { id?: string })?.id === 'search.stopped') return;
			error = describeError(e, m);
		} finally {
			if (mine === ticket) busy = false;
		}
	}

	// Typing searches once the words settle; a filter changed searches again at once.
	$effect(() => {
		clearTimeout(timer);
		if (searchableQuery(request.query, request.mode)) {
			timer = setTimeout(() => void run(), 400);
		} else {
			// A late answer must not replace the empty state after the query was cleared.
			ticket++;
			view = null;
			busy = false;
			error = null;
			keepSearch(projectId, $state.snapshot(request), null);
		}
		return () => clearTimeout(timer);
	});

	function refilter() {
		// A task no longer offered once generated text is left out.
		if (request.task && !tasks.includes(request.task)) request.task = null;
		void run();
	}

	/** Resets optional filters while keeping the query and collection scope intact. */
	function resetFilters() {
		const fresh = blankRequest();
		request.mode = fresh.mode;
		request.near = fresh.near;
		request.tag = fresh.tag;
		request.task = fresh.task;
		request.review = fresh.review;
		request.results = fresh.results;
		request.generated = fresh.generated;
		clearTimeout(timer);
		if (searchableQuery(request.query, request.mode)) {
			void run();
		}
		filters?.focus();
	}

	function searchWholeProject() {
		request.collection = null;
		clearTimeout(timer);
		void run();
		(scopeSelect ?? searchInput)?.focus({ preventScroll: true });
	}

	// The text prepared before the first search, so that it need not wait; a search begun
	// meanwhile carries on from where the preparation got to.
	onMount(() => {
		// Asked for once: coming back shows what was looked for last.
		if (reuse) {
			chooseKind('reuse');
			if (app.view.name === 'projects') settle({ ...app.view, reuse: undefined });
		}
		const returned = kind === 'words' && view ? lastOpened.get(projectId) : undefined;
		if (returned) {
			lastOpened.delete(projectId);
			void tick().then(() => {
				const target = root?.querySelector<HTMLElement>(
					`[data-return-target="${CSS.escape(returned)}"]`
				);
				if (target?.isConnected) {
					target.focus({ preventScroll: true });
				}
			});
		}

		const stop = listenWhileMounted(() =>
			on.searchProgress((p) => {
				if (p.project_id !== projectId) return;
				preparing = p.done < p.total ? { done: p.done, total: p.total } : null;
			})
		);
		void api
			.prepareProjectSearch(projectId)
			.catch(() => {
				// A search prepares what it needs itself, and says so if it cannot.
			})
			.finally(() => {
				if (!busy) preparing = null;
			});
		return stop;
	});

	async function rebuild() {
		error = null;
		try {
			await api.rebuildSearchIndex();
			toast(m.search.rebuilt);
		} catch (e) {
			error = describeError(e, m);
		}
	}
</script>

<div class="search-view" bind:this={root}>
	<div class="kinds" role="group" aria-label={m.meaning.kind}>
		<span class="muted">{m.meaning.kind}</span>
		{#each KINDS as k (k)}
			<button
				type="button"
				class="btn sm kind"
				aria-pressed={kind === k}
				onclick={() => chooseKind(k)}
			>
				{m.meaning.kinds[k]}
			</button>
		{/each}
		<TermLink term="meaning" />
	</div>
	{#if unread}<p class="muted unread-note">{m.projects.start.nothingToSearch}</p>{/if}
	{#snippet readying({ done, total }: { done: number; total: number })}
		<div class="preparing" role="status">
			<p class="muted num">{m.search.preparing(done, total)}</p>
			<ProgressBar {done} {total} label={m.search.title} />
		</div>
	{/snippet}
	{#if preparing && kind !== 'words' && kind !== 'meaning'}{@render readying(preparing)}{/if}
	{#if kind === 'meaning'}
		<MeaningSearch {projectId} {collections} {tags} />
	{:else if kind === 'context'}
		<ConcordanceView {projectId} {collections} {tags} {ontimeline} />
	{:else if kind === 'quotations'}
		<QuotationsView {projectId} {collections} {tags} />
	{:else if kind === 'reuse'}
		<ReuseView {projectId} {documents} {collections} {tags} opening={reuse} />
	{:else}
		<form
			class="query"
			role="search"
			onsubmit={(e) => {
				e.preventDefault();
				void run();
			}}
		>
			<label class="table-search">
				<Icon name="search" size={14} />
				<input
					bind:this={searchInput}
					type="search"
					dir="auto"
					bind:value={request.query}
					data-find
					placeholder={m.search.placeholder}
					aria-label={m.search.query}
				/>
			</label>
			{#if collections.length > 0}
				<label class="pick scope">
					<span>{m.search.scope}</span>
					<select bind:this={scopeSelect} bind:value={request.collection} onchange={refilter}>
						<option value={null}>{m.search.wholeProject}</option>
						{#each collections as c (c.collection.id)}
							<option value={c.collection.id}>{c.collection.name}</option>
						{/each}
					</select>
				</label>
			{/if}
			<button type="submit" class="btn primary sm" disabled={!ready || busy}>{m.search.go}</button>
		</form>

		<SearchFilters
			bind:this={filters}
			bind:request
			{tags}
			{tasks}
			noCollections={collections.length === 0}
			onchange={refilter}
			onreset={resetFilters}
		/>

		<p class="hint muted">
			{request.mode === 'phrase' ? m.search.orHint : m.search.quotesHint}
		</p>
		{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
		{#if request.query.trim() && !ready}<p class="muted">{m.search.tooShort}</p>{/if}
		{#if preparing}
			{@render readying(preparing)}
		{:else if busy}
			<p class="muted" role="status">{m.search.searching}</p>
		{/if}

		{#if !view && !unread && !preparing && !busy && !error && !request.query.trim()}
			<div class="empty-state">
				<p class="empty-title">{m.search.emptyTitle}</p>
				<p class="muted">{m.search.emptyNote}</p>
			</div>
		{/if}

		{#if view}
			<SearchHits
				{projectId}
				{view}
				{filtered}
				inCollection={request.collection !== null}
				onwhole={searchWholeProject}
				ontimeline={() => {
					if (!view) return;
					handToTimeline(
						projectId,
						(lastSearch(projectId)?.request ?? request).query.trim(),
						view.documents.map((d) => d.document_id)
					);
					ontimeline();
				}}
				onopen={(target) => lastOpened.set(projectId, target)}
			/>
		{/if}

		<details class="rebuild muted">
			<summary>{m.search.indexHelp}</summary>
			<p>{m.search.rebuildHint}</p>
			<button type="button" class="link" onclick={rebuild}>{m.search.rebuild}</button>
		</details>
	{/if}
</div>

<style>
	.search-view {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		align-content: start;
		min-width: 0;
	}
	.unread-note {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.kinds {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	.kinds > span {
		margin-right: var(--space-1);
	}
	/* The kind chosen reads as pressed: ink on a wash, a stronger edge. */
	.kind[aria-pressed='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
		color: var(--text-bright);
		font-weight: 600;
	}
	.query {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
		min-width: 0;
	}
	.query .table-search {
		flex: 1 1 14rem;
		min-width: 0;
		max-width: 28rem;
	}
	.query .table-search input {
		min-width: 0;
		width: 100%;
		min-height: var(--control-md);
		padding: var(--space-1) var(--space-3);
		border: 1px solid var(--control-line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		color: var(--text-bright);
		font-size: var(--type-sm);
	}
	.query .table-search input:hover {
		border-color: var(--control-line-hover);
	}
	.scope {
		min-width: 0;
	}
	.scope select {
		max-width: min(100%, 16rem);
	}
	.pick {
		display: inline-flex;
		flex-wrap: wrap;
		min-width: 0;
		max-width: 100%;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.pick select {
		min-width: 0;
		max-width: 100%;
	}
	.hint {
		max-width: 44rem;
	}
	.preparing {
		display: grid;
		gap: var(--space-1);
		max-width: 32rem;
	}
	.empty-title {
		color: var(--text-bright);
		font-weight: 500;
	}
	.empty-state {
		display: grid;
		gap: var(--space-2);
		max-width: 44rem;
		padding-top: var(--space-4);
		border-top: 1px solid var(--line);
		font-size: var(--type-sm);
	}
	.rebuild {
		font-size: var(--type-xs);
		max-width: 44rem;
	}
	.rebuild p {
		margin-block: var(--space-2);
	}
	@media (max-width: 640px) {
		.query .table-search,
		.scope,
		.scope select {
			max-width: 100%;
		}
	}
</style>
