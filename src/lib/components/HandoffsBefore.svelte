<script lang="ts">
	// The reviewed selections of a project that went on: when, how many documents and to which
	// pipeline, how many stayed, the job made of each, and on request every document as it stood
	// then, whatever was decided since. Each is exported as a manifest a colleague can check
	// against the job (`export_handoff`).
	import { tick, untrack } from 'svelte';
	import HandoffGroup from './HandoffGroup.svelte';
	import Icon from './Icon.svelte';
	import type { Handoff } from '#lib/bindings/Handoff.js';
	import type { HandoffSummary } from '#lib/bindings/HandoffSummary.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickJsonSave, tableExported } from '#lib/dialogs.js';
	import { grouped, pipelineWords, questionWords } from '#lib/handoff.js';
	import { formatDateTime, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		projectId,
		before,
		held,
		jobs,
		opening
	}: {
		projectId: string;
		/** The last one first. */
		before: HandoffSummary[];
		/** The documents the project still holds. */
		held: ReadonlySet<string>;
		/** The project's jobs: one deleted since is said to be, not opened. */
		jobs: string[];
		/** The one to open with, asked for from the page of its job. */
		opening?: string;
	} = $props();
	const m = messages();
	const t = m.handoff;
	const action = new Action();

	/** The one whose documents are shown, and them once read. */
	let shownId = $state<string | null>(null);
	let shown = $state.raw<Handoff | null>(null);
	let list = $state<HTMLElement | null>(null);

	async function toggle(id: string) {
		if (shownId === id) {
			shownId = null;
			return;
		}
		shownId = id;
		shown = null;
		await action.run(async () => {
			const read = await api.handoff(id);
			if (shownId === id) shown = read;
		});
		if (action.error) shownId = null;
	}

	// Asked for from its job's page, it opens in view.
	$effect(() => {
		const id = opening;
		if (!id || !before.some((s) => s.id === id)) return;
		untrack(() => {
			if (shownId === id) return;
			void toggle(id).then(async () => {
				await tick();
				list
					?.querySelector(`[data-handoff="${CSS.escape(id)}"]`)
					?.scrollIntoView({ block: 'start' });
			});
		});
	});

	const exportIt = (s: HandoffSummary) =>
		action.run(async () => {
			const path = await pickJsonSave(t.fileName(s.job_name));
			// The workbook and the CSV go beside the JSON: in the Mac App Store's build, its folder
			// is asked for.
			if (!path || !(await askForFolders([path]))) return;
			toast(tableExported(t.exported, await api.exportHandoff(s.id, path)));
		});
</script>

<section class="before" aria-labelledby="handoffs-before">
	<h3 id="handoffs-before">{t.before}</h3>
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}
	{#if before.length === 0}
		<p class="muted">{t.beforeNone}</p>
	{:else}
		<ul bind:this={list}>
			{#each before as s (s.id)}
				{const behind = $derived(s.counts.not_chosen + s.counts.cannot_read)}
				<li data-handoff={s.id}>
					<div class="line">
						<div class="said">
							<span class="when num">{formatDateTime(s.approved_at)}</span>
							<strong dir="auto">
								{t.went(s.counts.reads, s.pipeline_name)}{#if s.collection}{' '}{t.of(
										s.collection.name
									)}{/if}{#if s.named}{' '}{t.chosenBefore(s.counts.reads)}{/if}
							</strong>
							<span class="muted">
								{t.left(
									behind,
									s.counts.set_aside,
									s.counts.undecided
								)}{#if s.counts.read_before > 0}{' '}·
									{t.readBefore(s.counts.read_before)}{/if}
							</span>
						</div>
						<div class="actions">
							{#if jobs.includes(s.job_id)}
								<button
									type="button"
									class="btn sm"
									onclick={() => go({ name: 'jobs', jobId: s.job_id })}
								>
									{t.job(s.job_name)}
								</button>
							{:else}
								<span class="muted">{t.jobGone}</span>
							{/if}
							<button
								type="button"
								class="btn sm"
								aria-expanded={shownId === s.id}
								onclick={() => void toggle(s.id)}
							>
								{shownId === s.id ? t.hide : t.show}
							</button>
							<button
								type="button"
								class="btn sm"
								title={t.exportHint}
								disabled={action.busy}
								onclick={() => void exportIt(s)}
							>
								<Icon name="download" size={14} />{t.export}
							</button>
						</div>
					</div>
					{#if shownId === s.id && shown}
						<div class="record">
							<p class="muted">{pipelineWords(shown.pipeline, app.catalog, m)}</p>
							{#if shown.question}
								<p class="muted" dir="auto">
									{t.question}{m.common.colon}
									{questionWords(shown.question, app.catalog, m)}
								</p>
							{/if}
							{#each grouped(shown.documents) as g (g.group)}
								<HandoffGroup {projectId} {...g} question={shown.question} {held} then />
							{/each}
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.before {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	h3 {
		margin: 0;
		font-size: var(--type-md);
	}
	ul {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		padding: var(--space-3) 0;
		border-bottom: 1px solid var(--line-soft);
	}
	.line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-4);
	}
	.said {
		display: grid;
		gap: var(--space-1);
		flex: 1 1 18rem;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.when {
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	.record {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-1);
		padding-inline-start: var(--space-4);
		border-inline-start: 1px solid var(--line);
	}
	.record p {
		margin: 0;
		font-size: var(--type-sm);
	}
</style>
