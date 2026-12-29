<script lang="ts">
	// A comparison table's rows (`MatrixRow`), wider and longer than a window: they scroll in a
	// frame, under the columns' names and beside the documents', a page of them at a time. What
	// is opened, an answer, the memos on a document or the readings of it, stands under its row
	// as wide as the frame. A row's answers are one tab stop: the arrows go along the row and up
	// and down a column, Enter opens the answer, Escape closes it and gives the focus back.
	import { onMount, tick } from 'svelte';
	import Icon from './Icon.svelte';
	import MatrixAnswer from './MatrixAnswer.svelte';
	import MatrixChoose from './MatrixChoose.svelte';
	import MatrixRow from './MatrixRow.svelte';
	import MemoPanel from './MemoPanel.svelte';
	import type { Field } from '#lib/bindings/Field.js';
	import type { MatrixPage } from '#lib/bindings/MatrixPage.js';
	import type { MatrixRow as Row } from '#lib/bindings/MatrixRow.js';
	import type { MatrixSource } from '#lib/bindings/MatrixSource.js';
	import { STEP, type Comparing, type Opened } from '#lib/comparing.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { rovingTarget } from '#lib/keys.js';
	import { shownColumns, type Compared } from '#lib/matrix.js';
	import { leaveThen } from '#lib/nav.svelte.js';
	import { nextRows } from '#lib/paging.svelte.js';

	let {
		c,
		projectId,
		page,
		compared,
		busy,
		from,
		onscroll,
		onmore,
		onchoose
	}: {
		c: Comparing;
		projectId: string;
		page: MatrixPage;
		/** The analyses shown, in the order of a row's readings. */
		compared: Compared[];
		busy: boolean;
		/** Where the table was scrolled to when it was left. */
		from: { top: number; left: number };
		onscroll: (to: { top: number; left: number }) => void;
		/** Asks for the next rows, there once it is done. */
		onmore: () => Promise<void>;
		/** Makes a reading the one that stands for its document. */
		onchoose: (document: string, of: MatrixSource) => Promise<unknown>;
	} = $props();
	const m = messages();
	const t = m.matrix;

	/** How wide a column is, in rem, by what its answers are. */
	const DOCUMENT = 15;
	const READING = 11.5;
	const WIDTH: Record<Field['kind']['type'], number> = {
		text: 18,
		choice: 10,
		choices: 12,
		list: 13,
		entries: 19,
		cited: 20
	};

	let frame = $state<HTMLElement | null>(null);
	let inner = $state(0);
	let headHeight = $state(0);
	/** The column whose answer holds a row's tab stop: the one last gone to. */
	let stop = $state<string | null>(null);

	const several = $derived(compared.length > 1);
	const widths = $derived([
		DOCUMENT,
		...compared.flatMap((of) => [READING, ...shownColumns(of).map((x) => WIDTH[x.field.kind.type])])
	]);
	const width = $derived(widths.reduce((sum, w) => sum + w, 0));
	const more = $derived(nextRows(page.kept, page.rows.length, STEP));

	/** What is opened, with the row, the analysis and the column it is of; null once one of them
	 * is no longer shown. */
	const opened = $derived.by(() => {
		const what = c.opened;
		const row = page.rows.find((r) => r.document_id === what?.document);
		if (!what || !row) return null;
		if (what.what === 'memos') return { what, row };
		const at = compared.findIndex((of) => of.analysis.id === what.analysis);
		if (at < 0) return null;
		const of = compared[at];
		const reading = row.readings[at];
		if (what.what === 'readings') return { what, row, of, reading };
		const place = shownColumns(of).findIndex((x) => x.column.id === what.column);
		const cell = reading.cells[place];
		return cell ? { what, row, of, reading, column: shownColumns(of)[place], cell } : null;
	});

	onMount(() => {
		if (!frame) return;
		frame.scrollTop = from.top;
		frame.scrollLeft = from.left;
	});

	const named = (what: Opened) => JSON.stringify(what);
	/** Gives the focus to what opens something, once it is drawn. */
	async function focusOn(what: Opened) {
		await tick();
		frame?.querySelector<HTMLElement>(`[data-opens="${CSS.escape(named(what))}"]`)?.focus();
	}

	/** Opens something under its row, or closes it; a memo being written there is asked about. */
	function toggle(what: Opened) {
		leaveThen(() => {
			c.toggle(what);
			if (!c.opened) return;
			void tick().then(() => {
				const panel = frame?.querySelector('[data-opened]');
				panel?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
				// A first memo is there to be written.
				if (what.what === 'memos') panel?.querySelector('input')?.focus();
			});
		}, 'turn');
	}

	function close() {
		const what = c.opened;
		if (!what) return;
		leaveThen(() => {
			c.toggle(what);
			void focusOn(what);
		}, 'turn');
	}

	/** From one answer of the table to another, by its keys. */
	function keys(e: KeyboardEvent, row: Row, what: Opened & { what: 'answer' }) {
		if (e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
		const answersOf = (r: Row): (Opened & { what: 'answer' })[] =>
			compared.flatMap((of, i) =>
				r.readings[i].cells.length === 0
					? []
					: shownColumns(of).map((x) => ({
							document: r.document_id,
							what: 'answer' as const,
							analysis: of.analysis.id,
							column: x.column.id
						}))
			);
		const of = answersOf(row);
		const at = of.findIndex((x) => x.column === what.column);
		let to = rovingTarget(of, of[at], e.key);
		if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
			const rows = e.key === 'ArrowDown' ? page.rows : page.rows.toReversed();
			for (const r of rows.slice(rows.indexOf(row) + 1)) {
				to = answersOf(r).find((x) => x.column === what.column) ?? null;
				if (to) break;
			}
			// Nothing above or below: the frame does not scroll away under the answer.
			e.preventDefault();
		}
		if (!to) return;
		e.preventDefault();
		stop = to.column;
		void focusOn(to);
	}

	/** Draws the next rows, and takes the focus to the first of them. */
	async function drawMore() {
		const first = page.rows.length;
		await onmore();
		await tick();
		frame?.querySelector<HTMLElement>(`[data-row="${first}"] button`)?.focus();
	}

	async function choose(row: Row, analysis: string, of: MatrixSource) {
		await onchoose(row.document_id, of);
		await tick();
		// What had the focus is gone with the readings to choose from: the row's own reading takes
		// it, or the field that looks for documents once the row is not looked for any more.
		if (document.activeElement && document.activeElement !== document.body) return;
		const at = page.rows.findIndex((r) => r.document_id === row.document_id);
		const reading = frame?.querySelector<HTMLElement>(
			`[data-row="${at}"] [data-analysis="${CSS.escape(analysis)}"] button`
		);
		(reading ?? document.querySelector<HTMLElement>('[data-find]'))?.focus();
	}
</script>

<p class="sr-only" id="comparison-keys">{t.keys}</p>
<!-- Escape anywhere in the table closes what is opened under a row, from what opened it too; a
     field typed in there keeps the key. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	class="frame"
	bind:this={frame}
	bind:clientWidth={inner}
	aria-busy={c.loading}
	style:--document="{DOCUMENT}rem"
	style:--heading="{headHeight}px"
	style:--seen={inner > 0 ? `${inner}px` : undefined}
	onscroll={(e) => onscroll({ top: e.currentTarget.scrollTop, left: e.currentTarget.scrollLeft })}
	onkeydown={(e) => {
		if (e.key !== 'Escape' || e.defaultPrevented || !opened) return;
		e.stopPropagation();
		close();
	}}
>
	<table
		class="data-table"
		style:width="{width}rem"
		aria-rowcount={page.kept + (several ? 2 : 1) + (opened ? 1 : 0)}
		aria-label={t.title}
	>
		<colgroup>
			{#each widths as w, i (i)}<col style:width="{w}rem" />{/each}
		</colgroup>
		<thead bind:clientHeight={headHeight}>
			{#if several}
				<tr class="analyses">
					<th scope="col" rowspan="2" class="document">{t.document}</th>
					{#each compared as of, i (of.analysis.id)}
						<th scope="colgroup" colspan={shownColumns(of).length + 1} class={{ next: i > 0 }}>
							<span class="group" dir="auto">{of.name}</span>
						</th>
					{/each}
				</tr>
			{/if}
			<tr>
				{#if !several}<th scope="col" class="document">{t.document}</th>{/if}
				{#each compared as of, i (of.analysis.id)}
					<th scope="col" class={{ next: i > 0 }}>{t.reading}</th>
					{#each shownColumns(of) as { column, field } (column.id)}
						<th scope="col" title={field.instructions || undefined}>
							<span dir="auto">{field.label}</span>
							{#if column.differs}<small title={t.differs}>{t.reworded}</small>{/if}
						</th>
					{/each}
				{/each}
			</tr>
		</thead>
		<tbody>
			{#each page.rows as row, i (row.document_id)}
				<MatrixRow
					{row}
					at={i}
					{projectId}
					{compared}
					decided={page.decision === 'all'}
					opened={c.opened?.document === row.document_id ? c.opened : null}
					{stop}
					{busy}
					{named}
					ontoggle={toggle}
					onkeys={(e, what) => keys(e, row, what)}
					onfocus={(column) => (stop = column)}
					onchoose={(analysis, of) => void choose(row, analysis, of)}
				/>
				{#if opened?.row === row}
					<tr class="under" data-opened>
						<td colspan={widths.length}>
							<section
								class="panel"
								id="comparison-opened"
								aria-labelledby="comparison-opened-of"
								style:width={inner > 0 ? `${inner}px` : undefined}
							>
								<div class="held">
									<div class="head">
										<h3 id="comparison-opened-of">
											{#if opened.column}
												<span dir="auto">{opened.column.field.label}</span>
											{/if}
											<span class={{ of: opened.column }} dir="auto">{row.title}</span>
										</h3>
										<button
											type="button"
											class="btn ghost sm icon"
											aria-label={m.common.close}
											onclick={close}
										>
											<Icon name="close" size={14} />
										</button>
									</div>
									{#if opened.what.what === 'memos'}
										<MemoPanel
											{projectId}
											target={{ kind: 'document', document_id: row.document_id }}
											compact
											writing={row.notes === 0}
											onchange={() => void c.load()}
										/>
									{:else if opened.cell && opened.of && opened.column}
										<MatrixAnswer
											of={opened.of}
											column={opened.column}
											reading={opened.reading}
											cell={opened.cell}
										/>
									{:else if opened.of && opened.reading}
										{const { of, reading } = $derived(opened)}
										<MatrixChoose
											title={row.title}
											analysis={of.analysis}
											readings={reading.others}
											standing={reading.of ?? null}
											{busy}
											onchoose={(to) => void choose(row, of.analysis.id, to)}
										/>
									{/if}
								</div>
							</section>
						</td>
					</tr>
				{/if}
			{/each}
		</tbody>
	</table>
</div>
{#if more > 0}
	<div class="more-rows">
		<span class="num">{m.common.shownRows(page.rows.length, page.kept)}</span>
		<button type="button" class="btn ghost sm" disabled={c.loading} onclick={drawMore}>
			{m.common.showMore(more)}
		</button>
	</div>
{/if}

<style>
	/* Its own scroll both ways, so the columns' names and the documents' stay in sight; as tall
	   as the window leaves it once the page is scrolled to it. */
	.frame {
		max-height: max(20rem, calc(100dvh - 7rem));
		overflow: auto;
		border-top: 1px solid var(--line);
		border-bottom: 1px solid var(--line);
		/* What is gone to by the keyboard stops clear of what stays in place. */
		scroll-padding: var(--heading) 0 0 var(--document);
		overscroll-behavior-x: contain;
	}
	table {
		min-width: 100%;
		table-layout: fixed;
		border-collapse: separate;
		border-spacing: 0;
	}
	thead {
		position: sticky;
		top: 0;
		z-index: 2;
		background: var(--surface-0);
	}
	th {
		vertical-align: bottom;
		overflow-wrap: anywhere;
		background: var(--surface-0);
	}
	thead .document {
		position: sticky;
		left: 0;
		z-index: 1;
		border-inline-end: 1px solid var(--line);
	}
	.analyses th {
		border-bottom-color: var(--line-soft);
	}
	.group {
		font-size: var(--type-sm);
		color: var(--text-bright);
	}
	/* Where another analysis begins, once several stand side by side. */
	.next {
		border-inline-start: 1px solid var(--line);
	}
	small {
		display: block;
		font-weight: 400;
		color: var(--text-muted);
	}
	.under td {
		padding: 0;
		background: var(--wash);
		border-bottom-color: var(--line);
	}
	.panel {
		position: sticky;
		left: 0;
		box-sizing: border-box;
		padding: var(--space-4);
	}
	.held {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		max-width: 75ch;
		font-size: var(--type-sm);
	}
	.panel .head {
		align-items: flex-start;
	}
	h3 {
		margin: 0;
		font-size: var(--type-md);
	}
	h3 .of {
		display: block;
		font-size: var(--type-sm);
		font-weight: 400;
		color: var(--text-secondary);
	}
	/* The memos stand under that heading as they are, with no section of their own. */
	.held > :global(section) {
		padding: 0;
		border: 0;
	}
	/* The frame's own hairline closes the table. */
	tbody > :global(tr:last-child > *) {
		border-bottom: 0;
	}
	.more-rows {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-3);
		color: var(--text-muted);
		font-size: var(--type-sm);
	}
	/* The narrowest windows: the documents' names would leave the answers too little. */
	@container project (max-width: 40rem) {
		.frame {
			scroll-padding-left: 0;
		}
		thead .document {
			position: static;
		}
	}
</style>
