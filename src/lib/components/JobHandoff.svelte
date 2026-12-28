<script lang="ts">
	// On the page of a job made of a reviewed selection (#671): the project and the day, how many
	// documents were kept and how many stayed, and the way to the record of what went on.
	import type { HandoffSummary } from '#lib/bindings/HandoffSummary.js';
	import { formatDate, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let { jobId }: { jobId: string } = $props();
	const m = messages();
	const t = m.handoff;

	let made = $state.raw<HandoffSummary | null>(null);
	const project = $derived(
		app.projects.find((p) => p.project.id === made?.project_id)?.project.name ?? null
	);

	$effect(() => {
		const id = jobId;
		made = null;
		// An extra: the job's page stands without it.
		void api.handoffOfJob(id).then(
			(found) => {
				if (id === jobId) made = found;
			},
			() => undefined
		);
	});
</script>

{#if made && project !== null}
	{const n = $derived(made.counts)}
	<div class="made">
		<p>{t.madeFrom(project, formatDate(made.approved_at))}</p>
		<p class="muted">
			{t.madeOf(n.kept, n.not_chosen + n.cannot_read, n.set_aside, n.undecided)}
		</p>
		<button
			type="button"
			class="link"
			onclick={() =>
				made &&
				go({
					name: 'projects',
					projectId: made.project_id,
					pane: 'handoff',
					handoffId: made.id
				})}
		>
			{t.see}
		</button>
	</div>
{/if}

<style>
	.made {
		display: grid;
		justify-items: start;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	.made p {
		margin: 0;
	}
</style>
