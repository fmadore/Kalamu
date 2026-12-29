<script lang="ts">
	// An answer of a comparison table, opened under its row: all of it, the reason given for it,
	// and for one that quotes its text, each entry with the passages it rests on, in the author's
	// own words, a step from their place in the text of its review. What it does not rest on is
	// said too: an answer that names no passage, one there is none of, one never asked. Nothing
	// here is said to be checked but what the researcher confirmed; it is changed in its review.
	import Icon from './Icon.svelte';
	import type { Field } from '#lib/bindings/Field.js';
	import type { FieldAnswer } from '#lib/bindings/FieldAnswer.js';
	import type { MatrixCell } from '#lib/bindings/MatrixCell.js';
	import type { MatrixReading } from '#lib/bindings/MatrixReading.js';
	import { asText, cardsOf, citedValue, ownFields, quoteStart, saidBy } from '#lib/cited.js';
	import { choiceLabel, formatDate, messages } from '#lib/i18n/index.js';
	import { changedAt, modelWords, promptWords, type Column, type Compared } from '#lib/matrix.js';
	import { go } from '#lib/nav.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let {
		of,
		column,
		reading,
		cell
	}: {
		of: Compared;
		column: Column;
		reading: MatrixReading;
		cell: MatrixCell;
	} = $props();
	const m = messages();
	const t = m.matrix;

	const field = $derived(column.field);
	const answer = $derived(cell.kind === 'answer' ? cell.answer : null);
	const cited = $derived(citedValue(answer?.value));
	const cards = $derived(cardsOf(cited, field));
	const apart = $derived(Math.max(cited?.unsupported?.length ?? 0, cited?.dropped ?? 0));
	/** A repeating group's rows, each with the fields it answered. */
	const rows = $derived.by(() => {
		const value = answer?.value;
		if (field.kind.type !== 'entries' || !Array.isArray(value)) return null;
		return value.filter((v): v is FieldAnswer[] => typeof v !== 'string');
	});
	const items = $derived.by(() => {
		const value = answer?.value;
		if (rows || !Array.isArray(value)) return null;
		return value.filter((v): v is string => typeof v === 'string');
	});

	const inWords = (f: Field | undefined, value: string) =>
		f?.kind.type === 'choice' ? choiceLabel(f, value) : value;

	/** Opens the review at this answer, or at one of its entries, with a passage of it shown. */
	function openReview(entry?: number, quote?: number) {
		if (!reading.of) return;
		const { job_id: jobId, source_id: sourceId, setup_id: setupId } = reading.of;
		const answer = { field: field.key, entry, quote };
		go({ name: 'review', jobId, sourceId, setupId, answer });
	}
</script>

<div class="opened">
	{#if column.column.differs && reading.states.includes('earlier_version')}
		<p class="hint">{t.differs}</p>
	{/if}

	{#if cell.kind === 'no_answer'}
		<p>{t.noAnswerHint}</p>
	{:else if cell.kind === 'not_asked'}
		<p>{t.notAskedHint}</p>
	{:else if answer}
		{#if cell.kind === 'answer' && cell.corrected}
			<p><span class="chip hand">{t.corrected}</span></p>
		{/if}
		{#if cited}
			<ol class="entries">
				{#each cards as card, e (e)}
					<li>
						{#if card.title}<h4 class="own-direction">{card.title}</h4>{/if}
						{#if card.added || card.confirmed || card.notes.length > 0}
							<div class="notes">
								{#each card.notes as note (note.key)}
									{const f = $derived(ownFields(field).find((x) => x.key === note.key))}
									{#if f?.kind.type === 'choice'}
										<span class="chip">{note.label} <strong>{inWords(f, note.value)}</strong></span>
									{:else}
										<p class="note own-direction">
											<span class="label">{note.label}{m.common.colon}</span>
											{note.value}
										</p>
									{/if}
								{/each}
								{#if card.added}<span class="chip hand">{m.cited.addedByYou}</span>{/if}
								{#if card.confirmed}<span class="chip ok">{m.cited.confirmedByYou}</span>{/if}
							</div>
						{/if}
						{#if card.quotes.length === 0}
							<p class="hint">{m.cited.noQuote}</p>
						{:else}
							<ul class="quotes" aria-label={m.cited.quotes}>
								{#each card.quotes as q, n (n)}
									{const said = $derived(saidBy(q, m))}
									<li>
										<blockquote class={['quotation', { hand: q.added }]} lang="" dir="auto">
											{q.quote}
										</blockquote>
										<div class="said">
											<button
												type="button"
												class="btn sm"
												aria-label={t.showOneOf(said || quoteStart(q.quote))}
												onclick={() => openReview(e, n)}
											>
												<Icon name="file" size={12} />{m.cited.showInText}
											</button>
											{#if said}<span dir="auto">{said}</span>{/if}
											{#if q.added}<span class="chip hand">{m.cited.addedByYou}</span>{/if}
										</div>
										{#if q.unsure && !card.confirmed}<p class="check">{m.cited.unsure}</p>{/if}
										{#if changedAt(q, reading.changed_passages)}
											<p class="check">{m.cited.changedSince}</p>
										{/if}
									</li>
								{/each}
							</ul>
						{/if}
					</li>
				{/each}
			</ol>
			{#if apart > 0}<p class="hint">{t.setApart(apart)}</p>{/if}
		{:else}
			{#if rows}
				{const own = $derived(field.kind.type === 'entries' ? field.kind.fields : [])}
				<ol class="entries">
					{#each rows as values, i (i)}
						<li>
							{#each own as f (f.key)}
								{const said = $derived(asText(values.find((v) => v.key === f.key)?.value))}
								{#if said}
									<p class="note own-direction">
										<span class="label">{f.label}{m.common.colon}</span>
										{inWords(f, said)}
									</p>
								{/if}
							{/each}
						</li>
					{/each}
				</ol>
			{:else if items}
				<ul class="items">
					{#each items as item, i (i)}
						<li class="own-direction">{choiceLabel(field, item)}</li>
					{/each}
				</ul>
			{:else}
				<p class="text own-direction">{inWords(field, asText(answer.value))}</p>
			{/if}
			{#if answer.reason}
				<p class="note own-direction">
					<span class="label">{t.reason}{m.common.colon}</span>
					{answer.reason}
				</p>
			{/if}
			<p class="hint">{t.noPassageHint}</p>
		{/if}
	{/if}

	{#if reading.of}
		<div class="from">
			<button type="button" class="btn sm" onclick={() => openReview()}>{t.openReview}</button>
			<span class="hint">
				{t.from(
					modelWords(reading.of, app.catalog),
					formatDate(reading.read_at ?? reading.of.made_at),
					reading.of.job_name
				)}
				{promptWords(of.analysis, reading.of.version, m, true)}
			</span>
		</div>
	{/if}
</div>

<style>
	.opened {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		font-size: var(--type-sm);
	}
	p,
	h4 {
		margin: 0;
	}
	h4,
	.text,
	.items,
	.note {
		font-family: var(--font-text);
		font-size: var(--type-md);
		line-height: 1.55;
		color: var(--text-body);
	}
	h4 {
		font-weight: 600;
		color: var(--text-bright);
	}
	.entries,
	.quotes {
		display: grid;
		gap: var(--space-4);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.entries > li {
		display: grid;
		gap: var(--space-2);
	}
	.entries > li + li {
		padding-top: var(--space-4);
		border-top: 1px solid var(--line);
	}
	.quotes {
		gap: var(--space-3);
	}
	.items {
		margin: 0;
		padding-inline-start: var(--space-5);
	}
	.notes {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-2);
	}
	.notes .note {
		flex-basis: 100%;
	}
	.label {
		font-family: var(--font-ui);
	}
	.said {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		margin-top: var(--space-1);
		padding-inline-start: var(--space-3);
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	.check {
		margin-inline-start: var(--space-3);
		color: var(--warn-text);
	}
	.from {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
</style>
