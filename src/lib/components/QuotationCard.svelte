<script lang="ts">
	// One quotation checked: its verdict, where it stands, and, when it is not word for word, the
	// draft's words above the source's with those that differ marked in both.
	import type { CheckedQuotation } from '#lib/bindings/CheckedQuotation.js';
	import type { QuotedPassage } from '#lib/bindings/QuotedPassage.js';
	import { messages } from '#lib/i18n/index.js';
	import { pieceNumber } from '#lib/pieces.js';
	import { placeOf } from '#lib/reading.svelte.js';

	let {
		quotation: q,
		single = false,
		onopen
	}: {
		quotation: CheckedQuotation;
		/** One quotation typed, with no draft to say its place in. */
		single?: boolean;
		onopen: (passage: QuotedPassage, target: string) => void;
	} = $props();
	const m = messages();
	const t = m.quotations;
	const found = $derived(q.found);
	const pageOf = (f: QuotedPassage) =>
		f.piece.kind === 'page' ? pieceNumber(f.piece, 0, m) : placeOf(f, m);
	const where = $derived(
		q.note === null
			? t.paragraph(q.paragraph)
			: q.note.endnote
				? t.endnote(q.note.number)
				: t.footnote(q.note.number)
	);
	const tone = { exact: 'ok', close: 'warn', differs: 'danger', not_found: '' } as const;
</script>

<li class="card">
	<p class="head">
		<span class="chip {tone[q.verdict]}" title={t.verdictHints[q.verdict]}>
			{t.verdicts[q.verdict]}
		</span>
		{#if !single}<span class="muted num">{q.number}. {where}</span>{/if}
		{#if found}
			<span class="title">{found.title}</span>
			<span class="muted num">{found.date ? `${found.date}, ` : ''}{placeOf(found, m)}</span>
			<button
				type="button"
				class="btn sm"
				data-return-target={`quotation:${q.number}`}
				onclick={() => onopen(found, `quotation:${q.number}`)}
				aria-label={`${t.open}${m.common.colon} ${found.title}, ${placeOf(found, m)}`}
			>
				{t.open}
			</button>
		{/if}
	</p>
	{#if found && q.verdict !== 'exact'}
		<dl>
			<dt>{t.yours}</dt>
			<dd class="text" dir="auto">
				{#each found.stretches as s, i (i)}
					{#if s.same}{s.draft}{:else if s.draft}<del>{s.draft}</del>{:else}<span
							class="gap"
							title={t.leftOut}
							role="img"
							aria-label={t.leftOut}
						>
							▵
						</span>{/if}{' '}
				{/each}
			</dd>
			<dt>{t.source}</dt>
			<dd class="text" dir="auto">
				{#each found.stretches as s, i (i)}
					{#if s.same}{s.source}{:else if s.source}<ins>{s.source}</ins>{:else}<span
							class="gap"
							title={t.added}
							role="img"
							aria-label={t.added}
						>
							▵
						</span>{/if}{' '}
				{/each}
			</dd>
		</dl>
	{:else}
		<p class="text" dir="auto">{q.text}</p>
	{/if}
	{#if q.verdict === 'not_found'}<p class="muted note">{t.verdictHints.not_found}</p>{/if}
	{#if q.cited}
		<p class="muted note cited">
			<span dir="auto">{t.cited(q.cited)}</span>
			{#if found?.page === 'agrees'}<span>{t.pages.agrees}</span>
			{:else if found?.page === 'shifted'}<span>{t.pages.shifted}</span>
			{:else if found?.page === 'differs'}<strong>{t.pages.differs(pageOf(found))}</strong>
			{:else if found?.page === 'unsure'}<span>{t.pages.unsure(pageOf(found))}</span>{/if}
		</p>
	{/if}
	{#if found?.quoted_there}<p class="muted note">{t.quotedThere}</p>{/if}
	{#if q.others.length > 0}
		<p class="muted note">
			{t.alsoIn}{m.common.colon}
			{#each q.others as o, i (o.document_id)}
				<button
					type="button"
					class="link"
					data-return-target={`quotation:${q.number}:${i}`}
					onclick={() => onopen(o, `quotation:${q.number}:${i}`)}
				>
					{o.title}
				</button>{i < q.others.length - 1 ? '; ' : ''}
			{/each}
		</p>
	{/if}
</li>

<style>
	.card {
		display: grid;
		gap: var(--space-2);
		padding-block: var(--space-3);
		border-top: 1px solid var(--line);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
	}
	.title {
		color: var(--text-bright);
		font-weight: 500;
	}
	.text {
		max-width: 44rem;
		margin: 0;
		font-family: var(--font-text);
		overflow-wrap: anywhere;
	}
	dl {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: var(--space-1) var(--space-3);
		margin: 0;
	}
	dt {
		color: var(--text-muted);
		font-size: var(--type-xs);
		line-height: 1.8;
	}
	/* Underlined in both, so that the difference does not rest on colour. */
	del,
	ins {
		padding: 0 0.1em;
		border-radius: 2px;
		color: var(--text-bright);
		font-weight: 600;
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
	del {
		background: var(--danger-wash);
	}
	ins {
		background: var(--ok-wash);
	}
	.gap {
		color: var(--text-muted);
	}
	.note {
		max-width: 44rem;
		font-size: var(--type-xs);
	}
	.cited {
		display: grid;
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font: inherit;
		text-decoration: underline;
		text-underline-offset: 0.18em;
		cursor: pointer;
	}
	@media (max-width: 640px) {
		dl {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
