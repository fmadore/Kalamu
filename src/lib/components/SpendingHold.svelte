<script lang="ts">
	// A job Kalamu paused about spending (#281): at its ceiling, resumed with a higher ceiling or
	// none; at the month's ceiling, resumed once Settings' monthly ceiling is raised or taken
	// away, saved from here; or past its estimate, resumed by Resume, the researcher's word to
	// go on.
	import type { JobHold } from '#lib/bindings/JobHold.js';
	import { currencyLabel, exchangeRate, formatUsd, messages } from '#lib/i18n/index.js';
	import { parseCeilingInCurrency } from '#lib/spending.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		hold,
		onresume
	}: {
		jobId: string;
		hold: Extract<JobHold, { kind: 'ceiling' } | { kind: 'past_estimate' } | { kind: 'month' }>;
		/** Resumes the job as Resume does, consent asked first. */
		onresume: () => void;
	} = $props();
	const m = messages();

	let typed = $state('');
	const ceiling = $derived(parseCeilingInCurrency(typed, exchangeRate()));
	const codeLabel = currencyLabel();
	const spent = $derived(hold.spent_usd);
	/** What other jobs' batches still out will cost, when the month's ceiling is reached with it. */
	const batches = $derived((hold.kind === 'month' && hold.batches_usd) || 0);
	/** A ceiling that would stop the job again at once. */
	const tooLow = $derived(ceiling !== null && ceiling <= spent + batches);

	async function resume(next: number | null) {
		await api.setJobCeiling(jobId, next);
		onresume();
	}

	/** The month's ceiling raised, or taken away, for every job: saved with the settings. */
	async function resumeMonth(next: number | null) {
		if (!app.settings) return;
		app.settings.month_ceiling_usd = next;
		await api.saveSettings($state.snapshot(app.settings));
		onresume();
	}
</script>

{#if hold.kind === 'ceiling'}
	<div class="banner hold" role="status">
		<p>{m.spending.ceilingNotice(formatUsd(hold.limit_usd), formatUsd(spent))}</p>
		<form
			class="again"
			onsubmit={(e) => {
				e.preventDefault();
				if (ceiling !== null && !tooLow) void resume(ceiling);
			}}
		>
			<label class="field">
				<span>{m.spending.newCeiling(codeLabel)}</span>
				<input type="text" inputmode="decimal" bind:value={typed} />
			</label>
			<button class="btn sm primary" type="submit" disabled={ceiling === null || tooLow}>
				{m.spending.resumeWith}
			</button>
			<button class="btn sm" type="button" onclick={() => void resume(null)}>
				{m.spending.resumeWithout}
			</button>
		</form>
		{#if tooLow}<p class="small">{m.spending.ceilingAbove(formatUsd(spent))}</p>{/if}
	</div>
{:else if hold.kind === 'month'}
	<div class="banner hold" role="status">
		<p>
			{batches
				? m.spending.monthWithBatchesNotice(
						formatUsd(hold.limit_usd),
						formatUsd(spent),
						formatUsd(batches)
					)
				: m.spending.monthNotice(formatUsd(hold.limit_usd), formatUsd(spent))}
		</p>
		<form
			class="again"
			onsubmit={(e) => {
				e.preventDefault();
				if (ceiling !== null && !tooLow) void resumeMonth(ceiling);
			}}
		>
			<label class="field">
				<span>{m.spending.newMonthCeiling(codeLabel)}</span>
				<input type="text" inputmode="decimal" bind:value={typed} />
			</label>
			<button class="btn sm primary" type="submit" disabled={ceiling === null || tooLow}>
				{m.spending.resumeWithMonth}
			</button>
			<button class="btn sm" type="button" onclick={() => void resumeMonth(null)}>
				{m.spending.resumeWithoutMonth}
			</button>
		</form>
		{#if tooLow}
			<p class="small">
				{batches
					? m.spending.monthCeilingAboveBatches(formatUsd(spent + batches))
					: m.spending.monthCeilingAbove(formatUsd(spent))}
			</p>
		{/if}
	</div>
{:else}
	<p class="banner" role="status">
		{m.spending.pastEstimateNotice(formatUsd(hold.estimate_usd), formatUsd(spent))}
	</p>
{/if}

<style>
	/* As the job page's other notices. */
	.banner {
		margin: 0;
		padding: var(--space-3) var(--space-5);
		background: var(--warn-wash);
		border-bottom: 1px solid var(--warn-border);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
	.hold {
		display: grid;
		gap: var(--space-2);
	}
	.hold p {
		margin: 0;
	}
	.again {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-items: end;
	}
	.again input {
		max-width: 9rem;
	}
	.small {
		font-size: var(--type-sm);
	}
</style>
