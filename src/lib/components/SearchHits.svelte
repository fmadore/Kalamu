<script lang="ts">
	// What a project's word search found: how many matches and in what it looked, then each
	// document's matches by reading, each opening its review where it stands.
	import type { Hit } from '#lib/bindings/Hit.js';
	import type { ResultHits } from '#lib/bindings/ResultHits.js';
	import type { SearchView } from '#lib/bindings/SearchView.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { hitOrigin, hitPlace, hitWords, reviewFind, writtenByModel } from '#lib/projectSearch.js';

	let {
		projectId,
		view,
		filtered,
		inCollection,
		onwhole,
		ontimeline,
		onopen
	}: {
		projectId: string;
		view: SearchView;
		/** Filters beyond the words and the collection are in use. */
		filtered: boolean;
		/** Only a collection was searched. */
		inCollection: boolean;
		onwhole: () => void;
		/** The documents found are asked for on the timeline. */
		ontimeline: () => void;
		/** A match or a document is about to open: the target Back returns the focus to. */
		onopen: (target: string) => void;
	} = $props();
	const m = messages();

	function hitKey(result: ResultHits, hit: Hit): string {
		return `${result.job_id}/${result.setup_id}/${hit.index}/${hit.term}/${hit.nth}`;
	}

	function open(result: ResultHits, hit: Hit) {
		onopen(`hit:${hitKey(result, hit)}`);
		go({
			name: 'review',
			jobId: result.job_id,
			sourceId: result.source_id,
			find: reviewFind(result, hit)
		});
	}

	function openDocument(documentId: string) {
		onopen(`doc:${documentId}`);
		go({ name: 'projects', projectId, documentId });
	}

	const resultName = (r: ResultHits) =>
		[m.task[r.task], r.setup_label, r.job_name !== r.setup_label ? r.job_name : null]
			.filter(Boolean)
			.join(' · ');
</script>

<div class={['summary', { 'empty-state': view.matches === 0 }]} aria-live="polite">
	<p class="summary-head num">
		{view.matches === 0 ? m.search.none : m.search.matches(view.matches, view.documents_matched)}
	</p>
	{#if view.listed < view.matches}
		<p class="muted">{m.search.listedOnly(view.listed, view.matches)}</p>
	{/if}
	{#if view.ignored.length > 0}
		<p class="muted">{m.search.ignored(view.ignored.join(', '))}</p>
	{/if}
	<!-- Only when every document found is listed: a part of them would draw a wrong timeline. -->
	{#if view.matches > 0 && view.documents.length === view.documents_matched}
		<p><button type="button" class="btn sm" onclick={ontimeline}>{m.timeline.show}</button></p>
	{/if}
	{#if view.matches === 0}
		<p class="muted">
			{filtered ? m.search.noMatchesFiltered : m.search.noMatchesHint}
		</p>
		{#if inCollection}
			<div class="empty-actions">
				<button type="button" class="btn sm" onclick={onwhole}>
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
						{const place = $derived(hitPlace(h, m))}
						{const origin = $derived(hitOrigin(h, m))}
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

<style>
	.summary {
		display: grid;
		gap: var(--space-1);
	}
	.summary-head {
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
	@media (max-width: 640px) {
		.hit {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
