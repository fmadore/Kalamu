<script lang="ts">
	// The next fieldwork interview's brief, from what the project's interviews cover: a research
	// question, the guide and leads typed, the model (shared with the theme synthesis), what it
	// would cost, and the brief. Shown while `open`; what was typed and the brief are the
	// project's (`interviewBrief.svelte.ts`) and stay when the panel, or the project, is left.
	import { onDestroy } from 'svelte';
	import ModelPicker from './ModelPicker.svelte';
	import WrittenBy from './WrittenBy.svelte';
	import type { BriefAsk } from '#lib/bindings/BriefAsk.js';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { CrossInterviewEstimate } from '#lib/bindings/CrossInterviewEstimate.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import type { ThemeMatrix } from '#lib/bindings/ThemeMatrix.js';
	import type { Action } from '#lib/action.svelte.js';
	import { askConsent } from '#lib/dialogs.js';
	import { describeError } from '#lib/errors.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { briefOf } from '#lib/interviewBrief.svelte.js';
	import { defaultForProvider, offeredModels, runsNow } from '#lib/taskChoices.svelte.js';
	import { citedApi } from '#lib/tauriCited.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		open,
		projectId,
		matrix,
		keptHere,
		catalog,
		taskChoices,
		action,
		provider = $bindable(),
		model = $bindable()
	}: {
		open: boolean;
		projectId: string;
		/** Read again by the pane after a change; the brief is estimated again. */
		matrix: ThemeMatrix | null;
		keptHere: boolean;
		catalog: Catalog | null;
		taskChoices: TaskChoices;
		/** The pane's, which says what went wrong. */
		action: Action;
		provider: string;
		model: string;
	} = $props();

	const m = messages();
	const t = m.themes;
	const numberFormat = new Intl.NumberFormat(m.locale.tag);

	// The pane makes the panel anew for another project.
	// svelte-ignore state_referenced_locally
	const brief = briefOf(projectId);
	const result = $derived(brief.result);
	let estimate = $state<CrossInterviewEstimate | null>(null);
	let estimating = $state(false);
	/** Whether the panel left the screen, with its pane that says what went wrong. */
	let gone = false;
	onDestroy(() => (gone = true));

	/** What the shell builds the brief's request from: what was typed, beside the project's
	 * matrix and the interface's language, read there. */
	function asked(): BriefAsk {
		return {
			project: projectId,
			research_question: brief.researchQuestion,
			guide: brief.guide,
			leads: brief.leads,
			provider,
			model
		};
	}

	let ticket = 0;
	$effect(() => {
		if (!open || !provider || !model) {
			estimate = null;
			estimating = false;
			return;
		}
		// A matrix read again (a correction, a theme renamed) is estimated again.
		void matrix;
		const request = asked();
		const mine = ++ticket;
		let cancelled = false;
		estimating = true;
		const timer = setTimeout(() => {
			citedApi
				.estimateNextInterview(request)
				.then((est) => {
					if (!cancelled && mine === ticket) estimate = est;
				})
				.catch((e) => {
					if (!cancelled && mine === ticket) action.fail(e);
				})
				.finally(() => {
					if (!cancelled && mine === ticket) estimating = false;
				});
		}, 250);
		return () => {
			cancelled = true;
			clearTimeout(timer);
		};
	});

	async function run() {
		if (!provider || !model || !catalog || !runsNow(taskChoices, provider, model)) return;
		const request = asked();
		const to = provider;
		try {
			await brief.make(async (id) =>
				(await askConsent([to], catalog)) ? citedApi.nextInterviewBrief(id, request) : null
			);
		} catch (e) {
			if (gone) toast(describeError(e, m), { kind: 'error' });
			else action.fail(e);
		}
	}
</script>

{#if open}
	<section class="card block" aria-label={t.nextBrief}>
		<h3>{t.nextBrief}</h3>
		{#if keptHere && taskChoices.providers.length === 0}
			<p class="notice">{t.keptNotice}</p>
		{:else if catalog && taskChoices.providers.length > 0}
			<div class="form-grid">
				<label class="field">
					<span>{t.researchQuestion}</span>
					<input type="text" dir="auto" bind:value={brief.researchQuestion} />
				</label>
				<label class="field">
					<span>{t.guideLabel}</span>
					<textarea class="own-direction" rows="3" bind:value={brief.guide}></textarea>
				</label>
				<label class="field">
					<span>{t.briefLeads}</span>
					<textarea class="own-direction" rows="3" bind:value={brief.leads}></textarea>
				</label>
				<ModelPicker
					choices={taskChoices}
					{catalog}
					by="tier"
					providers={taskChoices.providers}
					models={(p) => offeredModels(catalog, taskChoices, p)}
					defaultFor={(p) => defaultForProvider(taskChoices, p)}
					bind:provider
					bind:model
				/>
			</div>
			{#if estimate}
				<p class="muted caption">
					{t.estimateLine(
						estimate.items,
						numberFormat.format(estimate.chars),
						estimate.usd != null ? formatUsd(estimate.usd) : null,
						estimate.offline,
						estimate.cached
					)}
				</p>
			{/if}
			<div class="actions">
				<button
					class="btn sm primary"
					disabled={brief.running ||
						estimating ||
						!provider ||
						!model ||
						!runsNow(taskChoices, provider, model)}
					onclick={run}
				>
					{brief.running ? t.preparingBrief : t.sendBrief}
				</button>
				{#if brief.running}
					<button class="btn sm" onclick={() => brief.stop()}>{t.stopWaiting}</button>
				{/if}
			</div>
			{#if brief.stopped}<p class="muted caption" role="status">{t.stopped}</p>{/if}
		{/if}

		{#if result}
			<div class="brief-result">
				<p class="own-direction" dir="auto">{result.summary}</p>
				{#if result.well_covered.length > 0}
					<h4>{t.wellCovered}</h4>
					<ul class="bulleted">
						{#each result.well_covered as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				{#if result.under_explored.length > 0}
					<h4>{t.underExplored}</h4>
					<ul class="bulleted">
						{#each result.under_explored as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				{#if result.follow_up_probes.length > 0}
					<h4>{t.followUpProbes}</h4>
					<ul class="bulleted">
						{#each result.follow_up_probes as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				{#if result.emergent_leads.length > 0}
					<h4>{t.emergentLeads}</h4>
					<ul class="bulleted">
						{#each result.emergent_leads as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				<WrittenBy by={result.written_by} />
			</div>
		{/if}
	</section>
{/if}

<style>
	h3,
	h4 {
		margin: 0;
	}
	.form-grid,
	.brief-result {
		display: grid;
		gap: var(--space-2);
	}
</style>
