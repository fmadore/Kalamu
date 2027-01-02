<script lang="ts">
	// Opt-in pre-export register checks (#678) on a records job's page: choose or edit a named
	// check set, preview column mapping and original vs joined row counts, run locally and attach,
	// inspect broken rules apart from incomplete input, record acknowledgements/deferrals, jump to
	// any flagged page, and export exceptions alongside the normal table.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import RegisterCheckEditor from './RegisterCheckEditor.svelte';
	import RegisterFindingList from './RegisterFindingList.svelte';
	import type { CheckPreview } from '#lib/bindings/CheckPreview.js';
	import type { CheckRowRef } from '#lib/bindings/CheckRowRef.js';
	import type { FindingDecisionKind } from '#lib/bindings/FindingDecisionKind.js';
	import type { Job } from '#lib/bindings/Job.js';
	import type { RegisterCheckReport } from '#lib/bindings/RegisterCheckReport.js';
	import type { RegisterCheckSet } from '#lib/bindings/RegisterCheckSet.js';
	import { Action } from '#lib/action.svelte.js';
	import { coalesced } from '#lib/coalesced.js';
	import { askForFolders, pickJsonSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { columnsOf } from '#lib/records.js';
	import { registerChecksApi } from '#lib/tauriRegisterChecks.js';

	let {
		job,
		finished,
		written
	}: {
		job: Job;
		finished: number;
		written: number;
	} = $props();

	const m = messages();
	const rc = m.registerChecks;
	const action = new Action();

	const setup = $derived(job.setups[0]);
	const columns = $derived(columnsOf(setup?.prompt.schema));
	const pageBeforeAvailable = $derived(setup?.options.page_before ?? false);

	let savedSets = $state.raw<RegisterCheckSet[]>([]);
	let chosenSetId = $state('');
	let report = $state.raw<RegisterCheckReport | null>(null);
	let preview = $state.raw<CheckPreview | null>(null);
	let editing = $state<RegisterCheckSet | null>(null);
	let filter = $state<'open' | 'all' | 'broken' | 'incomplete'>('open');
	let savedPath = $state<string | null>(null);

	const selectedSet = $derived(savedSets.find((s) => s.id === chosenSetId) ?? null);

	const loader = coalesced(async () => {
		if (!setup) return;
		try {
			const [sets, current] = await Promise.all([
				registerChecksApi.listSets(),
				registerChecksApi.report(job.id, setup.id)
			]);
			savedSets = sets;
			report = current;
			if (current && !chosenSetId) chosenSetId = current.check_set.id;
		} catch (e) {
			action.fail(e);
		}
	});

	$effect(() => {
		void [job.id, setup?.id, finished, written];
		loader.ask();
	});
	onMount(() => () => loader.end());

	const visibleFindings = $derived.by(() => {
		const list = report?.findings ?? [];
		switch (filter) {
			case 'open':
				return list.filter((x) => x.status === 'open');
			case 'broken':
				return list.filter((x) => x.category === 'rule_broken');
			case 'incomplete':
				return list.filter((x) => x.category === 'incomplete_input');
			case 'all':
				return list;
		}
	});

	const firstFlagged = $derived(
		report?.findings.filter((x) => x.status === 'open').flatMap((x) => x.primary_rows)[0] ?? null
	);

	function openPage(ref: CheckRowRef) {
		if (!setup) return;
		go({
			name: 'review',
			jobId: job.id,
			sourceId: ref.source_id,
			setupId: setup.id,
			index: ref.piece_index
		});
	}

	function newSetDraft(): RegisterCheckSet {
		const col = columns[0]?.key ?? '';
		return {
			id: '',
			name: `${job.name} checks`,
			description: '',
			version: 1,
			source_view: pageBeforeAvailable ? 'joined_entries' : 'original_rows',
			rules: [
				{
					kind: 'required',
					id: '',
					label: col ? `${columns[0]?.label ?? col} required` : 'Required field',
					column: col
				}
			]
		};
	}

	async function runPreview() {
		const target = selectedSet ?? report?.check_set;
		if (!setup || !target) return;
		await action.run(async () => {
			preview = await registerChecksApi.preview(job.id, $state.snapshot(target), setup.id);
		});
	}

	async function attachChosen() {
		const target = selectedSet ?? report?.check_set;
		if (!setup || !target) return;
		savedPath = null;
		await action.run(async () => {
			report = await registerChecksApi.attach(job.id, $state.snapshot(target), setup.id);
			preview = report.preview;
		});
	}

	async function detach() {
		if (!setup) return;
		savedPath = null;
		await action.run(async () => {
			await registerChecksApi.detach(job.id, setup.id);
			report = null;
			preview = null;
			chosenSetId = '';
		});
	}

	async function saveDraft(draft: RegisterCheckSet) {
		await action.run(async () => {
			const saved = await registerChecksApi.saveSet(draft);
			savedSets = await registerChecksApi.listSets();
			chosenSetId = saved.id;
			editing = null;
			if (setup) {
				preview = await registerChecksApi.preview(job.id, saved, setup.id);
				if (report && report.check_set.id === saved.id) {
					report = await registerChecksApi.attach(job.id, saved, setup.id);
				}
			}
		});
	}

	async function decide(key: string, kind: FindingDecisionKind, note: string) {
		if (!setup) return;
		await action.run(async () => {
			report = await registerChecksApi.decide(job.id, setup.id, key, kind, note);
		});
	}

	async function reopen(key: string) {
		if (!setup) return;
		await action.run(async () => {
			report = await registerChecksApi.reopen(job.id, setup.id, key);
		});
	}

	async function exportExceptions() {
		if (!setup || !report) return;
		const path = await pickJsonSave(rc.fileName(job.name));
		if (!path) return;
		savedPath = null;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			const written = await registerChecksApi.exportExceptions(job.id, path, setup.id);
			savedPath = tableExported(rc.saved(path), written);
		});
	}
</script>

<section class="checks-panel" aria-labelledby="register-checks-head">
	<h2 id="register-checks-head">{rc.title}</h2>
	<p class="muted caption">{rc.hint}</p>

	<div class="checks-bar">
		<label class="inline">
			<span>{rc.chooseSet}</span>
			<select
				value={chosenSetId}
				onchange={(e) => {
					chosenSetId = e.currentTarget.value;
					preview = null;
				}}
			>
				<option value="">{rc.noSet}</option>
				{#each savedSets as set (set.id)}
					<option value={set.id}>{rc.summary.version(set.name, set.version)}</option>
				{/each}
			</select>
		</label>

		<button class="btn sm" type="button" onclick={() => (editing = newSetDraft())}>
			<Icon name="plus" size={14} />{rc.newSet}
		</button>

		{#if selectedSet}
			<button
				class="btn sm ghost"
				type="button"
				onclick={() => (editing = structuredClone($state.snapshot(selectedSet)))}
			>
				{rc.editSet}
			</button>
			<button class="btn sm" type="button" disabled={action.busy} onclick={runPreview}>
				{rc.preview}
			</button>
			<button class="btn sm primary" type="button" disabled={action.busy} onclick={attachChosen}>
				{rc.runAndAttach}
			</button>
		{/if}

		{#if report}
			<button class="btn sm ghost" type="button" disabled={action.busy} onclick={detach}>
				{rc.detach}
			</button>
		{/if}
	</div>

	{#if editing}
		<RegisterCheckEditor
			initial={editing}
			{columns}
			{pageBeforeAvailable}
			busy={action.busy}
			onsave={saveDraft}
			oncancel={() => (editing = null)}
		/>
	{/if}

	{#if preview}
		<div class="preview-card caption">
			<strong>{rc.previewBox.title}</strong>
			<p>
				{rc.view[preview.source_view]} —
				{rc.previewBox.counts(
					preview.original_rows,
					preview.joined_entries,
					preview.continued_entries
				)}
			</p>
			{#if preview.unread_pages > 0}
				<p class="warn-text">{rc.previewBox.unread(preview.unread_pages)}</p>
			{/if}
			{#if preview.inferred_cells > 0}
				<p class="muted">{rc.previewBox.inferred(preview.inferred_cells)}</p>
			{/if}
			{#if preview.unmatched_columns.length > 0}
				<p class="warn-text">{rc.previewBox.unmatched(preview.unmatched_columns.join(', '))}</p>
			{/if}
			<ul class="mapping-list">
				{#each preview.columns as col (col.column)}
					<li class="chip">
						{col.matched_label
							? rc.previewBox.mapped(col.column, col.matched_label)
							: rc.previewBox.unmatchedCol(col.column)}
					</li>
				{/each}
			</ul>
		</div>
	{/if}

	{#if report}
		<div class="summary-bar">
			<span class="chip">
				{rc.summary.version(report.check_set.name, report.check_set.version)}
			</span>
			<span class="chip">{rc.view[report.check_set.source_view]}</span>
			{#if report.counts.open === 0}
				<span class="caption">{rc.summary.none}</span>
			{:else}
				{#if report.counts.open_broken > 0}
					<span class="warn-text">{rc.summary.broken(report.counts.open_broken)}</span>
				{/if}
				{#if report.counts.open_incomplete > 0}
					<span class="warn-text">{rc.summary.incomplete(report.counts.open_incomplete)}</span>
				{/if}
			{/if}
			{#if report.counts.acknowledged > 0}
				<span class="muted caption">{rc.summary.acknowledged(report.counts.acknowledged)}</span>
			{/if}
			{#if report.counts.deferred > 0}
				<span class="muted caption">{rc.summary.deferred(report.counts.deferred)}</span>
			{/if}
		</div>

		<div class="checks-bar">
			{#if firstFlagged}
				<button class="btn sm" type="button" onclick={() => openPage(firstFlagged)}>
					{rc.openFirst}<Icon name="chevron" size={14} />
				</button>
			{/if}
			<button class="btn sm" type="button" disabled={action.busy} onclick={exportExceptions}>
				<Icon name="download" size={14} />{rc.exportExceptions}
			</button>
			<div class="filter-group" role="group">
				<button
					class={['btn', 'sm', filter === 'open' && 'primary']}
					type="button"
					onclick={() => (filter = 'open')}
				>
					{rc.finding.filterOpen} ({report.counts.open})
				</button>
				<button
					class={['btn', 'sm', filter === 'broken' && 'primary']}
					type="button"
					onclick={() => (filter = 'broken')}
				>
					{rc.finding.filterBroken}
				</button>
				<button
					class={['btn', 'sm', filter === 'incomplete' && 'primary']}
					type="button"
					onclick={() => (filter = 'incomplete')}
				>
					{rc.finding.filterIncomplete}
				</button>
				<button
					class={['btn', 'sm', filter === 'all' && 'primary']}
					type="button"
					onclick={() => (filter = 'all')}
				>
					{rc.finding.filterAll} ({report.counts.total})
				</button>
			</div>
		</div>

		{#if visibleFindings.length > 0}
			<RegisterFindingList
				findings={visibleFindings}
				busy={action.busy}
				onopenpage={openPage}
				ondecide={decide}
				onreopen={reopen}
			/>
		{/if}
	{/if}

	{#if savedPath}<p class="saved" role="status">{savedPath}</p>{/if}
	{#if action.error}<p class="chip danger">{action.error}</p>{/if}
</section>

<style>
	.checks-panel {
		display: grid;
		gap: var(--space-3);
		justify-items: start;
	}
	.checks-bar,
	.summary-bar,
	.filter-group,
	.mapping-list {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.preview-card {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-1);
		width: 100%;
	}
	.warn-text {
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
	.saved {
		font-size: var(--type-sm);
	}
</style>
