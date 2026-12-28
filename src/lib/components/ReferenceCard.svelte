<script lang="ts">
	// One work a document cites, in the review of its bibliography (#664): its words as printed,
	// each stretch with its page where a page break cut it; why it should be read against the page,
	// with the button that says it was; and its parts, each a field that reads as text until it is
	// pointed at. A part typed by the researcher is in their colour, the model's a button away;
	// under a dash that stands for the authors, the names it was read as. The empty parts are
	// counted and shown when asked for. What makes one reference of two, or two of one, is in its
	// menu. One left out keeps its words alone, and comes back whole.
	import ActionMenu, { type Action } from './ActionMenu.svelte';
	import Icon from './Icon.svelte';
	import ReferenceAdd from './ReferenceAdd.svelte';
	import ReferenceWords from './ReferenceWords.svelte';
	import {
		doubtText,
		placeName,
		printedWords,
		shownCells,
		startOf,
		valueText
	} from '#lib/bibliography.js';
	import type { CitedReference } from '#lib/bindings/CitedReference.js';
	import type { Field } from '#lib/bindings/Field.js';
	import type { ReferenceCell } from '#lib/bindings/ReferenceCell.js';
	import type { ReferencePart } from '#lib/bindings/ReferencePart.js';
	import { growWithText } from '#lib/caret.js';
	import { choiceLabel, messages } from '#lib/i18n/index.js';
	import { leaveThen } from '#lib/nav.svelte.js';
	import type { ReferencesReview } from '#lib/referencesReview.svelte.js';

	let {
		reference,
		columns,
		refs
	}: {
		reference: CitedReference;
		/** The columns of its rows, the parts of a reference and the researcher's own. */
		columns: Field[];
		refs: ReferencesReview;
	} = $props();
	const m = messages();
	const b = m.bibliography;

	/** Whether its empty parts are shown. */
	let all = $state(false);
	/** Where its menu is open, in the window. */
	let menu = $state<{ x: number; y: number } | null>(null);

	const number = $derived(refs.numberOf(reference.key));
	const printed = $derived(columns.find((c) => c.part === 'printed'));
	const columnOf = (cell: ReferenceCell) => columns.find((c) => c.key === cell.key);
	const labelOf = (part: ReferencePart) => columns.find((c) => c.part === part)?.label ?? part;
	const parts = $derived(shownCells(reference, all));
	const added = $derived(reference.rows[0]?.added === true);
	const standsFor = (cell: ReferenceCell) =>
		reference.repeated?.find((r) => r.part === cell.part)?.names.join('; ');

	/** A field left changed: saved, unless it reads as it did. */
	function commit(column: string, was: string, value: string, row = 0) {
		if (value !== was) void refs.set(reference.key, column, value, row);
	}

	/** Enter saves a field, as it does in a box of one line; the focus stays. Ctrl Enter saves it
	 * too, and goes on to the frame, which marks the page reviewed once it is kept. */
	function keepOnEnter(e: KeyboardEvent, column: string, was: string, row = 0) {
		if (e.key !== 'Enter' || e.isComposing) return;
		commit(column, was, (e.currentTarget as HTMLTextAreaElement).value, row);
		if (!e.ctrlKey && !e.metaKey) e.preventDefault();
	}

	/** Closes what was being typed or chosen, the focus back on the reference. */
	function cancel() {
		refs.splitting = null;
		refs.discard();
		void refs.goTo(reference.key, 'printed');
	}

	const actions = $derived.by((): Action[] => {
		const { key } = reference;
		return [
			...(number > 1 ? [{ label: b.join, run: () => void refs.join(key) }] : []),
			{ label: b.split, run: () => (refs.splitting = key) },
			{
				label: b.addAfter,
				run: () => leaveThen(() => (refs.adding = { after: key, words: '' }), 'turn')
			},
			...(added ? [{ label: b.remove, run: () => void refs.remove(key) }] : [])
		];
	});
</script>

{#snippet back(title: string, run: () => void)}
	<button class="btn ghost sm icon" aria-label={title} {title} onclick={run}>
		<Icon name="replay" size={12} />
	</button>
{/snippet}

<article
	class={['reference', { out: reference.left_out }]}
	data-ref={reference.key}
	aria-label={b.named(number, startOf(printedWords(reference)))}
	onfocusin={() => (refs.current = reference.key)}
	onpointerenter={() => (refs.pointed = reference.key)}
	onpointerleave={() => (refs.pointed = null)}
>
	<span class="n mono" aria-hidden="true">{number}</span>
	<div class="body">
		{#if refs.splitting === reference.key}
			<ReferenceWords
				{reference}
				oncut={(row, at) =>
					at === 0
						? void refs.separate(reference.key, row)
						: void refs.split(reference.key, row, reference.rows[row].printed.slice(at).trim())}
				oncancel={cancel}
			/>
		{:else}
			<div>
				{#each reference.rows as row, r (`${row.index}/${row.number}`)}
					{#if r > 0}
						<p class="cut caption">
							{#if row.index !== reference.rows[r - 1].index}{b.goesOn(placeName(row, m))}{/if}
							<button
								class="btn sm ghost"
								data-on="separate"
								onclick={() => void refs.separate(reference.key, r)}
							>
								{b.separate}
							</button>
						</p>
					{/if}
					<div class="words">
						<textarea
							class={['as-text own-direction', { hand: row.typed || row.added }]}
							rows="1"
							dir="auto"
							data-on={r === 0 ? 'printed' : undefined}
							aria-label={r === 0 ? b.printed(number) : b.printedRest(number, placeName(row, m))}
							value={row.printed}
							onkeydown={(e) => keepOnEnter(e, printed?.key ?? '', row.printed, r)}
							onchange={(e) => commit(printed?.key ?? '', row.printed, e.currentTarget.value, r)}
							{@attach (box) => {
								// Other words in the same field are measured again.
								void row.printed;
								return growWithText(box);
							}}></textarea>
						{#if row.typed && !row.added}
							{@render back(b.putBackPrinted, () => {
								void refs.putBack(reference.key, printed?.key ?? '', r);
							})}
						{/if}
					</div>
				{/each}
			</div>
		{/if}

		{#if reference.doubts.length > 0 && !reference.left_out}
			<div class={['why', { asked: reference.to_check }]}>
				<ul aria-label={b.reasons}>
					{#each reference.doubts as doubt, i (i)}
						<li>{doubtText(doubt, labelOf, m)}</li>
					{/each}
				</ul>
				{#if reference.to_check || reference.checked}
					<button
						class="btn sm check"
						data-on="check"
						aria-pressed={reference.checked}
						title={reference.checked ? b.uncheckHint : b.checkHint}
						onclick={() => void refs.check(reference.key, !reference.checked)}
					>
						<Icon name="check" size={12} />{reference.checked ? b.checked : b.check}
					</button>
				{/if}
			</div>
		{/if}

		{#if !reference.left_out}
			<div class="parts">
				{#each parts.cells as cell, i (cell.key)}
					{const column = $derived(columnOf(cell))}
					{const value = $derived(valueText(cell.value))}
					{const label = $derived(column?.label ?? cell.key)}
					{const names = $derived(standsFor(cell))}
					<div class="part">
						<span class="label" aria-hidden="true">{label}</span>
						<span class="held">
							{#if column?.kind.type === 'choice'}
								<select
									class={['as-text', { hand: cell.typed, blank: value === '' }]}
									data-on={i === 0 ? 'part' : undefined}
									aria-label={b.part(label, number)}
									{value}
									onchange={(e) => commit(cell.key, value, e.currentTarget.value)}
								>
									<option value="">{m.review.noChoice}</option>
									{#each column.kind.values as choice (choice)}
										<option value={choice}>{choiceLabel(column, choice)}</option>
									{/each}
								</select>
							{:else}
								<textarea
									class={['as-text own-direction', { hand: cell.typed, blank: value === '' }]}
									rows="1"
									cols={Math.min(Math.max(value.length, 6), 48)}
									dir="auto"
									data-on={i === 0 ? 'part' : undefined}
									aria-label={b.part(label, number)}
									{value}
									onkeydown={(e) => keepOnEnter(e, cell.key, value)}
									onchange={(e) => commit(cell.key, value, e.currentTarget.value)}
									{@attach (box) => {
										void value;
										return growWithText(box);
									}}></textarea>
							{/if}
							{#if cell.typed && !added}
								{@render back(b.putBack(label), () => void refs.putBack(reference.key, cell.key))}
							{/if}
						</span>
						{#if names && !cell.typed}
							<span class="names caption" dir="auto">{b.standsFor(names)}</span>
						{/if}
					</div>
				{/each}
			</div>
		{/if}

		<div class="foot">
			<span class="key mono" title={b.key}>{reference.key}</span>
			{#if reference.left_out}<span class="chip">{b.leftOut}</span>{/if}
			{#if added}<span class="chip hand">{b.addedByYou}</span>{/if}
			<span class="buttons">
				{#if !reference.left_out && parts.empty > 0}
					<button class="btn ghost sm empty" aria-expanded={all} onclick={() => (all = !all)}>
						{b.empty(parts.empty)}<Icon name="chevron" size={12} />
					</button>
				{/if}
				<button
					class="btn ghost sm"
					data-on="leave"
					title={reference.left_out ? undefined : b.leaveOutHint}
					onclick={() => void refs.leaveOut(reference.key, !reference.left_out)}
				>
					{reference.left_out ? b.putIn : b.leaveOut}
				</button>
				<button
					class="btn ghost sm icon"
					aria-label={b.more(number)}
					title={b.more(number)}
					aria-haspopup="menu"
					onclick={(e) => {
						const at = e.currentTarget.getBoundingClientRect();
						menu = { x: at.left, y: at.bottom + 4 };
					}}
				>
					<Icon name="more" size={14} />
				</button>
			</span>
		</div>

		{#if refs.adding?.after === reference.key}
			<ReferenceAdd {refs} oncancel={cancel} />
		{/if}
	</div>
</article>

{#if menu}
	<ActionMenu
		{actions}
		x={menu.x}
		y={menu.y}
		label={b.more(number)}
		width="min(20rem, calc(100vw - 16px))"
		onclose={() => (menu = null)}
	/>
{/if}

<style>
	.reference {
		/* A field's words stand in line with the rest, its edge outside them. */
		--edge: calc(var(--space-2) + 1px);
		display: grid;
		grid-template-columns: 2rem minmax(0, 1fr);
		padding-block: var(--space-4);
		border-bottom: 1px solid var(--line-soft);
	}
	.reference:first-child {
		padding-top: 0;
	}
	.n {
		padding-top: 0.45em;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.body {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
	}
	.words,
	.held {
		display: flex;
		align-items: start;
		gap: var(--space-1);
		margin-inline: calc(-1 * var(--edge));
	}
	.words textarea {
		flex: 1 1 auto;
		min-width: 0;
		font-family: var(--font-text);
		font-size: var(--type-lg);
		line-height: 1.5;
		color: var(--text-bright);
	}
	.cut {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		margin: 0;
		color: var(--text-muted);
	}
	/* Why it should be read against its page: amber while it waits, quiet once it was read. */
	.why {
		display: flex;
		flex-wrap: wrap;
		align-items: start;
		justify-content: space-between;
		gap: var(--space-2) var(--space-4);
		font-size: var(--type-sm);
		color: var(--text-muted);
	}
	.why.asked {
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
	}
	.why ul {
		flex: 1 1 14rem;
		min-width: 0;
		margin: 0;
		padding: 0;
		list-style: none;
		display: grid;
		gap: var(--space-1);
		overflow-wrap: anywhere;
	}
	.check[aria-pressed='true'] {
		background: var(--ok-wash);
		color: var(--ok-text);
	}
	/* The parts follow one another as words do, each as wide as what it holds. */
	.parts {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-5);
	}
	.part {
		display: grid;
		align-content: start;
		max-width: 100%;
		min-width: 0;
	}
	.label {
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.part .as-text {
		min-width: 3.5rem;
		max-width: 100%;
		font-family: var(--font-text);
		font-size: var(--type-md);
	}
	.part select.as-text {
		field-sizing: content;
		min-height: 0;
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		line-height: calc(1.55 * var(--type-md));
	}
	/* Nothing in it: its edge shows, since no word does. */
	.part .blank:not(:hover, :focus-visible) {
		border-color: var(--line);
	}
	.reference .hand {
		color: var(--hand);
	}
	.names {
		color: var(--text-secondary);
	}
	.foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
	}
	.key {
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
		margin-inline-start: auto;
	}
	.btn.icon {
		width: var(--control-sm);
		padding: 0;
	}
	.empty :global(svg) {
		transform: rotate(90deg);
	}
	.empty[aria-expanded='true'] :global(svg) {
		transform: rotate(-90deg);
	}
	.out .words textarea {
		color: var(--text-muted);
	}
</style>
