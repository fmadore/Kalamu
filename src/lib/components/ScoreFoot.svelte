<script lang="ts">
	// The foot of the review's text: each set-up's error rate against the pages reviewed, or the
	// single model's, or the model and what the page cost, or that no model read an imported
	// transcript; and what the marks in the text mean.
	import Missing from './Missing.svelte';
	import { siglum } from '#lib/apparatus.js';
	import type { ComparisonReport } from '#lib/bindings/ComparisonReport.js';
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { messages } from '#lib/i18n/index.js';
	import { pieceCost } from '#lib/pieces.js';
	import { againstText, formatRate, scoreNotes } from '#lib/scores.js';

	let {
		report,
		setups,
		ownScore,
		lead,
		compared,
		correction,
		corrected,
		task
	}: {
		report: ComparisonReport | null;
		setups: Setup[];
		/** A single model's error rate, said in words, once pages are reviewed. */
		ownScore: string | null;
		/** The first set-up's piece shown. */
		lead: PieceView | undefined;
		/** Whether other readings than the one corrected are compared with the text, their
		 * differences marked. */
		compared: boolean;
		/** A correction's review, whose marks are changes rather than disagreements. */
		correction: boolean;
		/** Whether the text shown holds the researcher's corrections. */
		corrected: boolean;
		/** The job's task, which says what a comparison's reference counts: pages or parts. */
		task?: Task;
	} = $props();
	const m = messages();
	/** The most parts a set-up was scored on: one of them may have cut the recording otherwise. */
	const scored = $derived(Math.max(0, ...(report?.scores ?? []).map((s) => s.scored_pages)));
</script>

<span class="mono">
	{#if report && setups.length > 1}
		{m.review.cer}{m.common.colon}
		<!-- In the review's order, which puts first the set-up it was opened for. -->
		{#each setups as setup, i (setup.id)}
			{const s = $derived(report.scores.find((x) => x.setup_id === setup.id))}
			{#if s}
				{const notes = $derived(task ? scoreNotes(s, task, m) : [])}
				{const words = $derived(
					s.wer !== null ? [`${m.review.wer}${m.common.colon} ${formatRate(s.wer, m)}`] : []
				)}
				<span class="score" title={[...words, ...notes].join('\n') || undefined}>
					{siglum(i).toUpperCase()}
					{#if s.cer !== null}{formatRate(s.cer, m)}{:else}<Missing />{/if}
					{#if notes.length > 0}<span class="sr-only">{notes.join(' ')}</span>{/if}
				</span>
			{/if}
		{/each}
		{#if report.scores.some((s) => s.cer !== null)}<span class="hint">
				· {m.review.scoredPages(scored)}
			</span>{:else}<span class="hint">· {m.review.noReference}</span>{/if}
		{#if report.against && task}
			<!-- A comparison made from finished work: against the earlier corrections, frozen. -->
			{const said = $derived(againstText(report.against, task, m))}
			<span class="hint" title={said} aria-hidden="true">· {m.scores.againstShort}</span>
			<span class="sr-only">{said}</span>
		{/if}
	{:else if ownScore}
		<span title={m.scores.note}>{ownScore}</span>
	{:else if setups[0]?.model === ''}
		{task === 'text_extraction' ? m.ocrXml.byNoModel : m.transcripts.byNoModel}
	{:else}
		{lead?.model_version ?? setups[0]?.model ?? ''}{pieceCost(lead, m)}
	{/if}
</span>
{#if compared || corrected}
	<span class="legend">
		{#if compared}<span>
				<i class="key marker" aria-hidden="true"></i>{correction
					? m.review.legendChanged
					: m.review.legendDiffer}
			</span>{/if}
		<span><i class="key hand" aria-hidden="true"></i>{m.review.legendCorrected}</span>
	</span>
{/if}

<style>
	.score {
		margin-left: var(--space-2);
		color: var(--text-bright);
	}
	.hint {
		font-family: var(--font-ui);
		margin-left: var(--space-1);
	}
	.legend {
		display: inline-flex;
		gap: var(--space-4);
	}
	.legend > span {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
	}
	.key {
		display: inline-block;
		width: 0.875rem;
	}
	.key.marker {
		height: 0.625rem;
		border-radius: 2px;
		background: var(--marker);
	}
	.key.hand {
		height: 2px;
		background: var(--hand);
	}
	/* The legend's keys drawn as the marks are in a contrast theme (`MarkedText.svelte`). */
	@media (forced-colors: active) {
		.key {
			forced-color-adjust: none;
		}
		.key.marker {
			background: Highlight;
			outline: 1px solid CanvasText;
		}
		.key.hand {
			background: CanvasText;
		}
	}
</style>
