<script lang="ts">
	// A quick decision's answers on its job's page: one row per file, a column per question,
	// sorted by a click (or Enter, Space) on a header. A row opens each page's own answers, with
	// every option's or level's probability. Every number is the engine's (`decision_table`);
	// this sorts the rows and writes the numbers in the interface's language. A box of thousands
	// of files is drawn a page at a time (#584).
	import DecisionPieces from './DecisionPieces.svelte';
	import Icon from './Icon.svelte';
	import MoreRows from './MoreRows.svelte';
	import type { Question } from '#lib/bindings/Question.js';
	import type { SetupDecisions } from '#lib/bindings/SetupDecisions.js';
	import type { SourceDecisions } from '#lib/bindings/SourceDecisions.js';
	import {
		answerOf,
		ariaSort,
		nextSorting,
		pieceName,
		saidWords,
		severalPieces,
		sortRows,
		unreadPieces,
		type SortKey,
		type Sorting
	} from '#lib/decisionTable.js';
	import { messages } from '#lib/i18n/index.js';
	import { Paging, rowPlaces } from '#lib/paging.svelte.js';

	let { setup, several }: { setup: SetupDecisions; several: boolean } = $props();
	const m = messages();
	const t = m.decisions;
	const tag = m.locale.tag;

	let sorting = $state<Sorting | null>(null);
	let open = $state(new Set<string>());
	// Every file is sorted, drawn or not, and a row opened stays open wherever it then stands.
	const rows = $derived(sortRows(setup.sources, setup.questions, sorting));
	const paging = new Paging();
	const drawn = $derived(paging.of(rows));
	const places = $derived(rowPlaces(rows, (row) => open.has(rowId(row))));
	let table = $state<HTMLTableElement | null>(null);

	const FILE: SortKey = { by: 'file' };
	const byQuestion = (q: Question): SortKey => ({ by: 'question', key: q.key });

	/** Sorts by `key`, or the other way when it already does, from the first page again. */
	function sortBy(key: SortKey) {
		sorting = nextSorting(sorting, key);
		paging.reset();
	}

	function toggle(id: string) {
		const next = new Set(open);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		open = next;
	}

	/** A question's heading: the question as it was asked. */
	const heading = (q: Question) => q.instructions;
	const rowId = (row: SourceDecisions) => `${setup.setup_id}-${row.source_id}`;
</script>

{#snippet arrow(sort: 'ascending' | 'descending' | 'none')}
	{#if sort !== 'none'}<Icon name={sort === 'ascending' ? 'up' : 'down'} size={12} />{/if}
{/snippet}

<section class="decisions" aria-labelledby="decisions-{setup.setup_id}">
	<h2 id="decisions-{setup.setup_id}">{several ? t.setupOf(setup.label) : t.title}</h2>
	<p class="about">{t.about}</p>
	{#if setup.sources.length === 0}
		<p class="muted">{t.none}</p>
	{:else}
		<div class="frame">
			<table bind:this={table} aria-rowcount={places.count}>
				<thead>
					<tr aria-rowindex={1}>
						<th scope="col" aria-sort={ariaSort(sorting, FILE)}>
							<button class="sort" onclick={() => sortBy(FILE)}>
								{t.file}{@render arrow(ariaSort(sorting, FILE))}
							</button>
						</th>
						{#each setup.questions as q (q.key)}
							{const key = $derived(byQuestion(q))}
							<th scope="col" aria-sort={ariaSort(sorting, key)}>
								<button class="sort" onclick={() => sortBy(key)}>
									{heading(q)}{@render arrow(ariaSort(sorting, key))}
								</button>
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each drawn as row, i (row.source_id)}
						{const id = $derived(rowId(row))}
						{const unread = $derived(unreadPieces(row))}
						{const isOpen = $derived(open.has(id))}
						<tr class={{ open: isOpen }} data-row={i} aria-rowindex={places.at[i]}>
							<th scope="row">
								<button
									class="file"
									aria-expanded={isOpen}
									aria-controls="pieces-{id}"
									aria-label={isOpen ? t.hide(row.file_name) : t.show(row.file_name)}
									onclick={() => toggle(id)}
								>
									<Icon name={isOpen ? 'expand' : 'chevron'} size={12} />
									<span class="mono">{row.file_name}</span>
								</button>
								{#if unread.blocked > 0}
									<span class="chip danger">{t.blockedCount(unread.blocked)}</span>
								{/if}
								{#if unread.failed > 0}
									<span class="chip danger">{t.failedCount(unread.failed)}</span>
								{/if}
							</th>
							{#each setup.questions as q (q.key)}
								{const read = $derived(answerOf(row, q.key))}
								<td>
									{#if read?.said}
										{const w = $derived(saidWords(read.said, t, tag))}
										<span class="answer">{w.answer}</span>
										<span class="sure mono">{w.sure}</span>
										{#if read.piece && severalPieces(row)}
											<span class="where">({pieceName(read.piece, t)})</span>
										{/if}
										{#if w.more}<span class="where">{w.more}</span>{/if}
									{:else}
										<span class="muted">{t.notAnswered}</span>
									{/if}
								</td>
							{/each}
						</tr>
						{#if isOpen}
							<tr class="pieces" id="pieces-{id}" aria-rowindex={places.at[i] + 1}>
								<td colspan={setup.questions.length + 1}>
									<DecisionPieces {row} questions={setup.questions} />
								</td>
							</tr>
						{/if}
					{/each}
				</tbody>
			</table>
		</div>
		<MoreRows {paging} total={rows.length} {table} />
	{/if}
</section>

<style>
	.decisions {
		display: grid;
		gap: var(--space-3);
	}
	.about {
		margin: 0;
		max-width: 60rem;
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	/* Scrolls sideways on a narrow window rather than squeezing the answers. */
	.frame {
		overflow-x: auto;
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--type-sm);
	}
	th,
	td {
		padding: var(--space-2) var(--space-3);
		text-align: left;
		vertical-align: top;
	}
	thead th {
		font-size: var(--type-xs);
		font-weight: 500;
		color: var(--text-muted);
		border-bottom: 1px solid var(--line);
		min-width: 8rem;
	}
	tbody > tr:not(:first-child) > * {
		border-top: 1px solid var(--line-soft);
	}
	tbody th {
		font-weight: 400;
		color: var(--text-bright);
	}
	.sort,
	.file {
		display: inline-flex;
		gap: var(--space-1);
		align-items: center;
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
		font: inherit;
		cursor: pointer;
		text-align: left;
	}
	.file {
		overflow-wrap: anywhere;
	}
	.answer {
		color: var(--text-bright);
		font-weight: 500;
	}
	.sure {
		margin-left: var(--space-1);
	}
	.where {
		display: block;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.chip {
		margin-left: var(--space-2);
	}
	.pieces > td {
		padding: 0 var(--space-3) var(--space-3) var(--space-6);
		background: var(--surface-2);
	}
</style>
