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
	// the search opens, its progress shown. Above it, the choice of the search by meaning
	// (`MeaningSearch`), the words staying the default.
	import { onMount, tick } from 'svelte';
	import Icon from './Icon.svelte';
	import TermLink from './TermLink.svelte';
	import MeaningSearch from './MeaningSearch.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { Hit } from '#lib/bindings/Hit.js';
	import type { MatchMode } from '#lib/bindings/MatchMode.js';
	import type { ResultHits } from '#lib/bindings/ResultHits.js';
	import type { ReviewFilter } from '#lib/bindings/ReviewFilter.js';
	import type { SearchRequest } from '#lib/bindings/SearchRequest.js';
	import type { SearchView } from '#lib/bindings/SearchView.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { Task } from '#lib/bindings/Task.js';
	import lists from '#lib/coreLists.json';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { TEXT_TASKS } from '#lib/profiles.js';
	import {
		blankRequest,
		hitOrigin,
		hitPlace,
		hitWords,
		keepSearch,
		lastSearch,
		reviewFind,
		searchableQuery,
		writtenByModel
	} from '#lib/projectSearch.js';
	import { go } from '#lib/nav.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { keepFor, recallFor } from '#lib/stored.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';

	let {
		projectId,
		collections,
		tags,
		unread = false
	}: {
		projectId: string;
		collections: CollectionView[];
		tags: TagView[];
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
	const REVIEW: ReviewFilter[] = ['any', 'reviewed', 'not_reviewed'];
	const MODES: MatchMode[] = ['phrase', 'all_words', 'near'];
	const KINDS = ['words', 'meaning'] as const;
	const KIND_KEY = 'kalamu.search.kind';
	const FILTERS_ID = 'project-search-filters';
	/** Words or meaning, as last chosen for this project on this computer; words at first. */
	let kind = $state<'words' | 'meaning'>(
		// svelte-ignore state_referenced_locally
		recallFor(KIND_KEY, projectId, (v) => KINDS.find((k) => k === v) ?? null) ?? 'words'
	);
	function chooseKind(to: 'words' | 'meaning') {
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
	let filtersOpen = $state(false);
	/** How far the project's text is prepared for searching, while it is. */
	let preparing = $state<{ done: number; total: number } | null>(null);

	let root = $state<HTMLDivElement | null>(null);
	let searchInput = $state<HTMLInputElement | null>(null);
	let scopeSelect = $state<HTMLSelectElement | null>(null);
	let filtersToggle = $state<HTMLButtonElement | null>(null);

	const tasks = $derived(request.generated ? [...TEXT_TASKS, ...GENERATED_TASKS] : TEXT_TASKS);
	const ready = $derived(searchableQuery(request.query, request.mode));

	/** Active optional filters (excluding query and collection scope), summarised when collapsed. */
	const activeFilters = $derived.by(() => {
		const items: { key: string; label: string }[] = [];
		if (request.mode === 'all_words') {
			items.push({
				key: 'mode',
				label: `${m.search.mode}${m.common.colon} ${m.search.modes.all_words}`
			});
		} else if (request.mode === 'near') {
			items.push({
				key: 'mode',
				label: `${m.search.mode}${m.common.colon} ${m.search.activeNear(request.near)}`
			});
		}
		if (request.tag !== null) {
			items.push({
				key: 'tag',
				label: `${m.search.tag}${m.common.colon} ${request.tag}`
			});
		}
		if (request.task !== null) {
			items.push({
				key: 'task',
				label: `${m.search.task}${m.common.colon} ${m.task[request.task]}`
			});
		}
		if (request.review !== 'any') {
			items.push({
				key: 'review',
				label: `${m.search.review}${m.common.colon} ${m.search.reviewFilter[request.review]}`
			});
		}
		if (request.results !== 'preferred') {
			items.push({
				key: 'results',
				label: `${m.search.results}${m.common.colon} ${m.search.resultChoice[request.results]}`
			});
		}
		if (request.generated) {
			items.push({
				key: 'generated',
				label: m.search.activeGenerated
			});
		}
		return items;
	});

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
		(filtersToggle ?? searchInput)?.focus({ preventScroll: true });
	}

	function searchWholeProject() {
		request.collection = null;
		clearTimeout(timer);
		void run();
		(scopeSelect ?? searchInput)?.focus({ preventScroll: true });
	}

	function hitKey(result: ResultHits, hit: Hit): string {
		return `${result.job_id}/${result.setup_id}/${hit.index}/${hit.term}/${hit.nth}`;
	}

	function open(result: ResultHits, hit: Hit) {
		lastOpened.set(projectId, `hit:${hitKey(result, hit)}`);
		go({
			name: 'review',
			jobId: result.job_id,
			sourceId: result.source_id,
			find: reviewFind(result, hit)
		});
	}

	function openDocument(documentId: string) {
		lastOpened.set(projectId, `doc:${documentId}`);
		go({ name: 'projects', projectId, documentId });
	}

	// The text prepared before the first search, so that it need not wait; a search begun
	// meanwhile carries on from where the preparation got to.
	onMount(() => {
		const returned = kind === 'words' && view ? lastOpened.get(projectId) : undefined;
		if (returned) {
			lastOpened.delete(projectId);
			void tick().then(() => {
				const target = root?.querySelector<HTMLElement>(
					`[data-return-target="${CSS.escape(returned)}"]`
				);
				if (target?.isConnected) {
					target.focus({ preventScroll: true });
					target.scrollIntoView({ block: 'center', inline: 'nearest' });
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

	const resultName = (r: ResultHits) =>
		[m.task[r.task], r.setup_label, r.job_name !== r.setup_label ? r.job_name : null]
			.filter(Boolean)
			.join(' · ');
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
	{#if kind === 'meaning'}
		<MeaningSearch {projectId} {collections} {tags} />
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

		<div class="controls-bar">
			<button
				bind:this={filtersToggle}
				type="button"
				class="btn sm filters-toggle"
				aria-expanded={filtersOpen}
				aria-controls={filtersOpen ? FILTERS_ID : undefined}
				onclick={() => (filtersOpen = !filtersOpen)}
			>
				<Icon name={filtersOpen ? 'expand' : 'chevron'} size={14} />
				<span>{m.search.filters}</span>
				{#if activeFilters.length > 0}
					<span class="filter-count num">({activeFilters.length})</span>
				{/if}
			</button>

			{#if activeFilters.length > 0}
				<ul class="active-filters" aria-label={m.search.activeFilters}>
					{#each activeFilters as item (item.key)}
						<li class="chip active-filter">{item.label}</li>
					{/each}
				</ul>
				<button type="button" class="btn ghost sm" onclick={resetFilters}>
					{m.search.resetFilters}
				</button>
			{:else if collections.length === 0}
				<span class="scope-note muted">
					{m.search.scope}{m.common.colon}
					{m.search.wholeProject}
				</span>
			{/if}
		</div>

		{#if filtersOpen}
			<div id={FILTERS_ID} class="filters-panel" role="group" aria-label={m.search.filters}>
				<div class="table-filters">
					<label class="pick">
						<span>{m.search.mode}</span>
						<select bind:value={request.mode} onchange={refilter}>
							{#each MODES as mode (mode)}
								<option value={mode}>{m.search.modes[mode]}</option>
							{/each}
						</select>
					</label>
					{#if request.mode === 'near'}
						<label class="pick">
							<span>{m.search.near}</span>
							<input
								class="distance num"
								type="number"
								min="0"
								max="100"
								bind:value={request.near}
								onchange={() => {
									request.near = Math.min(Math.max(Math.round(request.near) || 0, 0), 100);
									refilter();
								}}
							/>
							<span>{m.search.nearWords}</span>
						</label>
					{/if}
					{#if tags.length > 0}
						<label class="pick">
							<span>{m.search.tag}</span>
							<select bind:value={request.tag} onchange={refilter}>
								<option value={null}>{m.search.anyTag}</option>
								{#each tags as t (t.name)}
									<option value={t.name}>{t.name}</option>
								{/each}
							</select>
						</label>
					{/if}
					<label class="pick">
						<span>{m.search.task}</span>
						<select bind:value={request.task} onchange={refilter}>
							<option value={null}>{m.search.anyTask}</option>
							{#each tasks as t (t)}
								<option value={t}>{m.task[t]}</option>
							{/each}
						</select>
					</label>
					<label class="pick">
						<span>{m.search.review}</span>
						<select bind:value={request.review} onchange={refilter}>
							{#each REVIEW as r (r)}
								<option value={r}>{m.search.reviewFilter[r]}</option>
							{/each}
						</select>
					</label>
					<label class="pick">
						<span>{m.search.results}</span>
						<select bind:value={request.results} onchange={refilter}>
							<option value="preferred">{m.search.resultChoice.preferred}</option>
							<option value="all">{m.search.resultChoice.all}</option>
						</select>
					</label>
				</div>
				<label class="check">
					<input type="checkbox" bind:checked={request.generated} onchange={refilter} />
					<span>{m.search.generated}</span>
				</label>
			</div>
		{/if}

		<p class="hint muted">
			{request.mode === 'phrase' ? m.search.orHint : m.search.quotesHint}
		</p>
		{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
		{#if request.query.trim() && !ready}<p class="muted">{m.search.tooShort}</p>{/if}
		{#if preparing}
			<div class="preparing" role="status">
				<p class="muted num">{m.search.preparing(preparing.done, preparing.total)}</p>
				<ProgressBar done={preparing.done} total={preparing.total} label={m.search.title} />
			</div>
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
			<div class="summary" class:empty-state={view.matches === 0} aria-live="polite">
				<p class="summary-head num">
					{view.matches === 0
						? m.search.none
						: m.search.matches(view.matches, view.documents_matched)}
				</p>
				{#if view.listed < view.matches}
					<p class="muted">{m.search.listedOnly(view.listed, view.matches)}</p>
				{/if}
				{#if view.ignored.length > 0}
					<p class="muted">{m.search.ignored(view.ignored.join(', '))}</p>
				{/if}
				{#if view.matches === 0}
					<p class="muted">
						{activeFilters.length > 0 ? m.search.noMatchesFiltered : m.search.noMatchesHint}
					</p>
					{#if request.collection !== null}
						<div class="empty-actions">
							<button type="button" class="btn sm" onclick={searchWholeProject}>
								{m.search.searchWholeProject}
							</button>
						</div>
					{/if}
				{/if}
				<ul class="coverage muted num">
					<li>{m.search.coverage(view.coverage.searched, view.coverage.documents)}</li>
					{#if view.coverage.unread > 0}<li>{m.search.unread(view.coverage.unread)}</li>{/if}
					{#if view.coverage.pieces_unread > 0}
						<li>{m.search.piecesUnread(view.coverage.pieces_unread)}</li>
					{/if}
					{#if view.coverage.without_preference > 0}
						<li>{m.search.withoutPreference(view.coverage.without_preference)}</li>
					{/if}
					{#if view.matches === 0}<li>{m.search.absence}</li>{/if}
				</ul>
			</div>

			{#each view.documents as d (d.document_id)}
				<section class="document">
					<h3>
						<button
							type="button"
							class="link"
							data-return-target={`doc:${d.document_id}`}
							onclick={() => openDocument(d.document_id)}
						>
							{d.title}
						</button>
					</h3>
					{#each d.results as r (r.job_id + r.setup_id)}
						<div class="result">
							<p class="result-name">
								<span>{resultName(r)}</span>
								{#if r.preferred}<span class="chip ok">{m.search.preferred}</span>{/if}
								{#if writtenByModel(r)}<span class="chip">{m.search.generatedResult}</span>{/if}
								{#if r.stale}
									<span class="chip warn" title={m.search.staleHint}>{m.search.stale}</span>
								{/if}
							</p>
							<ol class="hits">
								{#each r.hits as h (`${h.index}/${h.term}/${h.nth}`)}
									{@const place = hitPlace(h, m)}
									{@const origin = hitOrigin(h, m)}
									<li>
										<button
											type="button"
											class="hit"
											data-return-target={`hit:${hitKey(r, h)}`}
											aria-label={m.search.open(place)}
											onclick={() => open(r, h)}
										>
											<span class="place num">{place}</span>
											<span class="snippet own-direction">
												{#if origin}<span class="origin">{origin}</span>{/if}
												{h.before}{#each hitWords(h) as w, i (i)}{#if w.found}<mark>
															{w.text}
														</mark>{:else}{w.text}{/if}{/each}{h.after}
											</span>
											<span class="state">
												{#if h.by_hand}<span class="chip hand" title={m.search.writtenByYouHint}>
														{m.search.writtenByYou}
													</span>
												{:else if h.corrected}<span class="chip hand">
														{m.review.corrected}
													</span>{/if}
												{#if h.reviewed}<span class="chip ok">{m.review.reviewed}</span>{/if}
											</span>
										</button>
									</li>
								{/each}
							</ol>
						</div>
					{/each}
				</section>
			{/each}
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
	.controls-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		min-width: 0;
	}
	.filters-toggle {
		gap: var(--space-1);
	}
	.filters-toggle[aria-expanded='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
	}
	.filter-count {
		color: var(--text-muted);
	}
	.active-filters {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
		margin: 0;
		padding: 0;
		list-style: none;
		min-width: 0;
	}
	.active-filter {
		white-space: normal;
		overflow-wrap: anywhere;
		max-width: 100%;
	}
	.scope-note {
		font-size: var(--type-xs);
	}
	.filters-panel {
		display: grid;
		gap: var(--space-3);
		padding: var(--space-3) 0;
		border-top: 1px solid var(--line);
		border-bottom: 1px solid var(--line);
		min-width: 0;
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
	.distance {
		width: 4.5rem;
	}
	.hint {
		max-width: 44rem;
		font-size: var(--type-xs);
	}
	.preparing {
		display: grid;
		gap: var(--space-1);
		max-width: 32rem;
	}
	.check {
		display: inline-flex;
		align-items: flex-start;
		gap: var(--space-2);
		font-size: var(--type-sm);
		color: var(--text-secondary);
		max-width: 44rem;
	}
	.check input {
		margin-top: 0.2rem;
		flex: none;
	}
	.summary {
		display: grid;
		gap: var(--space-1);
	}
	.summary-head,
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
	.empty-actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		padding-top: var(--space-1);
	}
	.coverage {
		margin: 0;
		padding-left: 1.1rem;
		font-size: var(--type-sm);
	}
	.document {
		display: grid;
		gap: var(--space-2);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.document h3 {
		font-size: var(--type-lg);
	}
	.result {
		display: grid;
		gap: var(--space-1);
	}
	.result-name {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.hits {
		display: grid;
		gap: 1px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.hit {
		display: grid;
		grid-template-columns: 6.5rem minmax(0, 1fr) auto;
		gap: var(--space-3);
		align-items: baseline;
		width: 100%;
		padding: var(--space-2);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		text-align: left;
		cursor: pointer;
	}
	.hit:hover,
	.hit:focus-visible {
		background: var(--wash);
		color: var(--text-bright);
	}
	.place {
		color: var(--text-muted);
		white-space: nowrap;
	}
	.snippet {
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.origin {
		margin-right: var(--space-2);
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	/* Found words in ink on grey, as the review's search marks them. */
	mark {
		padding: 0 0.1em;
		border-radius: 2px;
		background: var(--found);
		color: var(--text-bright);
		font-weight: 600;
	}
	.state {
		display: flex;
		gap: var(--space-1);
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font: inherit;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
	}
	.link:hover {
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
	.rebuild {
		font-size: var(--type-xs);
		max-width: 44rem;
	}
	.rebuild summary {
		cursor: pointer;
		width: fit-content;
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
		.hit {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
