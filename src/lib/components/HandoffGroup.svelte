<script lang="ts">
	// One list of a reviewed selection: the documents one thing becomes of (to be read, kept but
	// not readable, undecided…), each with the researcher's decision and whose it is, what a model
	// answered, and what is read of it. It opens on request and is drawn a page at a time. In a
	// selection being prepared, an undecided document is kept or set aside from here, and a
	// reading chosen for one read several times; the record of one that went on changes nothing.
	import type { Snippet } from 'svelte';
	import MoreRows from './MoreRows.svelte';
	import type { HandoffDocument } from '#lib/bindings/HandoffDocument.js';
	import type { HandoffQuestion } from '#lib/bindings/HandoffQuestion.js';
	import type { InputFrom } from '#lib/bindings/InputFrom.js';
	import {
		answerWords,
		decisionWords,
		fromWords,
		missingWords,
		readingModel,
		type Group,
		type Mark
	} from '#lib/handoff.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { Paging } from '#lib/paging.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let {
		projectId,
		group,
		of,
		question = null,
		held,
		marks = new Map(),
		then = false,
		open = $bindable(false),
		busy = false,
		ondecide,
		onread,
		above
	}: {
		projectId: string;
		group: Group;
		/** Its documents, in the order shown. */
		of: HandoffDocument[];
		/** The question whose answers are shown beside the decisions, when there is one. */
		question?: HandoffQuestion | null;
		/** The documents the project still holds: one deleted since is named, not opened. */
		held: ReadonlySet<string>;
		/** How those to be read differ from the last selection given to the same pipeline. */
		marks?: ReadonlyMap<string, Mark>;
		/** The record of a selection that went on, rather than one being prepared. */
		then?: boolean;
		open?: boolean;
		busy?: boolean;
		/** Keeps or sets aside the undecided document drawn at `at`. */
		ondecide?: (d: HandoffDocument, decision: 'keep' | 'set_aside', at: number) => void;
		/** Chooses the reading a document read several times goes on with, drawn at `at`. */
		onread?: (d: HandoffDocument, reading: InputFrom, at: number) => void;
		/** Under the list's name, before its table. */
		above?: Snippet;
	} = $props();
	const m = messages();
	const t = m.handoff;

	const paging = new Paging();
	const drawn = $derived(paging.of(of));
	let table = $state<HTMLElement | null>(null);

	const title = $derived(then ? t.groupsThen[group] : t.groups[group]);
	const hint = $derived(then ? '' : t.hints[group]);
	/** What is read of it is said of those kept; the others are read of nothing. */
	const reads = $derived(!['undecided', 'set_aside'].includes(group));
	const deciding = $derived(group === 'undecided' && !!ondecide);
</script>

<details class="group" data-group={group} bind:open>
	<summary>
		<span>{title}</span><span class="num">{of.length}</span>
	</summary>
	{#if open}
		<div class="inside">
			{#if hint}<p class="hint">{hint}</p>{/if}
			{@render above?.()}
			<table class="data-table" bind:this={table} aria-label={title} aria-rowcount={of.length + 1}>
				<thead>
					<tr>
						<th scope="col">{t.columns.document}</th>
						<th scope="col">{t.columns.decision}</th>
						{#if question}<th scope="col">{t.columns.answer}</th>{/if}
						{#if reads}<th scope="col" class="input">{t.columns.input}</th>{/if}
					</tr>
				</thead>
				<tbody>
					{#each drawn as d, i (d.document_id)}
						{const outcome = $derived(d.outcome)}
						{const mark = $derived(marks.get(d.document_id))}
						<tr data-row={i} aria-rowindex={i + 2}>
							<td>
								{#if held.has(d.document_id)}
									<button
										type="button"
										class="link"
										dir="auto"
										onclick={() => go({ name: 'projects', projectId, documentId: d.document_id })}
									>
										{d.title}
									</button>
								{:else}
									<span dir="auto">{d.title}</span>
								{/if}
							</td>
							<td>
								{#if d.decision}<span>{decisionWords(d, m)}</span>{/if}
								{#if deciding}
									<span class="decide">
										<button
											type="button"
											class="btn sm"
											disabled={busy}
											aria-label={m.screening.keepThis(d.title)}
											onclick={() => ondecide?.(d, 'keep', i)}
										>
											{m.screening.keep}
										</button>
										<button
											type="button"
											class="btn sm"
											disabled={busy}
											aria-label={m.screening.setAsideThis(d.title)}
											onclick={() => ondecide?.(d, 'set_aside', i)}
										>
											{m.screening.setAside}
										</button>
									</span>
								{/if}
							</td>
							{#if question}
								<td>
									<div class="what">
										<span
											class={{ muted: d.asked?.kind !== 'answer' && d.asked?.kind !== 'decision' }}
										>
											{answerWords(d, question, m)}
										</span>
										{#if d.changed}
											<span class="chip warn" title={t.changedHint}>{t.changed}</span>
										{/if}
									</div>
								</td>
							{/if}
							{#if reads}
								<td>
									{#if outcome.kind === 'reads' || outcome.kind === 'read_before'}
										{const missing = $derived(missingWords(outcome.input, m))}
										<div class="what">
											<span dir="auto">{fromWords(outcome.input.from, app.catalog, m)}</span>
											{#if missing}<span class="chip warn">{missing}</span>{/if}
											{#if mark}<span class="chip">{t.mark[mark]}</span>{/if}
										</div>
										{#if outcome.kind === 'read_before' && outcome.waiting}
											<span class="note">
												{t.waiting}
												<button
													type="button"
													class="link"
													onclick={() => go({ name: 'jobs', jobId: outcome.job_id })}
												>
													{t.openWaiting}
												</button>
											</span>
										{/if}
									{:else if outcome.kind === 'no_reading_chosen'}
										<ul class="readings">
											{#each outcome.readings as r, at (at)}
												{#if r.kind === 'reading'}
													<li>
														<span dir="auto">{fromWords(r, app.catalog, m)}</span>
														{#if onread}
															<button
																type="button"
																class="btn sm"
																disabled={busy}
																aria-label={t.useReadingOf(
																	r.job_name,
																	readingModel(r.model, app.catalog, m),
																	d.title
																)}
																onclick={() => onread?.(d, r, i)}
															>
																{t.useReading}
															</button>
														{/if}
													</li>
												{/if}
											{/each}
										</ul>
									{:else if outcome.kind === 'cannot_read'}
										<span>{t.why[outcome.why]}</span>
									{/if}
								</td>
							{/if}
						</tr>
					{/each}
				</tbody>
			</table>
			<MoreRows {paging} total={of.length} {table} />
		</div>
	{/if}
</details>

<style>
	.group {
		border-bottom: 1px solid var(--line);
	}
	summary {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		min-height: var(--control-md);
		cursor: pointer;
		color: var(--text-bright);
		font-size: var(--type-sm);
	}
	summary .num {
		color: var(--text-muted);
	}
	.inside {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
		padding-bottom: var(--space-4);
	}
	td .link {
		text-align: start;
		overflow-wrap: anywhere;
	}
	/* A title keeps its words together where the readings beside it are long. */
	th:first-child {
		min-width: 9rem;
	}
	.what {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
	}
	/* The decision given here stands on its own line under the two that contradict each other. */
	.decide {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
	}
	/* Where a narrow window shares the width between the columns, this one holds a button. */
	@media (max-width: 820px) {
		.input {
			width: 34%;
		}
	}
	.chip {
		white-space: normal;
	}
	.note {
		display: block;
		color: var(--text-secondary);
	}
	.readings {
		display: grid;
		gap: var(--space-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.readings li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2);
	}
</style>
