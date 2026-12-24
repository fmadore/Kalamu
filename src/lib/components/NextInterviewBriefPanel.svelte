<script lang="ts">
	// The next fieldwork interview's brief, from what the project's interviews cover: a research
	// question, the guide and leads typed, the model (shared with the theme synthesis), what it
	// would cost, and the brief. Shown while `open`; what was typed stays when it is closed, and
	// the brief until `reset`, which the themes pane calls when another project is shown.
	import ModelPicker from './ModelPicker.svelte';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { CrossInterviewEstimate } from '#lib/bindings/CrossInterviewEstimate.js';
	import type { NextInterviewBrief } from '#lib/bindings/NextInterviewBrief.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import type { ThemeMatrix } from '#lib/bindings/ThemeMatrix.js';
	import type { Action } from '#lib/action.svelte.js';
	import { askConsent } from '#lib/dialogs.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { defaultForProvider, offeredModels, runsNow } from '#lib/taskChoices.svelte.js';
	import { citedApi } from '#lib/tauriCited.js';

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

	let researchQuestion = $state('');
	let guideLines = $state('');
	let leadLines = $state('');
	let estimate = $state<CrossInterviewEstimate | null>(null);
	let result = $state<NextInterviewBrief | null>(null);
	let estimating = $state(false);
	let running = $state(false);
	/** Raised by `reset`: a brief asked before it belongs to another project. */
	let round = 0;

	/** Forgets the brief, one still to come too, and its estimate; what was typed stays. */
	export function reset() {
		round += 1;
		result = null;
		running = false;
		estimate = null;
	}

	/** What the shell builds the brief's request from: what was typed, beside the project's
	 * matrix and the interface's language, read there. */
	function asked() {
		return [projectId, researchQuestion, guideLines, leadLines, provider, model] as const;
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
				.estimateNextInterview(...request)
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
		const mine = round;
		running = true;
		try {
			if (!(await askConsent([provider], catalog))) return;
			const found = await citedApi.nextInterviewBrief(...asked());
			if (mine === round) result = found;
		} catch (e) {
			if (mine === round) action.fail(e);
		} finally {
			if (mine === round) running = false;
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
					<input type="text" dir="auto" bind:value={researchQuestion} />
				</label>
				<label class="field">
					<span>{t.guideLabel}</span>
					<textarea class="own-direction" rows="3" bind:value={guideLines}></textarea>
				</label>
				<label class="field">
					<span>{t.briefLeads}</span>
					<textarea class="own-direction" rows="3" bind:value={leadLines}></textarea>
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
				<p class="muted small">
					{t.estimateLine(
						estimate.items,
						numberFormat.format(estimate.chars),
						estimate.usd != null ? formatUsd(estimate.usd) : null,
						estimate.offline
					)}
				</p>
			{/if}
			<div class="actions">
				<button
					class="btn sm primary"
					disabled={running ||
						estimating ||
						!provider ||
						!model ||
						!runsNow(taskChoices, provider, model)}
					onclick={run}
				>
					{running ? t.preparingBrief : t.sendBrief}
				</button>
			</div>
		{/if}

		{#if result}
			<div class="brief-result">
				<p class="own-direction" dir="auto">{result.summary}</p>
				{#if result.well_covered.length > 0}
					<h4>{t.wellCovered}</h4>
					<ul>
						{#each result.well_covered as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				{#if result.under_explored.length > 0}
					<h4>{t.underExplored}</h4>
					<ul>
						{#each result.under_explored as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				{#if result.follow_up_probes.length > 0}
					<h4>{t.followUpProbes}</h4>
					<ul>
						{#each result.follow_up_probes as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
				{#if result.emergent_leads.length > 0}
					<h4>{t.emergentLeads}</h4>
					<ul>
						{#each result.emergent_leads as item, i (i)}<li>{item}</li>{/each}
					</ul>
				{/if}
			</div>
		{/if}
	</section>
{/if}

<style>
	h3,
	h4 {
		margin: 0;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.block {
		display: grid;
		gap: var(--space-3);
	}
	.form-grid,
	.brief-result {
		display: grid;
		gap: var(--space-2);
	}
</style>
