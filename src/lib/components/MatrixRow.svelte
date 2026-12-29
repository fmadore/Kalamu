<script lang="ts">
	// A document's row in a comparison table: who wrote it and when, with the key it is cited by;
	// then, for each analysis, what is said of its reading and its answers, a cell each. Where no
	// reading stands, its place says why and what to do: choose one of those there are, or open
	// the job that has not read it.
	import MatrixCell from './MatrixCell.svelte';
	import MatrixChoose from './MatrixChoose.svelte';
	import type { MatrixReading } from '#lib/bindings/MatrixReading.js';
	import type { MatrixRow } from '#lib/bindings/MatrixRow.js';
	import type { MatrixSource } from '#lib/bindings/MatrixSource.js';
	import type { Opened } from '#lib/comparing.svelte.js';
	import { formatDate, messages } from '#lib/i18n/index.js';
	import { rovingStop } from '#lib/keys.js';
	import { marksOf, modelWords, shownColumns, whoWords, type Compared } from '#lib/matrix.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let {
		row,
		at,
		projectId,
		compared,
		decided,
		opened,
		stop,
		busy,
		named,
		ontoggle,
		onkeys,
		onfocus,
		onchoose
	}: {
		row: MatrixRow;
		/** Where it stands among the rows drawn, from 0. */
		at: number;
		projectId: string;
		/** The analyses shown, in the order of its readings. */
		compared: Compared[];
		/** Its decision is said: the table holds documents decided in several ways. */
		decided: boolean;
		/** What is opened under it. */
		opened: Opened | null;
		/** The column whose answer holds the tab stop. */
		stop: string | null;
		busy: boolean;
		/** What opens something, named for the focus to come back to it. */
		named: (what: Opened) => string;
		ontoggle: (what: Opened) => void;
		onkeys: (e: KeyboardEvent, what: Opened & { what: 'answer' }) => void;
		onfocus: (column: string) => void;
		onchoose: (analysis: string, of: MatrixSource) => void;
	} = $props();
	const m = messages();
	const t = m.matrix;

	const who = $derived(whoWords(row));
	const memos = $derived<Opened>({ document: row.document_id, what: 'memos' });
	/** Its answers in order, one of which holds the tab stop. */
	const order = $derived(
		compared.flatMap((of, i) =>
			row.readings[i].cells.length > 0 ? shownColumns(of).map((x) => x.column.id) : []
		)
	);
	const tabStop = $derived(rovingStop(order, stop));

	const same = (what: Opened) => opened !== null && named(opened) === named(what);
	/** The day a reading was made, never cut at a line's end. */
	const day = (at: number) => formatDate(at).replaceAll(' ', '\u00a0');
	const openReview = (of: MatrixSource) =>
		go({ name: 'review', jobId: of.job_id, sourceId: of.source_id, setupId: of.setup_id });
</script>

{#snippet none(of: Compared, reading: MatrixReading)}
	<!-- Why no answer stands: in the answers' place, kept in sight as they scroll. -->
	<div class="none">
		{#if reading.states.includes('to_choose')}
			<MatrixChoose
				title={row.title}
				analysis={of.analysis}
				readings={reading.others}
				{busy}
				onchoose={(to) => onchoose(of.analysis.id, to)}
			/>
		{:else if reading.of && reading.states.includes('failed')}
			{const job = $derived(reading.of)}
			<p>{t.why.failed(job.job_name)}</p>
			<button class="link" onclick={() => go({ name: 'jobs', jobId: job.job_id })}>
				{m.handoff.openWaiting}
			</button>
		{:else if reading.of && reading.states.includes('waiting')}
			{const job = $derived(reading.of)}
			<p>{t.why.waiting(job.job_name)}</p>
			<button class="link" onclick={() => go({ name: 'jobs', jobId: job.job_id })}>
				{m.handoff.openWaiting}
			</button>
		{:else}
			<p class="muted">{t.why.not_read}</p>
		{/if}
	</div>
{/snippet}

<tr data-row={at}>
	<th scope="row" class="document">
		<button
			type="button"
			class="link title"
			dir="auto"
			onclick={() => go({ name: 'projects', projectId, documentId: row.document_id })}
		>
			{row.title}
		</button>
		{#if who}<span class="who" dir="auto">{who}</span>{/if}
		{#if row.citation_key}<span class="mono key">{row.citation_key}</span>{/if}
		{#if decided && row.decision}
			<span><span class="chip">{m.handoff.decided[row.decision]}</span></span>
		{/if}
		<button
			type="button"
			class={['link memos', { hand: row.notes > 0 }]}
			aria-label={row.notes > 0
				? `${t.memos(row.notes)}${m.common.colon} ${row.title}`
				: t.memosOn(row.title)}
			aria-expanded={same(memos)}
			aria-controls={same(memos) ? 'comparison-opened' : undefined}
			data-opens={named(memos)}
			onclick={() => ontoggle(memos)}
		>
			{row.notes > 0 ? t.memos(row.notes) : t.addMemo}
		</button>
	</th>
	{#each compared as of, i (of.analysis.id)}
		{const reading = $derived(row.readings[i])}
		{const columns = $derived(shownColumns(of))}
		{const stands = $derived(reading.states.includes('read'))}
		{const readings = $derived<Opened>({
			document: row.document_id,
			what: 'readings',
			analysis: of.analysis.id
		})}
		<td class={['reading', { next: i > 0 }]} data-analysis={of.analysis.id}>
			{#each marksOf(reading, m) as mark (mark.state)}
				<span>
					<span class={['chip', mark.tone]} title={t.stateHints[mark.state]}>{mark.words}</span>
				</span>
			{/each}
			{#if reading.of && stands}
				{const from = $derived(reading.of)}
				<span class="by">
					{t.readBy(modelWords(from, app.catalog), day(reading.read_at ?? from.made_at))}
				</span>
				<button
					type="button"
					class="link"
					aria-label={t.openReviewOf(row.title)}
					onclick={() => openReview(from)}
				>
					{t.openReview}
				</button>
				{#if reading.others.length > 0}
					<button
						type="button"
						class="link"
						aria-label={t.otherReadingsOf(reading.others.length, row.title)}
						aria-expanded={same(readings)}
						aria-controls={same(readings) ? 'comparison-opened' : undefined}
						data-opens={named(readings)}
						onclick={() => ontoggle(readings)}
					>
						{t.otherReadings(reading.others.length)}
					</button>
				{/if}
			{:else if columns.length === 0}
				{@render none(of, reading)}
			{/if}
		</td>
		{#if reading.cells.length === 0 && columns.length > 0}
			<td colspan={columns.length}>{@render none(of, reading)}</td>
		{:else}
			{#each columns as { column, field }, n (column.id)}
				{const what = $derived({
					document: row.document_id,
					what: 'answer' as const,
					analysis: of.analysis.id,
					column: column.id
				})}
				<td class="cell">
					<MatrixCell
						cell={reading.cells[n]}
						{field}
						open={same(what)}
						stop={tabStop === column.id}
						opens={named(what)}
						onopen={() => ontoggle(what)}
						onkeydown={(e) => onkeys(e, what)}
						onfocus={() => onfocus(column.id)}
					/>
				</td>
			{/each}
		{/if}
	{/each}
</tr>

<style>
	.document,
	td {
		padding: var(--space-3) var(--space-2);
		border-bottom: 1px solid var(--line-soft);
		vertical-align: top;
		text-align: start;
		overflow-wrap: anywhere;
	}
	/* In sight as the answers go by beside it, which its edge cuts. */
	.document {
		position: sticky;
		left: 0;
		z-index: 1;
		border-inline-end: 1px solid var(--line);
		background: var(--surface-0);
		font-weight: 400;
		color: var(--text-secondary);
	}
	.document,
	.reading {
		font-size: var(--type-xs);
	}
	.document > :global(*),
	.reading > :global(*) {
		display: block;
		width: fit-content;
		max-width: 100%;
		text-align: start;
	}
	.document > :global(* + *),
	.reading > :global(* + *) {
		margin-top: var(--space-1);
	}
	.title {
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-bright);
	}
	.who {
		color: var(--text-body);
	}
	.key {
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	/* The researcher's own notes, in their colour once there are some. */
	.memos {
		color: var(--text-secondary);
	}
	.memos.hand {
		color: var(--hand);
	}
	.by {
		color: var(--text-secondary);
	}
	.next {
		border-inline-start: 1px solid var(--line);
	}
	.cell {
		padding: 0;
		height: 1px;
	}
	.none {
		position: sticky;
		left: calc(var(--document) + var(--space-2));
		display: grid;
		justify-items: start;
		gap: var(--space-2);
		width: fit-content;
		/* Within the frame, beside the document's name and its reading. */
		max-width: min(40rem, max(16rem, calc(var(--seen, 60rem) - var(--document) - 13.5rem)));
		font-size: var(--type-sm);
	}
	.reading .none {
		position: static;
	}
	.none p {
		margin: 0;
	}
	@container project (max-width: 40rem) {
		.document {
			position: static;
		}
		.none {
			left: var(--space-2);
		}
	}
</style>
