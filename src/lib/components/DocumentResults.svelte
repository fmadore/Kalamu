<script lang="ts">
	// Every result read from one document across jobs, task by task, each opening its review,
	// marked preferred or taken off the document.
	import Icon from './Icon.svelte';
	import Missing from './Missing.svelte';
	import UseTextMenu from './UseTextMenu.svelte';
	import type { DocumentResult } from '#lib/bindings/DocumentResult.js';
	import type { InputKind } from '#lib/bindings/InputKind.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { fileToldApart, resultKey } from '#lib/documentReading.js';
	import { formatDateTime, formatUsd, messages } from '#lib/i18n/index.js';
	import { shownModel } from '#lib/importedWords.js';
	import { go } from '#lib/nav.svelte.js';
	import { rulesFor } from '#lib/newJob.js';
	import { shownReading } from '#lib/shownTask.js';
	import { app } from '#lib/state.svelte.js';

	let {
		results,
		kind,
		project,
		heading = $bindable(null),
		onopen,
		onprefer,
		ondetach,
		onerror
	}: {
		results: DocumentResult[];
		/** What the document is. */
		kind: InputKind;
		project: { id: string; name: string };
		/** The section's heading, which the bar over it brings into view. */
		heading?: HTMLHeadingElement | null;
		onopen: (result: DocumentResult) => void;
		onprefer: (result: DocumentResult) => void;
		ondetach: (result: DocumentResult) => void;
		onerror: (message: string | null) => void;
	} = $props();

	const m = messages();

	const byTask = $derived.by(() => {
		const groups = new Map<Task, DocumentResult[]>();
		for (const r of results) {
			groups.set(r.task, [...(groups.get(r.task) ?? []), r]);
		}
		return [...groups.entries()];
	});
</script>

<section class="card block" aria-labelledby="results-title">
	<h2 id="results-title" bind:this={heading}>{m.projects.document.results}</h2>
	{#if byTask.length === 0}
		<p class="muted">{m.projects.document.noResults}</p>
	{/if}
	{#each byTask as [task, read] (task)}
		{const shown = $derived(shownReading(task, kind))}
		{const isDecision = $derived(task === 'quick_decision')}
		<div class="task">
			<h3><Icon name={shown} size={14} />{m.task[shown]}</h3>
			<!-- In a window narrowed (or zoomed) past its columns, the table scrolls in its
			     own frame rather than push the page sideways. -->
			<div class="results-frame">
				<table class="data-table">
					<thead>
						<tr>
							<th>{m.projects.document.job}</th>
							<th>{m.projects.document.setup}</th>
							<th>{m.projects.document.progress}</th>
							{#if !isDecision}
								<th>{m.projects.document.reviewed}</th>
							{/if}
							<th>{m.projects.document.cost}</th>
							{#if !isDecision}
								<th><span class="sr-only">{m.projects.document.preferred}</span></th>
							{/if}
							<th>
								<span class="sr-only">
									{isDecision ? m.projects.document.openDecision : m.projects.document.open}
								</span>
							</th>
						</tr>
					</thead>
					<tbody>
						{#each read as r (resultKey(r))}
							{const file = $derived(fileToldApart(r, read))}
							<tr class={{ preferred: !isDecision && r.preferred }}>
								<td>
									<span class="job">{r.job_name}</span>
									{#if file}<span class="file muted caption">{file}</span>{/if}
									<span class="muted caption num">
										{formatDateTime(r.created_at)} · {m.status[r.job_status]}
									</span>
								</td>
								<td class="mono caption">{shownModel(r.model, m)}</td>
								<td class="num">
									{m.projects.document.pieces(r.finished, r.pieces, r.failed)}
								</td>
								{#if !isDecision}
									<td class="num">
										{m.projects.document.reviewedCount(r.reviewed, r.pieces, r.corrected)}
									</td>
								{/if}
								<td class="num">
									{#if r.cost_usd !== null}{formatUsd(r.cost_usd)}{:else}<Missing />{/if}
								</td>
								{#if !isDecision}
									<td>
										<button
											class="btn ghost sm"
											aria-pressed={r.preferred}
											title={m.projects.document.preferHint}
											onclick={() => onprefer(r)}
										>
											<Icon name="star" size={14} filled={r.preferred} />{r.preferred
												? m.projects.document.preferred
												: m.projects.document.prefer}
										</button>
									</td>
								{/if}
								<td class="open">
									<button class="btn sm" onclick={() => onopen(r)}>
										{isDecision ? m.projects.document.openDecision : m.projects.document.open}
									</button>
									<button
										class="btn ghost sm"
										onclick={() => go({ name: 'jobs', jobId: r.job_id })}
									>
										{m.projects.document.openJob}
									</button>
									{#if rulesFor(app.rules, r.task).yields_text && r.finished > 0}
										<UseTextMenu
											small
											jobId={r.job_id}
											setupId={r.setup_id}
											sourceId={r.source_id}
											task={r.task}
											{project}
											{onerror}
										/>
									{/if}
									<button
										class="btn ghost sm icon"
										aria-label={m.projects.document.detach}
										title={m.projects.document.detach}
										onclick={() => ondetach(r)}
									>
										<Icon name="unlink" size={14} />
									</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</div>
	{/each}
</section>

<style>
	.block {
		gap: var(--space-2);
		padding-top: var(--space-4);
	}
	.task {
		display: grid;
		gap: var(--space-2);
		margin-top: var(--space-2);
	}
	.task h3 {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	.job {
		display: block;
		color: var(--text-bright);
		font-weight: 500;
	}
	.file {
		display: block;
		overflow-wrap: anywhere;
	}
	tr.preferred td {
		background: var(--wash);
	}
	/* The result's actions: on one line when the pane allows, else wrapping between buttons
	   rather than widening the table past the pane. */
	.open {
		line-height: 2.25;
	}
	.results-frame {
		overflow-x: auto;
	}
</style>
