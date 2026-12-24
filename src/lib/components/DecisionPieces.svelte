<script lang="ts">
	// Each page of a quick decision's file with its own answers and every option's or level's
	// probability, a page refused or failed saying why: under a row of the answers' table, and
	// under a card of *Sort and decide*. Every number is the engine's.
	import type { Question } from '#lib/bindings/Question.js';
	import type { SourceDecisions } from '#lib/bindings/SourceDecisions.js';
	import { pieceName, saidWords, spread } from '#lib/decisionTable.js';
	import { failureText } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		row,
		questions,
		id = undefined
	}: { row: SourceDecisions; questions: Question[]; id?: string } = $props();
	const m = messages();
	const t = m.decisions;
	const tag = m.locale.tag;
	const questionOf = (key: string) => questions.find((q) => q.key === key);
</script>

<table {id} aria-label={t.pieces(row.file_name)}>
	<thead>
		<tr>
			<th scope="col">{t.piece}</th>
			{#each questions as q (q.key)}
				<th scope="col">{q.instructions}</th>
			{/each}
		</tr>
	</thead>
	<tbody>
		{#each row.read.pieces as p (p.index)}
			<tr>
				<th scope="row">
					{pieceName(p.piece, t)}
					{#if p.standing !== 'read'}
						<span class={['chip', { danger: p.standing !== 'waiting' }]}>
							{t.standing[p.standing]}
						</span>
					{/if}
					{#if p.error || p.reason}
						<p class="err">{failureText(p.error, p.reason, m)}</p>
					{/if}
				</th>
				{#each questions as q (q.key)}
					{const own = $derived(p.answers.find((a) => a.key === q.key)?.said)}
					<td>
						{#if own}
							{const w = $derived(saidWords(own, t, tag))}
							<span class="answer">{w.answer}</span>
							<span class="sure mono">{w.sure}</span>
							<span class="spread">{spread(own, questionOf(q.key), t, tag)}</span>
						{/if}
					</td>
				{/each}
			</tr>
		{/each}
	</tbody>
</table>

<style>
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--type-sm);
	}
	th,
	td {
		padding: var(--space-2) var(--space-3);
		text-align: left;
		vertical-align: top;
	}
	thead th {
		font-size: var(--type-xs);
		font-weight: 500;
		color: var(--text-muted);
		border-bottom: 1px solid var(--line);
		min-width: 8rem;
	}
	tbody > tr:not(:first-child) > * {
		border-top: 1px solid var(--line-soft);
	}
	tbody th {
		font-weight: 400;
		color: var(--text-bright);
	}
	.answer {
		color: var(--text-bright);
		font-weight: 500;
	}
	.sure {
		margin-left: var(--space-1);
	}
	.spread {
		display: block;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.chip {
		margin-left: var(--space-2);
	}
	.err {
		margin: var(--space-1) 0 0;
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
</style>
