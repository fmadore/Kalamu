<script lang="ts">
	// A quick decision job's answers, where other jobs show their text: the engine's table, read
	// again as pages are answered, one table per model compared; and the answers exported again
	// in one of the task's formats into a folder chosen, as `kalamu-cli export` writes them. One
	// named control turns the table into *Sort and decide*; the table stays the first.
	import ChoiceStrip from './ChoiceStrip.svelte';
	import DecisionSort from './DecisionSort.svelte';
	import DecisionTable from './DecisionTable.svelte';
	import type { DecisionTable as Table } from '#lib/bindings/DecisionTable.js';
	import type { ExportFormat } from '#lib/bindings/ExportFormat.js';
	import { pickFolder } from '#lib/dialogs.js';
	import { coalesced } from '#lib/coalesced.js';
	import { messages } from '#lib/i18n/index.js';
	import { rulesFor } from '#lib/newJob.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';
	import { Action } from '#lib/action.svelte.js';

	let { jobId, answered }: { jobId: string; answered: number } = $props();
	const m = messages();
	const t = m.decisions;

	let table = $state.raw<Table | null>(null);
	const formats = $derived(rulesFor(app.rules, 'quick_decision').formats);
	let format = $state<ExportFormat | null>(null);
	const chosen = $derived(format ?? formats[0] ?? null);
	let written = $state<number | null>(null);
	let look = $state<'table' | 'sort'>('table');
	const looks = [
		{ value: 'table' as const, label: t.looks.table.label, hint: t.looks.table.hint },
		{ value: 'sort' as const, label: t.looks.sort.label, hint: t.looks.sort.hint }
	];
	const action = new Action();

	// The whole table is read each time, so a job answering many pages a second has it read at
	// most every second; the job left for another ends its readings.
	let reading: ReturnType<typeof coalesced> | null = null;
	$effect(() => {
		const id = jobId;
		let current = true;
		const own = coalesced(async () => {
			try {
				const read = await api.decisionTable(id);
				if (current) table = read;
			} catch (e) {
				if (current) action.fail(e);
			}
		});
		reading = own;
		return () => {
			current = false;
			own.end();
		};
	});
	$effect(() => {
		void [answered, jobId];
		reading?.ask();
	});

	async function exportTo() {
		if (!chosen) return;
		const folder = await pickFolder();
		if (!folder) return;
		written = null;
		await action.run(async () => {
			written = (await api.exportJobTo(jobId, chosen, folder)).length;
		});
	}
</script>

{#if table && table.job_id === jobId}
	{#if answered > 0}
		<div class="look" role="radiogroup" aria-label={t.lookTitle}>
			<ChoiceStrip options={looks} bind:value={look} />
		</div>
	{/if}
	{#if look === 'sort' && answered > 0}
		<DecisionSort {jobId} setups={table.setups} {answered} />
	{:else}
		{#each table.setups as setup (setup.setup_id)}
			<DecisionTable {setup} several={table.setups.length > 1} />
		{/each}
	{/if}
	{#if answered > 0 && formats.length > 0}
		<section class="export" aria-labelledby="decisions-export">
			<h2 id="decisions-export">{t.exportTitle}</h2>
			<div class="row">
				<label class="field">
					<span>{t.exportFormat}</span>
					<select value={chosen} onchange={(e) => (format = e.currentTarget.value as ExportFormat)}>
						{#each formats as f (f)}
							<option value={f}>{m.format[f]}</option>
						{/each}
					</select>
				</label>
				<button class="btn" disabled={action.busy} onclick={exportTo}>{t.exportButton}</button>
			</div>
			{#if written !== null}<p class="muted small" role="status">{t.exported(written)}</p>{/if}
		</section>
	{/if}
{/if}
{#if action.error}<p class="chip danger">{action.error}</p>{/if}

<style>
	.look {
		max-width: 44rem;
	}
	.export {
		display: grid;
		gap: var(--space-2);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: end;
	}
</style>
