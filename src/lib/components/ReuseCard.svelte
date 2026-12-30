<script lang="ts">
	// A passage two documents share (#672), each as it writes it, side by side: the words that
	// differ are marked in both, alike, since neither is the original; those round it are muted.
	// Under them, what the researcher says of it, in blue once said.
	import { onMount } from 'svelte';
	import type { ReusedPassage } from '#lib/bindings/ReusedPassage.js';
	import type { ReusePlace } from '#lib/bindings/ReusePlace.js';
	import type { ReuseVerdict } from '#lib/bindings/ReuseVerdict.js';
	import { messages } from '#lib/i18n/index.js';
	import { placesOf, REUSE_VERDICTS } from '#lib/reuse.svelte.js';

	let {
		passage: p,
		number,
		ofPassage,
		onsay,
		onopen
	}: {
		passage: ReusedPassage;
		/** Its rank among those found, from 1. */
		number: number;
		/** The document asked about was asked about for one passage alone. */
		ofPassage: boolean;
		onsay: (verdict: ReuseVerdict | null, note: string) => void;
		/** Opens the review of one of the two where the passage stands. */
		onopen: (place: ReusePlace, target: string) => void;
	} = $props();
	const m = messages();
	const t = m.reuse;
	/** A passage of more words is cut short until it is asked for whole. */
	const LONG = 110;

	const long = $derived(p.shared + p.near > LONG);
	let whole = $state(false);
	// svelte-ignore state_referenced_locally
	let note = $state(p.mark?.note ?? '');
	const about = $derived(
		[
			t.words(p.shared, p.near),
			p.also_in > 0 ? t.alsoIn(p.also_in) : '',
			...(p.mark || !p.known_boilerplate ? [] : [t.known])
		].filter(Boolean)
	);

	function keepNote() {
		if (p.mark && note.trim() !== p.mark.note) onsay(p.mark.verdict, note);
	}

	// A note left by a key or the mouse's Back button is kept too.
	onMount(() => keepNote);
</script>

{#snippet side(place: ReusePlace, own: boolean)}
	{const target = $derived(`reuse:${p.id}:${own ? 'own' : 'other'}`)}
	<section class="side" aria-label={place.title}>
		<h4 dir="auto">{place.title}</h4>
		<p class="muted caption num">
			{[
				place.date,
				placesOf(place, m),
				own && ofPassage ? t.shareOfPassage(place.share) : t.share(place.share),
				place.quoted ? t.quoted : null
			]
				.filter(Boolean)
				.join(' · ')}
		</p>
		<p class={['text', { cut: long && !whole }]} dir="auto">
			<!-- prettier-ignore -->
			{#if place.from_start && !place.before}<span class="edge">{t.begins}</span>{:else}<span class="around">{place.from_start ? '' : '… '}{place.before}</span>{/if}{' '}
			{#each p.stretches as s, i (i)}
				{const words = $derived(own ? s.own : s.other)}
				{#if s.kind === 'same'}{words}{:else if words}<mark class={s.kind}>
						{words}
					</mark>{:else}<span class="gap" title={t.lacking} role="img" aria-label={t.lacking}>
						▵
					</span>{/if}{' '}
			{/each}
			<!-- prettier-ignore -->
			{#if place.to_end && !place.after}<span class="edge">{t.ends}</span>{:else}<span class="around">{place.after}{place.to_end ? '' : ' …'}</span>{/if}
		</p>
		<button
			type="button"
			class="btn sm"
			data-return-target={target}
			aria-label={`${t.open}${m.common.colon} ${place.title}, ${placesOf(place, m)}`}
			onclick={() => onopen(place, target)}
		>
			{t.open}
		</button>
	</section>
{/snippet}

<li class="passage">
	<p class="row small">
		<span class="muted num">{number}.</span>
		<span class="num" title={p.mark || !p.known_boilerplate ? undefined : t.knownHint}>
			{about.join(' · ')}
		</span>
		{#if p.mark}<span class="chip hand">{t.verdicts[p.mark.verdict]}</span>{/if}
	</p>
	<div class="sides">
		{@render side(p.own, true)}
		{@render side(p.other, false)}
	</div>
	{#if long}
		<button
			type="button"
			class="text-link small"
			aria-expanded={whole}
			onclick={() => (whole = !whole)}
		>
			{whole ? t.less : t.wholePassage}
		</button>
	{/if}
	<div class="row small said" role="group" aria-label={t.decide}>
		<span class="muted">{t.decide}{m.common.colon}</span>
		{#each REUSE_VERDICTS as v (v)}
			<button
				type="button"
				class="btn sm"
				aria-pressed={p.mark?.verdict === v}
				title={t.verdictHints[v]}
				onclick={() => onsay(p.mark?.verdict === v ? null : v, note)}
			>
				{t.verdicts[v]}
			</button>
		{/each}
		{#if p.mark}
			<input
				type="text"
				dir="auto"
				bind:value={note}
				placeholder={t.notePlaceholder}
				aria-label={t.note}
				onchange={keepNote}
			/>
		{/if}
	</div>
	{#if p.mark?.changed}
		{const mark = $derived(p.mark)}
		<p class="notice row">
			<span>{t.changed}</span>
			<button type="button" class="btn sm" onclick={() => onsay(mark.verdict, note)}>
				{t.confirm}
			</button>
		</p>
	{/if}
</li>

<style>
	.passage {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		justify-items: start;
		padding-block: var(--space-4);
		border-top: 1px solid var(--line);
	}
	.row {
		gap: var(--space-2);
	}
	.sides {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--space-3) var(--space-5);
		width: 100%;
	}
	.side {
		display: grid;
		grid-template-rows: subgrid;
		grid-row: span 4;
		justify-items: start;
		gap: var(--space-1);
	}
	h4 {
		margin: 0;
		color: var(--text-bright);
		font-size: var(--type-md);
		font-weight: 600;
		line-height: 1.35;
		overflow-wrap: anywhere;
	}
	.text {
		margin: var(--space-1) 0 var(--space-2);
		font-family: var(--font-text);
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	.text.cut {
		max-height: 15rem;
		overflow: hidden;
		mask-image: linear-gradient(#000 80%, transparent);
	}
	.around,
	.gap {
		color: var(--text-muted);
	}
	.edge {
		color: var(--text-muted);
		font-family: var(--font-ui);
		font-size: var(--type-xs);
	}
	/* The same mark in both: neither text is taken for the original. Underlined, so that the
	   difference does not rest on a tint. */
	mark {
		padding: 0 0.1em;
		border-radius: 2px;
		background: var(--found);
		color: inherit;
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
	mark.near {
		background: none;
		text-decoration-style: dotted;
	}
	.said .btn[aria-pressed='true'] {
		border-color: var(--hand);
		background: var(--hand-wash);
		color: var(--hand);
		font-weight: 600;
	}
	.said input {
		flex: 1 1 14rem;
		min-width: 0;
		max-width: 28rem;
		min-height: var(--control-sm);
	}
	.notice {
		margin: 0;
	}
	@media (max-width: 860px) {
		.sides {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
