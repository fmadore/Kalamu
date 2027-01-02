<script lang="ts">
	import MeasuredAgainst from './MeasuredAgainst.svelte';
	import TermLink from './TermLink.svelte';
	// A job's facts as one strip, cells divided by hairlines: its task, progress, models, pace,
	// cost (with the ceiling it pauses at) and date, and under them, across the strip, the error
	// rates where pages were reviewed. An imported transcript's: its task, its format and its date.
	import { siglum } from '#lib/apparatus.js';
	import type { Job } from '#lib/bindings/Job.js';
	import type { JobScores } from '#lib/bindings/JobScores.js';
	import type { JobSummary } from '#lib/bindings/JobSummary.js';
	import { formatDateTime, formatUsd, listNames, messages } from '#lib/i18n/index.js';
	import { describeScore, scoreNotes } from '#lib/scores.js';
	import { shownTask } from '#lib/shownTask.js';
	import { ceilingShown } from '#lib/spending.js';

	let {
		job,
		summary,
		spent,
		scores
	}: {
		job: Job;
		summary: JobSummary;
		/** What the job has cost over all its runs. */
		spent: number;
		/** Error rates against the pages reviewed so far, for tasks that produce text. */
		scores: JobScores | null;
	} = $props();
	const m = messages();

	/** The original format(s) an imported job came from (SRT/WebVTT or PAGE/ALTO XML). */
	const formats = $derived([
		...new Set(
			job.sources.flatMap(({ imported, imported_ocr }) =>
				imported
					? [m.transcripts.formats[imported.captions.format]]
					: imported_ocr
						? [m.ocrXml.formats[imported_ocr.format]]
						: []
			)
		)
	]);
	/** Tools / creators recorded inside imported PAGE/ALTO XML metadata, if any. */
	const creators = $derived([
		...new Set(
			job.sources.flatMap(({ imported_ocr }) =>
				imported_ocr?.creator ? [imported_ocr.creator] : []
			)
		)
	]);
	/** Each set-up's score over the whole job, in a sentence, where pages were reviewed. */
	const totals = $derived(scores ? scores.total.map((s) => describeScore(s, job.task, m)) : []);
	/** The ceiling the job pauses at, while it has one not yet reached (#281). */
	const ceiling = $derived(ceilingShown(summary));
</script>

<dl class="facts">
	<div>
		<dt>{m.jobs.task}</dt>
		<dd>{m.task[shownTask(summary)]}</dd>
	</div>
	{#if summary.imported}
		<div>
			<dt>{job.task === 'text_extraction' ? m.ocrXml.format : m.transcripts.format}</dt>
			<dd>{listNames(formats)}</dd>
		</div>
		{#if creators.length > 0}
			<div>
				<dt>{m.ocrXml.madeBy}</dt>
				<dd>{listNames(creators)}</dd>
			</div>
		{/if}
	{:else}
		<div>
			<dt>{m.jobs.pieces}</dt>
			<dd class="mono">
				{m.jobs.progress(summary.pieces_finished, summary.pieces_total)}
				{#if summary.pieces_failed > 0}<span class="fail">
						· {m.jobs.failed(summary.pieces_failed)}
					</span>{/if}
				{#if summary.pieces_truncated > 0}<span class="cut" title={m.jobs.truncatedNote}>
						· {m.jobs.truncated(summary.pieces_truncated)}
					</span>{/if}
			</dd>
		</div>
		<div class="wide">
			<dt>{m.jobs.models}</dt>
			<dd class="models">
				{#each job.setups as s, i (s.id)}
					<span>
						{#if job.setups.length > 1}<i class="siglum">{siglum(i)}</i>{/if}<span class="mono">
							{s.model}
						</span>
					</span>
				{/each}
			</dd>
		</div>
	{/if}
	{#if totals.some((t) => t !== null) || scores?.against}
		<div class="errors">
			<dt>{m.scores.title}<TermLink term="errorRates" /></dt>
			<dd class="scores">
				{#each totals as total, i (i)}
					{const notes = $derived(scores ? scoreNotes(scores.total[i], job.task, m) : [])}
					{#if total || notes.length > 0}
						<span>
							{#if job.setups.length > 1}<i class="siglum">{siglum(i)}</i>{/if}<span>
								{total ?? ''}
								{#each notes as note (note)}<span class="note">{note}</span>{/each}
							</span>
						</span>
					{/if}
				{/each}
				{#if scores?.against}
					<div class="note"><MeasuredAgainst against={scores.against} task={job.task} /></div>
				{/if}
				<span class="note">{m.scores.note}</span>
			</dd>
		</div>
	{/if}
	{#if job.settings.pace === 'economy'}
		<div>
			<dt>{m.jobs.pace}</dt>
			<dd>{m.jobs.paceName.economy}</dd>
		</div>
	{/if}
	{#if spent > 0 || ceiling !== null}
		<div>
			<dt>{m.jobs.cost}</dt>
			<dd class="mono">{formatUsd(spent)}</dd>
			{#if ceiling !== null}
				<dd class="note">{m.jobs.ceilingAhead(formatUsd(ceiling))}</dd>
			{/if}
		</div>
	{/if}
	<div>
		<dt>{m.jobs.created}</dt>
		<dd>{formatDateTime(summary.created_at)}</dd>
	</div>
</dl>

<style>
	/* Each cell draws the hairlines above and before it; those along the strip's own edge fall
	   under its border, clipped, so a cell that wraps to a new row is divided from the one
	   above it too. */
	.facts {
		display: flex;
		flex-wrap: wrap;
		margin: 0;
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		overflow: hidden;
	}
	.facts > div {
		flex: 1 1 10rem;
		display: grid;
		gap: var(--space-1);
		align-content: start;
		padding: var(--space-3) var(--space-4);
		border-left: 1px solid var(--line);
		border-top: 1px solid var(--line);
		margin: -1px 0 0 -1px;
	}
	.facts > .wide {
		flex: 2 1 14rem;
	}
	/* The error rates are sentences: a row of their own, across the strip, under the short facts. */
	.facts > .errors {
		order: 1;
		flex-basis: 100%;
	}
	dt {
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	dd {
		margin: 0;
		color: var(--text-bright);
		font-weight: 500;
	}
	.models {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-3);
	}
	.models > span {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
	}
	/* Each set-up's error rate as a sentence, then how it was counted. */
	.scores {
		display: grid;
		gap: var(--space-1);
	}
	.scores > span {
		display: inline-flex;
		align-items: baseline;
		gap: var(--space-2);
	}
	.scores .note {
		font-size: var(--type-xs);
		font-weight: 400;
		color: var(--text-muted);
	}
	/* What a comparison's score leaves out, under its sentence. */
	.scores > span > span > .note {
		display: block;
	}
	/* The ceiling ahead, quiet under the figure. */
	dd.note {
		font-size: var(--type-xs);
		font-weight: 400;
		color: var(--text-muted);
	}
	.fail {
		color: var(--danger-text);
	}
	.cut {
		color: var(--warn-text);
	}
</style>
