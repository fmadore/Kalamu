<script lang="ts">
	// A quick decision's answers on its job's page: one row per file, a column per question,
	// sorted by a click (or Enter, Space) on a header. A row opens each page's own answers, with
	// every option's or level's probability. Every number is the engine's (`decision_table`);
	// this sorts the rows and writes the numbers in the interface's language.
	import Icon from './Icon.svelte';
	import type { PieceRef } from '#lib/bindings/PieceRef.js';
	import type { Question } from '#lib/bindings/Question.js';
	import type { Said } from '#lib/bindings/Said.js';
	import type { SetupDecisions } from '#lib/bindings/SetupDecisions.js';
	import type { SourceDecisions } from '#lib/bindings/SourceDecisions.js';
	import {
		answerOf,
		ariaSort,
		meanLevel,
		nextSorting,
		probability,
		severalPieces,
		sortRows,
		unreadPieces,
		type SortKey,
		type Sorting
	} from '#lib/decisionTable.js';
	import { failureText } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';

	let { setup, several }: { setup: SetupDecisions; several: boolean } = $props();
	const m = messages();
	const t = m.decisions;
	const tag = m.locale.tag;

	let sorting = $state<Sorting | null>(null);
	let open = $state(new Set<string>());
	const rows = $derived(sortRows(setup.sources, setup.questions, sorting));

	const FILE: SortKey = { by: 'file' };
	const byQuestion = (q: Question): SortKey => ({ by: 'question', key: q.key });

	function toggle(id: string) {
		const next = new Set(open);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		open = next;
	}

	function pieceName(piece: PieceRef): string {
		switch (piece.kind) {
			case 'page':
				return piece.half ? t.pageHalf(piece.number, t.halves[piece.half]) : t.page(piece.number);
			case 'passage':
				return t.passage(piece.number);
			case 'segment':
				return t.passage(piece.index + 1);
			case 'turns':
				return t.passage(piece.number);
			case 'whole':
				return t.whole;
		}
	}

	/** The answer in words: the answer itself, then how sure. */
	function said(s: Said): { answer: string; sure: string; more?: string } {
		switch (s.type) {
			case 'yes_no':
				return { answer: s.answer ? t.yes : t.no, sure: probability(s.sure, tag) };
			case 'choice':
				return { answer: s.option, sure: probability(s.probability, tag) };
			case 'scale':
				return {
					answer: s.description,
					sure: probability(s.probability, tag),
					more: t.meanLevel(meanLevel(s.mean, tag))
				};
		}
	}

	/** Every option's or level's probability, for a page's own answer. */
	function spread(s: Said, q: Question | undefined): string {
		switch (s.type) {
			case 'yes_no':
				return `${t.yes} ${probability(s.yes, tag)} · ${t.no} ${probability(1 - s.yes, tag)}`;
			case 'choice':
				return s.options.map((o) => `${o.option} ${probability(o.probability, tag)}`).join(' · ');
			case 'scale': {
				const levels = q?.kind.type === 'scale' ? q.kind.levels : [];
				return s.levels.map((p, i) => `${levels[i] ?? i + 1} ${probability(p, tag)}`).join(' · ');
			}
		}
	}

	const questionOf = (key: string) => setup.questions.find((q) => q.key === key);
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
			<table>
				<thead>
					<tr>
						<th scope="col" aria-sort={ariaSort(sorting, FILE)}>
							<button class="sort" onclick={() => (sorting = nextSorting(sorting, FILE))}>
								{t.file}{@render arrow(ariaSort(sorting, FILE))}
							</button>
						</th>
						{#each setup.questions as q (q.key)}
							{@const key = byQuestion(q)}
							<th scope="col" aria-sort={ariaSort(sorting, key)}>
								<button class="sort" onclick={() => (sorting = nextSorting(sorting, key))}>
									{heading(q)}{@render arrow(ariaSort(sorting, key))}
								</button>
							</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each rows as row (row.source_id)}
						{@const id = rowId(row)}
						{@const unread = unreadPieces(row)}
						{@const isOpen = open.has(id)}
						<tr class:open={isOpen}>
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
								{@const read = answerOf(row, q.key)}
								<td>
									{#if read?.said}
										{@const w = said(read.said)}
										<span class="answer">{w.answer}</span>
										<span class="sure mono">{w.sure}</span>
										{#if read.piece && severalPieces(row)}
											<span class="where">({pieceName(read.piece)})</span>
										{/if}
										{#if w.more}<span class="where">{w.more}</span>{/if}
									{:else}
										<span class="muted">{t.notAnswered}</span>
									{/if}
								</td>
							{/each}
						</tr>
						{#if isOpen}
							<tr class="pieces" id="pieces-{id}">
								<td colspan={setup.questions.length + 1}>
									<table aria-label={t.pieces(row.file_name)}>
										<thead>
											<tr>
												<th scope="col">{t.piece}</th>
												{#each setup.questions as q (q.key)}
													<th scope="col">{heading(q)}</th>
												{/each}
											</tr>
										</thead>
										<tbody>
											{#each row.read.pieces as p (p.index)}
												<tr>
													<th scope="row">
														{pieceName(p.piece)}
														{#if p.standing !== 'read'}
															<span class="chip" class:danger={p.standing !== 'waiting'}>
																{t.standing[p.standing]}
															</span>
														{/if}
														{#if p.error || p.reason}
															<p class="err">{failureText(p.error, p.reason, m)}</p>
														{/if}
													</th>
													{#each setup.questions as q (q.key)}
														{@const own = p.answers.find((a) => a.key === q.key)?.said}
														<td>
															{#if own}
																{@const w = said(own)}
																<span class="answer">{w.answer}</span>
																<span class="sure mono">{w.sure}</span>
																<span class="spread">{spread(own, questionOf(q.key))}</span>
															{/if}
														</td>
													{/each}
												</tr>
											{/each}
										</tbody>
									</table>
								</td>
							</tr>
						{/if}
					{/each}
				</tbody>
			</table>
		</div>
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
	.where,
	.spread {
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
	.err {
		margin: var(--space-1) 0 0;
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
</style>
