<script lang="ts">
	// Where the translation of the page shown is worth reading again beside its original (#679), in
	// a band over both texts, so that it stays while they scroll and while the translation is
	// corrected: paragraphs that nothing seems to translate, a number or a term of the glossary it
	// does not have, an unusual length. Choosing one shows it in both texts; one the researcher
	// found right is no longer listed, and can be taken back. The next page of the document that
	// has some is a button away. All of it is told by Rust; the translation is left as it is.
	import { tick } from 'svelte';
	import Icon from './Icon.svelte';
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { TranslationDoubt } from '#lib/bindings/TranslationDoubt.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { hasPlace, type TranslationDoubts } from '#lib/translationDoubts.svelte.js';

	let {
		doubts,
		pageName,
		onshow,
		ongoto
	}: {
		doubts: TranslationDoubts;
		pageName: (page: PieceView) => string;
		/** A passage was chosen: its original has to be shown. */
		onshow: () => void;
		ongoto: (index: number) => void;
	} = $props();
	const m = messages();
	const t = m.translation;

	/** How much of a passage stands before the number or the term it is told for. */
	const BEFORE = 24;

	let root = $state<HTMLElement | null>(null);
	let rightListed = $state(false);
	$effect.pre(() => {
		void doubts.page;
		rightListed = false;
	});

	const { left, right, next } = $derived(doubts);
	const listed = $derived(rightListed ? [...left, ...right] : left);

	function why({ about }: TranslationDoubt): string {
		const quoted = m.common.quoted;
		switch (about.kind) {
			case 'paragraphs':
				return t.about.paragraphs(about.count);
			case 'number': {
				const instead = about.instead.length > 0 ? listNames(about.instead.map(quoted)) : null;
				return t.about.number(quoted(about.written), instead);
			}
			case 'term':
				return t.about.term(quoted(about.written), quoted(about.translation));
			case 'length':
				return t.about.length(about.percent);
		}
	}

	/** The words of the original it is about, from a little before the number or the term. */
	function words({ original, named }: TranslationDoubt): string {
		const passage = doubts.original.slice(original.start, original.end);
		const at = named ? named.start - original.start : 0;
		if (at <= BEFORE) return passage;
		const from = passage.indexOf(' ', at - BEFORE);
		return `…${passage.slice(from >= 0 && from < at ? from : at - BEFORE)}`;
	}

	function show(doubt: TranslationDoubt) {
		doubts.show(doubt);
		onshow();
	}

	/** Keeps what was found of one; the focus goes on to the one that takes its place. */
	async function settle(doubt: TranslationDoubt, accepted: boolean) {
		const place = listed.indexOf(doubt);
		await doubts.accept(doubt, accepted);
		await tick();
		if (document.activeElement && document.activeElement !== document.body) return;
		const buttons = [...(root?.querySelectorAll<HTMLElement>('[data-settle]') ?? [])];
		(buttons[place] ?? buttons.at(-1) ?? root?.querySelector('button'))?.focus();
	}

	/** Turns to the next page that has some, the focus on its first. */
	async function goOn(index: number) {
		ongoto(index);
		await tick();
		root?.querySelector<HTMLElement>('li button')?.focus();
	}
</script>

{#if left.length > 0 || right.length > 0 || next}
	<section class={{ some: left.length > 0 }} aria-labelledby="doubts-head" bind:this={root}>
		<header>
			<h2 id="doubts-head">{left.length > 0 ? t.title(left.length) : t.none}</h2>
			{#if left.length > 0}<p>{t.hint}</p>{/if}
			<span class="buttons">
				{#if right.length > 0}
					<button
						class="btn ghost sm"
						aria-expanded={rightListed}
						onclick={() => (rightListed = !rightListed)}
					>
						{t.foundRight(right.length)}<Icon name={rightListed ? 'up' : 'down'} size={14} />
					</button>
				{/if}
				{#if next}
					{const page = $derived(next)}
					<button class="btn ghost sm" title={t.nextHint} onclick={() => void goOn(page.index)}>
						{t.next(pageName(page))}<Icon name="chevron" size={14} />
					</button>
				{/if}
			</span>
		</header>
		{#if listed.length > 0}
			<ul>
				{#each listed as d (d.key)}
					{const on = $derived(doubts.shown?.key === d.key)}
					<li class={{ on, right: d.accepted }}>
						{#if hasPlace(d)}
							<button
								class="passage"
								id="doubt-{d.key}"
								aria-pressed={on}
								title={t.show}
								onclick={() => show(d)}
							>
								<span>{why(d)}</span>
								<span class="words" lang="" dir="auto">{words(d)}</span>
							</button>
						{:else}
							<p class="passage" id="doubt-{d.key}">{why(d)}</p>
						{/if}
						<button
							class="btn sm"
							aria-describedby="doubt-{d.key}"
							title={d.accepted ? undefined : t.rightHint}
							data-settle
							onclick={() => void settle(d, !d.accepted)}
						>
							{#if d.accepted}{t.again}{:else}<Icon name="check" size={14} />{t.right}{/if}
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</section>
{/if}

<style>
	section {
		padding: 0 var(--space-4);
		border-bottom: 1px solid var(--line);
		font-size: var(--type-sm);
	}
	/* In the colours of the notes above a text, the passages themselves on the paper. */
	section.some {
		padding-bottom: var(--space-2);
		border-color: var(--warn-border);
		background: var(--warn-wash);
	}
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 var(--space-4);
		min-height: 2.5rem;
	}
	header p {
		margin: 0;
		color: var(--text-secondary);
	}
	h2 {
		margin: 0;
		font-size: inherit;
		font-weight: 600;
		letter-spacing: normal;
		color: var(--text-secondary);
	}
	.some h2 {
		color: var(--warn-text);
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		margin-inline: auto calc(-1 * var(--space-3));
	}
	/* Some four of them, then the list scrolls: the texts below are what is read. */
	ul {
		display: grid;
		gap: 1px;
		max-height: min(10.5rem, 30vh);
		margin: 0;
		padding: 0;
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--line);
		list-style: none;
		overflow: auto;
	}
	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--space-2);
		padding-inline-end: var(--space-1);
		background: var(--paper);
	}
	li.right {
		color: var(--text-muted);
	}
	.passage {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 var(--space-3);
		min-height: 2.5rem;
		margin: 0;
		padding: var(--space-2) var(--space-3);
		border: 0;
		background: none;
		color: inherit;
		font: inherit;
		text-align: start;
	}
	button.passage {
		cursor: pointer;
	}
	button.passage:hover {
		background: var(--wash);
	}
	button.passage:focus-visible {
		outline-offset: calc(-1 * var(--focus-width));
	}
	/* The one shown in both texts carries their highlighter at its side. */
	li.on {
		box-shadow: inset 4px 0 0 var(--marker);
	}
	/* The passage's own words, on one line, so that the list stays a list. */
	.words {
		flex: 1 1 14rem;
		min-width: 0;
		overflow: hidden;
		color: var(--text-muted);
		font-family: var(--font-text);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	@media (forced-colors: active) {
		li.on {
			border-inline-start: 4px solid Highlight;
		}
	}
</style>
