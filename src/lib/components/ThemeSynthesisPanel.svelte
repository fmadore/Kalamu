<script lang="ts">
	// A theme synthesised across interviews, in the themes pane's drawer: the model (shared with
	// the next-interview brief), a counter-reading asked or not, what it would cost, and the
	// verified synthesis with each sentence's passages. Shown while `open`. A synthesis stays with
	// the theme it was made for, whichever is open when it arrives, until `reset`, which the pane
	// calls when another project is shown.
	import { SvelteMap, SvelteSet } from 'svelte/reactivity';
	import ModelPicker from './ModelPicker.svelte';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { CrossInterviewEstimate } from '#lib/bindings/CrossInterviewEstimate.js';
	import type { TaskChoices } from '#lib/bindings/TaskChoices.js';
	import type { ThemeRow } from '#lib/bindings/ThemeRow.js';
	import type { ThemeSynthesisResult } from '#lib/bindings/ThemeSynthesisResult.js';
	import type { Action } from '#lib/action.svelte.js';
	import { askConsent } from '#lib/dialogs.js';
	import { formatUsd, messages } from '#lib/i18n/index.js';
	import { defaultForProvider, offeredModels, runsNow } from '#lib/taskChoices.svelte.js';
	import { citedApi } from '#lib/tauriCited.js';

	let {
		open,
		projectId,
		theme,
		keptHere,
		catalog,
		taskChoices,
		action,
		provider = $bindable(),
		model = $bindable(),
		counterReading = $bindable()
	}: {
		open: boolean;
		projectId: string;
		theme: ThemeRow;
		keptHere: boolean;
		catalog: Catalog | null;
		taskChoices: TaskChoices;
		/** The pane's, which says what went wrong. */
		action: Action;
		provider: string;
		model: string;
		counterReading: boolean;
	} = $props();

	const m = messages();
	const t = m.themes;
	const numberFormat = new Intl.NumberFormat(m.locale.tag);

	let estimate = $state<CrossInterviewEstimate | null>(null);
	let estimating = $state(false);
	/** The syntheses made, and those being made, by their theme's name. */
	const made = new SvelteMap<string, ThemeSynthesisResult>();
	const making = new SvelteSet<string>();
	const result = $derived(made.get(theme.name));
	const running = $derived(making.has(theme.name));
	/** Raised by `reset`: what was asked before it belongs to another project. */
	let round = 0;

	/** Forgets the syntheses, those still to come too, and the estimate. */
	export function reset() {
		round += 1;
		made.clear();
		making.clear();
		estimate = null;
	}

	/** What the shell builds the request from: the theme's passages, read from the project's
	 * matrix there, and the interface's language. */
	function asked(row: ThemeRow) {
		return [projectId, row.name, provider, model, counterReading] as const;
	}

	let ticket = 0;
	$effect(() => {
		if (!open || !provider || !model) {
			estimate = null;
			estimating = false;
			return;
		}
		const request = asked(theme);
		const mine = ++ticket;
		let cancelled = false;
		estimating = true;
		citedApi
			.estimateThemeSynthesis(...request)
			.then((est) => {
				if (!cancelled && mine === ticket) estimate = est;
			})
			.catch((e) => {
				if (!cancelled && mine === ticket) action.fail(e);
			})
			.finally(() => {
				if (!cancelled && mine === ticket) estimating = false;
			});
		return () => {
			cancelled = true;
		};
	});

	async function run() {
		if (!provider || !model || !catalog || !runsNow(taskChoices, provider, model)) return;
		const request = asked(theme);
		const name = theme.name;
		const mine = round;
		making.add(name);
		try {
			if (!(await askConsent([provider], catalog))) return;
			const found = await citedApi.synthesiseTheme(...request);
			if (mine === round) made.set(name, found);
		} catch (e) {
			if (mine === round) action.fail(e);
		} finally {
			if (mine === round) making.delete(name);
		}
	}
</script>

{#if open}
	<div class="synth-box">
		{#if keptHere && taskChoices.providers.length === 0}
			<p class="notice">{t.keptNotice}</p>
		{:else if catalog && taskChoices.providers.length > 0}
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
			<label class="inline">
				<input type="checkbox" bind:checked={counterReading} />
				{t.counterReading}
			</label>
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
					{running ? t.synthesising : t.sendSynthesis}
				</button>
			</div>
		{/if}

		{#if result}
			<div class="synth-result">
				{#each result.sentences as sent, idx (idx)}
					<p class="own-direction" dir="auto">
						{sent.text}
						{#each sent.quotes as q, qIdx (`${q.passage}-${qIdx}`)}
							<span class="chip" title={q.quote}>{t.passage(q.passage)}</span>
						{/each}
					</p>
				{/each}
				{#if result.unchecked.length > 0}
					<p class="chip warn">{t.uncheckedWarning(result.unchecked.length)}</p>
				{/if}
				{#if result.left_out > 0}
					<p class="muted small">{t.leftOut(result.left_out)}</p>
				{/if}
			</div>
		{/if}
	</div>
{/if}

<style>
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.synth-box,
	.synth-result {
		display: grid;
		gap: var(--space-2);
	}
	.synth-box {
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
	}
</style>
