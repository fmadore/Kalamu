<script lang="ts">
	// A quick decision job's answers, where other jobs show their text: the engine's table, read
	// again as pages are answered, one table per model compared; and the answers exported again.
	// One named control turns the table into *Sort and decide*; the table stays the first.
	import ChoiceStrip from './ChoiceStrip.svelte';
	import DecisionSort from './DecisionSort.svelte';
	import DecisionTable from './DecisionTable.svelte';
	import ExportAgain from './ExportAgain.svelte';
	import type { DecisionTable as Table } from '#lib/bindings/DecisionTable.js';
	import { coalesced } from '#lib/coalesced.js';
	import { messages } from '#lib/i18n/index.js';
	import { api } from '#lib/tauri.js';
	import { Action } from '#lib/action.svelte.js';

	let {
		jobId,
		answered,
		opening
	}: { jobId: string; answered: number; opening?: 'table' | 'sort' } = $props();
	const m = messages();
	const t = m.decisions;

	let table = $state.raw<Table | null>(null);
	// svelte-ignore state_referenced_locally
	let look = $state<'table' | 'sort'>(opening ?? 'table');
	$effect(() => {
		if (opening) look = opening;
	});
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
	{#if answered > 0}
		<ExportAgain {jobId} task="quick_decision" title={t.exportTitle} />
	{/if}
{/if}
{#if action.error}<p class="chip danger">{action.error}</p>{/if}

<style>
	.look {
		max-width: 44rem;
	}
</style>
