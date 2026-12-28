<script lang="ts">
	// One entry that quotes the text, as its card: what it says (a theme's name over its
	// description, an answer), its quotations as the engine found them, each with who speaks and
	// when, or its page, and what the researcher does with it. A quotation plays in its
	// transcript's review from its turn, or is shown where it stands in the text beside the
	// answers, and its page opens beside its image. What needs the researcher's eye is said in
	// words where it is: a quotation that stands in several places of the text, one whose page
	// was corrected since, words the model gave as the text's which are not, never shown as a
	// quotation. What the model wrote stays under a field corrected since. Confirm is the
	// researcher's word that the passages support the answer, taken back by a change to either.
	import Icon from './Icon.svelte';
	import type { CitedEvidence } from '#lib/bindings/CitedEvidence.js';
	import type { Field } from '#lib/bindings/Field.js';
	import { quoteStart, saidBy, type Card, type CardNote } from '#lib/cited.js';
	import type { CitedAnswers } from '#lib/citedAnswers.svelte.js';
	import { choiceLabel, messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';

	let {
		card,
		own,
		cited,
		quotable,
		onedit,
		onremove,
		onremovequote,
		onconfirm
	}: {
		card: Card;
		/** The entry's own fields. */
		own: Field[];
		cited: CitedAnswers;
		/** Whether a passage selected in the text can be added to it. */
		quotable: boolean;
		onedit: () => void;
		onremove: () => void;
		onremovequote: (quotation: number) => void;
		onconfirm: (confirmed: boolean) => void;
	} = $props();
	const m = messages();
	const c = m.cited;

	/** The entry as its buttons name it: its first words. */
	const name = $derived(card.title ? quoteStart(card.title, 10) : null);
	/** A quotation's place is doubtful until the researcher confirms the entry. */
	const doubtful = (q: CitedEvidence) => q.unsure === true && !card.confirmed;

	function wasSaid(note: CardNote): string {
		const f = own.find((x) => x.key === note.key);
		return c.modelWrote(
			note.label,
			f?.kind.type === 'choice' ? choiceLabel(f, note.value) : note.value
		);
	}
</script>

{#snippet notes()}
	{#if card.notes.length > 0}
		<div class="notes">
			{#each card.notes as note (note.key)}
				{const f = $derived(own.find((x) => x.key === note.key))}
				{#if f?.kind.type === 'choice'}
					<!-- A choice (where a theme comes from) said plainly, in the interface language. -->
					<p class="chip">{f.label} <strong>{choiceLabel(f, note.value)}</strong></p>
				{:else}
					<!-- The second field describes the first (a theme's description); any other says what
					     it is. -->
					<p class="note own-direction">
						{#if own.length > 2 && note.key !== own[1]?.key}<span class="of">
								{note.label}
							</span>{' '}{/if}{note.value}
					</p>
				{/if}
			{/each}
		</div>
	{/if}
{/snippet}

{#if card.title || card.added || card.confirmed}
	<div class="card-head">
		{#if card.title}<h3 class="own-direction">{card.title}</h3>{/if}
		{#if card.added}<span class="chip hand">{c.addedByYou}</span>{/if}
		{#if card.confirmed}<span class="chip ok">{c.confirmedByYou}</span>{/if}
	</div>
{/if}
{#if card.notesFirst}{@render notes()}{/if}
{#if card.quotes.length === 0}
	<p class="aside">{quotable ? c.noQuoteYet : c.noQuote}</p>
{:else}
	<ul class="quotes" aria-label={c.quotes}>
		{#each card.quotes as q, n (n)}
			{const said = $derived(saidBy(q))}
			{const plays = $derived(cited.recording(q) !== null)}
			{const page = $derived(cited.page(q))}
			<li data-quote={n} class={{ hand: q.added }}>
				<blockquote lang="" dir="auto">{q.quote}</blockquote>
				<div class="said">
					<button
						class="btn sm"
						data-act="open"
						aria-label={said ? (plays ? c.listenTo(said) : c.showInTextOf(said)) : undefined}
						onclick={() => cited.open(q)}
					>
						<Icon name={plays ? 'play' : 'file'} size={12} />{plays ? c.listen : c.showInText}
					</button>
					{#if page}
						<button
							class="btn sm"
							aria-label={said ? c.openPageOf(said) : undefined}
							onclick={() => go(page)}
						>
							{c.openPage}
						</button>
					{/if}
					{#if said}<span class="by" dir="auto" aria-hidden="true">{said}</span>{/if}
					{#if q.added}<span class="chip hand">{c.addedByYou}</span>{/if}
				</div>
				<!-- Beside the words it takes away, wherever the row above wraps. -->
				<button
					class="btn ghost sm icon remove"
					aria-label={c.removeQuote(quoteStart(q.quote))}
					title={c.removeQuote(quoteStart(q.quote))}
					disabled={cited.busy}
					onclick={() => onremovequote(n)}
				>
					<Icon name="close" size={14} />
				</button>
				{#if doubtful(q)}<p class="check">{c.unsure}</p>{/if}
				{#if cited.changedAt(q)}<p class="check">{c.changedSince}</p>{/if}
			</li>
		{/each}
	</ul>
{/if}
{#if !card.notesFirst}{@render notes()}{/if}
{#if card.rejected.length > 0}
	<div class="aside">
		<p>{card.quotes.length > 0 ? c.alsoNotInText : c.notInText}</p>
		<ul class="rejected">
			{#each card.rejected as words, n (n)}<li class="own-direction" lang="">{words}</li>{/each}
		</ul>
	</div>
{/if}
{#each card.theirs as note (note.key)}
	<p class="aside own-direction">{wasSaid(note)}</p>
{/each}
<div class="card-actions">
	{#if card.quotes.length > 0}
		<button
			class="btn sm confirm"
			data-act="confirm"
			aria-pressed={card.confirmed}
			aria-label={name ? c.confirmEntry(name) : c.confirmThis}
			title={card.confirmed ? c.unconfirmHint : c.confirmHint}
			disabled={cited.busy}
			onclick={() => onconfirm(!card.confirmed)}
		>
			<Icon name="check" size={12} />{c.confirm}
		</button>
	{/if}
	<button
		class="btn ghost sm"
		data-act="edit"
		aria-label={name ? c.editEntry(name) : c.editThis}
		disabled={cited.busy}
		onclick={onedit}
	>
		<Icon name="edit" size={12} />{c.edit}
	</button>
	<button
		class="btn ghost sm"
		aria-label={name ? c.removeEntry(name) : c.removeThis}
		disabled={cited.busy}
		onclick={onremove}
	>
		<Icon name="close" size={12} />{c.remove}
	</button>
</div>

<style>
	.card-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		font-family: var(--font-ui);
	}
	h3 {
		margin: 0;
		font-size: var(--type-md);
		font-weight: 600;
		color: var(--text-bright);
	}
	.notes {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-2);
	}
	.notes .chip {
		margin: 0;
		font-family: var(--font-ui);
	}
	.note {
		flex-basis: 100%;
		margin: 0;
		font-size: var(--type-md);
		color: var(--text-body);
	}
	.of {
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.quotes {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-3);
	}
	.quotes > li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		column-gap: var(--space-2);
	}
	.quotes > li > :global(*) {
		grid-column: 1 / -1;
	}
	.quotes > li > blockquote {
		grid-column: 1;
	}
	.quotes > li > .remove {
		grid-area: 1 / 2;
		align-self: start;
	}
	blockquote {
		margin: 0;
		padding-inline-start: var(--space-3);
		border-inline-start: 3px solid var(--line-strong);
		font-size: var(--type-md);
		font-style: italic;
		color: var(--text-bright);
	}
	/* French guillemets keep their no-break spaces. */
	:global(:root:lang(fr)) blockquote {
		quotes: '«\a0' '\a0»';
	}
	blockquote::before {
		content: open-quote;
	}
	blockquote::after {
		content: close-quote;
	}
	/* A quotation the researcher added: their blue rule, as every correction of theirs. */
	.hand blockquote {
		border-inline-start-color: var(--hand);
	}
	.said {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		margin-top: var(--space-1);
		padding-left: var(--space-3);
		font-family: var(--font-ui);
	}
	.by {
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	.btn.icon {
		width: var(--control-sm);
		padding: 0;
	}
	/* What to look at before trusting the quotation above it. */
	.check {
		margin: var(--space-1) 0 0 var(--space-3);
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		color: var(--warn-text);
	}
	.aside,
	.aside p {
		margin: 0;
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	/* The model's words, in no quotation marks and under no rule: they are not the text's. */
	.rejected {
		margin: var(--space-1) 0 0;
		padding-inline-start: var(--space-4);
		color: var(--text-secondary);
	}
	.card-actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		justify-content: flex-end;
		font-family: var(--font-ui);
	}
	.confirm {
		margin-inline-end: auto;
	}
	.confirm[aria-pressed='true'] {
		background: var(--ok-wash);
		color: var(--ok-text);
	}
</style>
