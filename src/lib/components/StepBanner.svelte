<script lang="ts">
	// A job that is a step of a workflow says so where the researcher already is: on the job's
	// page, and in its review when the next step waits for them. Continue is offered here, so a
	// colleague who has checked the text never has to find the workflow's own page.
	import Icon from './Icon.svelte';
	import type { JobStep } from '#lib/bindings/JobStep.js';
	import { Action } from '#lib/action.svelte.js';
	import { mayGoOn } from '#lib/dialogs.js';
	import { messages, shownName } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { app, refreshJobs, refreshWaiting } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let { jobId, inReview = false }: { jobId: string; inReview?: boolean } = $props();

	const m = messages();
	const w = m.workflows;
	let found = $state<JobStep | null>(null);
	/** Continuing: the workflow and the jobs read again, its failure said in the banner. */
	const action = new Action({
		after: async () => {
			await Promise.all([refreshWaiting(), refreshJobs()]);
			app.runs++;
		}
	});

	$effect(() => {
		void app.runs;
		const id = jobId;
		void api
			.jobStep(id)
			.then((s) => (found = s))
			.catch(() => (found = null));
	});

	const where = $derived(found ? found.view.steps[found.step]?.state : undefined);
	const waits = $derived(where === 'review' || where === 'attention');
	/** The steps that read this one, by name. */
	const next = $derived(
		found
			? found.view.run.steps
					.filter((s) => s.input.kind === 'step' && s.input.step === found!.step)
					.map((s) => shownName(s.name))
			: []
	);

	async function proceed() {
		if (!found) return;
		const { view, step } = found;
		// Consent first for the steps it may start, as for a new run.
		await action.run(async () => {
			if (await mayGoOn(view.run.id, app.catalog)) await api.approveStep(view.run.id, step);
		});
	}
</script>

{#if found && (waits || !inReview)}
	{const { run } = $derived(found.view)}
	{const compact = $derived(inReview && where === 'review')}
	<div class={['step-banner', { waits, compact }]} role="status">
		<Icon name="workflow" size={16} />
		{#if compact}
			<details>
				<summary>
					<strong>{w.banner.position(found.step + 1, run.steps.length)}</strong>
					{next.join(', ')}
				</summary>
				<p>
					{w.banner.step(found.step + 1, run.steps.length, shownName(run.name))}
					{w.banner.review(next.join(', '))}
				</p>
			</details>
		{:else}
			<p>
				<strong>{w.banner.step(found.step + 1, run.steps.length, shownName(run.name))}</strong>
				{#if where === 'review'}
					{w.banner.review(next.join(', '))}
				{:else if where === 'attention'}
					{w.banner.attention(next.join(', '))}
				{:else if next.length > 0 && where !== 'done' && where !== 'done_with_errors'}
					{run.steps[found.step].review
						? w.banner.nextAfterCheck(next.join(', '))
						: w.banner.next(next.join(', '))}
				{/if}
			</p>
		{/if}
		<span class="buttons">
			{#if where === 'review'}
				<button class={['btn sm', { primary: !compact }]} onclick={proceed} disabled={action.busy}>
					{#if !compact}<Icon name="check" size={14} />{/if}
					{w.continue}
					{#if compact}<Icon name="chevron" size={14} />{/if}
				</button>
			{:else if where === 'attention'}
				<button class="btn sm primary" onclick={proceed} disabled={action.busy}>
					{w.continueAnyway}
				</button>
			{/if}
			<button class="btn sm ghost" onclick={() => go({ name: 'workflows', runId: run.id })}>
				{w.banner.see}
			</button>
		</span>
		{#if action.error}<span class="error">{action.error}</span>{/if}
	</div>
{/if}

<style>
	.step-banner {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3) var(--space-5);
		background: var(--surface-1);
		border-bottom: 1px solid var(--line);
		color: var(--text-body);
		font-size: var(--type-sm);
	}
	.step-banner.waits {
		background: var(--warn-wash);
		border-bottom-color: var(--warn-border);
		color: var(--warn-text);
	}
	.compact {
		flex-wrap: wrap;
		padding: var(--space-1) var(--space-4);
		gap: var(--space-1) var(--space-2);
	}
	details {
		flex: 1 1 12rem;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	summary {
		cursor: pointer;
		padding-block: var(--space-1);
	}
	details p {
		padding-block: var(--space-2);
	}
	/* At least 16rem for the sentence: in a narrow (or zoomed) window the buttons go under it
	   rather than squeeze it to a column of single words. */
	p {
		flex: 1 1 16rem;
		margin: 0;
		min-width: 0;
	}
	strong {
		margin-right: var(--space-1);
	}
	.buttons {
		display: flex;
		gap: var(--space-2);
		flex-wrap: wrap;
	}
	.error {
		display: block;
		color: var(--danger-text);
	}
	@media (max-width: 760px) {
		.step-banner {
			flex-wrap: wrap;
		}
	}
</style>
