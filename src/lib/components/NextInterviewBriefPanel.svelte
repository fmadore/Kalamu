<script lang="ts">
	// The next fieldwork interview's brief, from what the project's interviews cover: a research
	// question, the guide and leads typed, the model (shared with the theme synthesis), what it
	// would cost, and the brief. Shown while `open`; what was typed stays when it is closed, and
	// the brief until `reset`, which the themes pane calls when another project is shown.
	import ModelPicker from './ModelPicker.svelte';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { CrossInterviewEstimate } from '#lib/bindings/CrossInterviewEstimate.js';
	import type { NextInterviewBrief } from '#lib/bindings/NextInterviewBrief.js';
	import type { TaskRules } from '#lib/bindings/TaskRules.js';
	import type { ThemeMatrix } from '#lib/bindings/ThemeMatrix.js';
	import type { Action } from '#lib/action.svelte.js';
	import { askConsent } from '#lib/dialogs.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { modelsFor, providerDefault } from '#lib/newJobModels.js';
	import { canRun } from '#lib/state.svelte.js';
	import { citedApi } from '#lib/tauriCited.js';

	let {
		open,
		projectId,
		matrix,
		absent,
		keptHere,
		catalog,
		rule,
		providers,
		action,
		provider = $bindable(),
		model = $bindable()
	}: {
		open: boolean;
		projectId: string;
		matrix: ThemeMatrix | null;
		/** The guide's themes no interview raised. */
		absent: string[];
		keptHere: boolean;
		catalog: Catalog | null;
		rule: TaskRules;
		providers: string[];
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

	/** Forgets the brief and its estimate; what was typed stays. */
	export function reset() {
		result = null;
		estimate = null;
	}

	function buildRequest() {
		const covered_themes: [string, number][] = (matrix?.themes ?? []).map((r) => [
			r.name,
			r.document_count
		]);
		const typedGuide = guideLines
			.split('\n')
			.map((l) => l.trim())
			.filter(Boolean);
		const guideText = typedGuide.length > 0 ? typedGuide.join('\n') : undefined;
		const leads = leadLines
			.split('\n')
			.map((l) => l.trim())
			.filter(Boolean);
		return {
			project_id: projectId,
			research_question: researchQuestion.trim() || undefined,
			guide: guideText,
			covered_themes,
			absent_guide_themes: absent,
			unexplored_leads: leads,
			language: m.locale.name,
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
		const request = buildRequest();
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
		if (!provider || !model || !catalog || !canRun(provider, model)) return;
		running = true;
		try {
			if (!(await askConsent([provider], catalog))) return;
			result = await citedApi.nextInterviewBrief(buildRequest());
		} catch (e) {
			action.fail(e);
		} finally {
			running = false;
		}
	}
</script>

{#if open}
	<section class="card block" aria-label={t.nextBrief}>
		<h3>{t.nextBrief}</h3>
		{#if keptHere && providers.length === 0}
			<p class="notice">{t.keptNotice}</p>
		{:else if catalog && providers.length > 0}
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
					{catalog}
					by="tier"
					{providers}
					models={(p) => modelsFor(catalog, rule, p)}
					defaultFor={(p) => providerDefault(catalog, rule, p, undefined, canRun)}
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
					disabled={running || estimating || !provider || !model || !canRun(provider, model)}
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
