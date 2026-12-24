<script lang="ts">
	// Several images in New job: each a document of its own, or the pages of one document, named
	// and put in order. The order comes from the engine (the numbers in the names read as
	// numbers); the researcher moves pages with buttons, or by dragging them. Numbers that skip
	// or repeat are pointed out beside their page, never fixed. Dragging follows the pointer
	// rather than the browser's own drag and drop, which the window gives over to files dropped
	// from File Explorer or Finder (as the sidebar's jobs do).
	import ChoiceStrip from './ChoiceStrip.svelte';
	import Icon from './Icon.svelte';
	import type { ImageDocument } from '#lib/bindings/ImageDocument.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		type Grouping,
		clearedLabels,
		countedLabels,
		libraryLabels,
		movePage,
		noteTexts
	} from '#lib/pageOrder.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		grouping = $bindable(),
		doc = $bindable(),
		name = $bindable(),
		byHand = $bindable(),
		sorting,
		onnatural
	}: {
		grouping: Grouping;
		/** The document the engine made of the images, once it has. */
		doc: ImageDocument | null;
		name: string;
		/** A page was moved by the researcher since the engine last put them in order. */
		byHand: boolean;
		/** The engine is putting the pages in order. */
		sorting: boolean;
		/** Puts the pages back in the order of their names. */
		onnatural: () => void;
	} = $props();

	const m = messages();
	const g = m.newJob.grouping;
	const options = (['separate', 'one'] as const).map((value) => ({
		value,
		label: g[value],
		hint: g[`${value}_hint`]
	}));
	const pages = $derived(doc?.source.pages ?? []);
	/** Whether any page came from a library with a label of its own (#286). */
	const fromLibrary = $derived(pages.some((p) => p.origin?.label));
	const labelled = $derived(pages.some((p) => p.label?.trim()));

	/** Puts labels on the pages, in their order now, and offers to put back those they had,
	 * each to its own page wherever it has moved since. */
	function relabel(next: (string | null)[], said: string) {
		if (!doc) return;
		const byPage = (labels: (string | null)[]) => new Map(pages.map((p, i) => [p.id, labels[i]]));
		const before = byPage(pages.map((p) => p.label ?? null));
		const apply = (labels: Map<string, string | null | undefined>) => {
			if (!doc) return;
			doc.source.pages = (doc.source.pages ?? []).map((p) => ({
				...p,
				label: labels.get(p.id) ?? undefined
			}));
		};
		apply(byPage(next));
		toast(said, { action: { label: m.common.undo, run: () => apply(before) } });
	}

	/** Labels the pages after page `at` by counting on from its label, as the engine counts. */
	async function countOn(at: number) {
		const start = pages[at]?.label?.trim();
		if (!start) return;
		const after = await api.labelsAfter(start, pages.length - at - 1).catch(() => null);
		if (!after) {
			toast(g.labelsNotCounted(start), { kind: 'error' });
			return;
		}
		relabel(countedLabels(pages, at, after), g.labelsCounted(after.length));
	}

	/** A page pressed with the pointer, by its place, and where, until it is let go. */
	let press: { from: number; x: number; y: number } | null = null;
	/** The page being dragged, by its place, once the pointer moved far enough. */
	let dragged = $state<number | null>(null);
	/** The place a dragged page would go. */
	let over = $state<number | null>(null);

	function move(from: number, to: number) {
		if (!doc || from === to) return;
		doc.source.pages = movePage(pages, from, to);
		byHand = true;
	}

	/** A row pressed: with a mouse anywhere but its buttons and its label, with a finger or pen
	 * on its grip, so the list still scrolls under a finger. */
	function grab(e: PointerEvent, from: number) {
		const target = e.target as HTMLElement;
		if (e.button !== 0 || target.closest('button, input')) return;
		if (e.pointerType !== 'mouse' && !target.closest('.grip')) return;
		press = { from, x: e.clientX, y: e.clientY };
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
	}

	function carry(e: PointerEvent) {
		if (!press) return;
		if (dragged === null) {
			if (Math.hypot(e.clientX - press.x, e.clientY - press.y) < 6) return;
			dragged = press.from;
		}
		const row = document
			.elementFromPoint(e.clientX, e.clientY)
			?.closest<HTMLElement>('li[data-place]');
		if (row) over = Number(row.dataset.place);
		// Near the list's edges, the list scrolls to the pages out of view.
		const list = (e.currentTarget as HTMLElement).closest('ol');
		const box = list?.getBoundingClientRect();
		if (list && box) {
			if (e.clientY < box.top + 24) list.scrollTop -= 12;
			else if (e.clientY > box.bottom - 24) list.scrollTop += 12;
		}
	}

	/** Lets go: the page dragged goes where the pointer is, if anywhere in the list. */
	function drop() {
		if (dragged !== null && over !== null) move(dragged, over);
		cancel();
	}

	function cancel() {
		press = null;
		dragged = null;
		over = null;
	}

	/** Moves a page by a button and keeps the focus on the same button of the page moved, so the
	 * keyboard can go on moving it. */
	function step(from: number, by: -1 | 1, button: HTMLButtonElement) {
		const to = from + by;
		move(from, to);
		const which = button.dataset.move;
		requestAnimationFrame(() => {
			const list = button.closest('ol');
			const target = list?.querySelectorAll<HTMLButtonElement>(`button[data-move="${which}"]`)[to];
			const other = which === 'up' ? 'down' : 'up';
			const fallback = list?.querySelectorAll<HTMLButtonElement>(`button[data-move="${other}"]`)[
				to
			];
			(target && !target.disabled ? target : fallback)?.focus();
		});
	}
</script>

<section class="step block" aria-labelledby="grouping-title">
	<h2 id="grouping-title">{g.title}</h2>
	<ChoiceStrip bind:value={grouping} {options} />
	{#if grouping === 'one'}
		<label class="field">
			<span>{g.name}</span>
			<input type="text" bind:value={name} spellcheck="false" />
			<span class="hint">{g.nameHint}</span>
		</label>
		<div class="order-head">
			<h3 id="order-title">{g.order}</h3>
			<button class="btn sm ghost" onclick={onnatural} disabled={!doc}>
				<Icon name="replay" size={14} />{g.naturalOrder}
			</button>
		</div>
		<p class="hint">{byHand ? g.orderHintMoved : g.orderHint}</p>
		<p class="hint">
			{g.labelsHint}{#if fromLibrary}{' '}{g.labelsHintLibrary}{/if}
		</p>
		{#if doc && (fromLibrary || labelled)}
			<div class="label-actions">
				{#if fromLibrary}
					<button
						class="btn sm ghost"
						onclick={() => relabel(libraryLabels(pages), g.labelsCounted(pages.length))}
					>
						<Icon name="tag" size={14} />{g.libraryLabels}
					</button>
				{/if}
				{#if labelled}
					<button
						class="btn sm ghost"
						onclick={() => relabel(clearedLabels(pages), g.labelsCleared)}
					>
						<Icon name="close" size={14} />{g.clearLabels}
					</button>
				{/if}
			</div>
		{/if}
		{#if sorting && !doc}
			<p class="hint">{g.sorting}</p>
		{/if}
		{#if doc}
			<ol class="pages" aria-labelledby="order-title">
				{#each pages as page, i (page.id)}
					{const notes = $derived(
						noteTexts(
							doc.notes.find((n) => n.page_id === page.id),
							m
						)
					)}
					<li
						data-place={i}
						class={{
							dragging: dragged === i,
							over: over === i && dragged !== null && dragged > i,
							under: over === i && dragged !== null && dragged < i,
							noted: notes.length > 0
						}}
						onpointerdown={(e) => grab(e, i)}
						onpointermove={carry}
						onpointerup={drop}
						onpointercancel={cancel}
						onlostpointercapture={cancel}
					>
						<span class="grip" aria-hidden="true"><Icon name="grip" size={14} /></span>
						<span class="number mono">{g.position(i + 1)}</span>
						<span class="name mono">{page.file_name}</span>
						<span class="label-field">
							<input
								type="text"
								class="label-input"
								aria-label={g.label(i + 1, page.file_name)}
								placeholder={page.origin?.label ?? g.labelPlaceholder}
								maxlength="80"
								spellcheck="false"
								value={page.label ?? ''}
								oninput={(e) => {
									const value = e.currentTarget.value;
									if (doc)
										doc.source.pages = pages.map((p, j) => (j === i ? { ...p, label: value } : p));
								}}
							/>
							{#if page.label?.trim() && i < pages.length - 1}
								<button
									class="btn sm icon ghost"
									aria-label={g.labelsAfter(page.file_name)}
									title={g.labelsAfterShort}
									onclick={() => countOn(i)}
								>
									<Icon name="list" size={14} />
								</button>
							{/if}
						</span>
						<span class="moves">
							<button
								class="btn sm icon ghost"
								data-move="up"
								aria-label={g.moveUp(page.file_name)}
								title={g.moveUp(page.file_name)}
								disabled={i === 0}
								onclick={(e) => step(i, -1, e.currentTarget)}
							>
								<Icon name="up" size={14} />
							</button>
							<button
								class="btn sm icon ghost"
								data-move="down"
								aria-label={g.moveDown(page.file_name)}
								title={g.moveDown(page.file_name)}
								disabled={i === pages.length - 1}
								onclick={(e) => step(i, 1, e.currentTarget)}
							>
								<Icon name="down" size={14} />
							</button>
						</span>
						{#each notes as note (note)}
							<span class="note">{note}</span>
						{/each}
					</li>
				{/each}
			</ol>
			<p class="hint">{g.formats}</p>
		{/if}
	{/if}
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-3);
	}
	.hint {
		font-size: var(--type-xs);
		color: var(--text-muted);
		max-width: 75ch;
	}
	.field {
		display: grid;
		gap: var(--space-1);
		max-width: 40rem;
	}
	.order-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2);
	}
	.order-head h3 {
		font-size: var(--type-sm);
	}
	.pages {
		list-style: none;
		padding: 0;
		margin: 0;
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		max-height: 24rem;
		overflow-y: auto;
	}
	.pages li {
		display: grid;
		grid-template-columns: auto auto minmax(0, 1fr) minmax(8rem, 14rem) auto;
		gap: var(--space-1) var(--space-3);
		align-items: center;
		padding: var(--space-1) var(--space-2) var(--space-1) var(--space-3);
		border-top: 1px solid var(--line-soft);
		cursor: grab;
		user-select: none;
		-webkit-user-select: none;
	}
	.pages li:first-child {
		border-top: 0;
	}
	.pages li.dragging {
		opacity: 0.5;
	}
	/* Where the page dragged would go: above the row when moved up, below it when moved down. */
	.pages li.over {
		box-shadow: inset 0 2px 0 var(--ink);
	}
	.pages li.under {
		box-shadow: inset 0 -2px 0 var(--ink);
	}
	.grip {
		color: var(--text-muted);
		display: inline-flex;
		/* A finger on the grip drags the page instead of scrolling the list. */
		touch-action: none;
	}
	.number {
		font-size: var(--type-xs);
		color: var(--text-secondary);
		min-width: 4.5em;
	}
	.name {
		overflow-wrap: anywhere;
		color: var(--text-bright);
	}
	/* A page's own label (#52), typed after its file; a library's shown greyed until taken. */
	.label-field {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		min-width: 0;
	}
	.label-input {
		width: 100%;
		min-width: 0;
		font-size: var(--type-xs);
		padding: 2px var(--space-2);
		user-select: text;
		-webkit-user-select: text;
	}
	.label-actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.moves {
		display: inline-flex;
		gap: var(--space-1);
	}
	.note {
		grid-column: 3 / -1;
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-xs);
	}
	@media (prefers-reduced-motion: no-preference) {
		.pages li {
			transition: background-color 120ms ease-out;
		}
	}
</style>
