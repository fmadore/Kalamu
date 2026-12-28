<script lang="ts">
	// What the analyses compared have left to read of these documents, and what an earlier version
	// of their prompt read, each a step from being read: in the reviewed selection, with the saved
	// pipeline that asks the same, where what is read and what it costs come before anything is
	// sent. Without such a pipeline, the set-up of the job that asked it last is saved as one,
	// once the researcher agrees. What was read before stays, one of the document's readings.
	import type { Action } from '#lib/action.svelte.js';
	import type { Comparing } from '#lib/comparing.svelte.js';
	import { ask } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Compared } from '#lib/matrix.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		c,
		projectId,
		compared,
		action
	}: { c: Comparing; projectId: string; compared: Compared[]; action: Action } = $props();
	const m = messages();
	const t = m.matrix;

	/** Several analyses may have as many to read: a button's name says which it is of. */
	const named = (what: string, of: Compared) =>
		compared.length > 1 ? `${what} (${of.name})` : undefined;

	const lacking = $derived(
		compared.filter(({ analysis: a }) => a.lacking.length > 0 || a.outdated.length > 0)
	);

	async function read({ analysis }: Compared, documents: string[]) {
		let pipelineId = analysis.pipeline_id;
		if (!pipelineId) {
			const job = app.jobs.find((j) => j.id === analysis.job_id)?.name ?? analysis.name;
			if (!(await ask(t.savePipeline(job)))) return;
			await action.run(async () => {
				const setup = await api.jobPipeline(analysis.job_id);
				pipelineId = (await api.savePipeline(setup, false)).id;
			}, null);
		}
		if (!pipelineId) return;
		go({
			name: 'projects',
			projectId,
			pane: 'handoff',
			pipelineId,
			documents,
			...(c.chosen.collection ? { collectionId: c.chosen.collection } : {})
		});
	}
</script>

{#each lacking as of (of.analysis.id)}
	{const { lacking: left, outdated } = $derived(of.analysis)}
	<div class="notice slim quiet">
		<span>
			{#if compared.length > 1}<strong dir="auto">{of.name}</strong>{m.common.colon}{' '}{/if}
			{#if left.length > 0}{t.lacking(left.length)}{' '}{/if}
			{#if outdated.length > 0}{t.outdated(outdated.length)}{/if}
		</span>
		{#if left.length > 0}
			<button
				type="button"
				class="btn sm"
				title={t.readHint}
				aria-label={named(t.read(left.length), of)}
				disabled={action.busy}
				onclick={() => void read(of, left)}
			>
				{t.read(left.length)}
			</button>
		{/if}
		{#if outdated.length > 0}
			<button
				type="button"
				class="btn sm"
				title={t.readHint}
				aria-label={named(t.readAgain(outdated.length), of)}
				disabled={action.busy}
				onclick={() => void read(of, outdated)}
			>
				{t.readAgain(outdated.length)}
			</button>
		{/if}
	</div>
{/each}
