<script lang="ts">
	// A text with the places where the witnesses differ marked. The reading text comes in
	// numbered lines, a number in the margin every fifth line and on every line that differs; a
	// compared text runs on as written. Where one text has words the other lacks, a narrow mark
	// stands for them. A place pointed at is shown linked in both texts. Words searched for are
	// marked in the reading text, the match gone to more strongly. The places are one tab stop
	// between them, however many there are: ← and → (Home and End) go from one to the next.
	// A table a model wrote in HTML is set as a table (`tables.ts`), its tags kept, hidden, in the
	// cells they stand by: what the page holds is the text, character for character.
	import {
		headingOf,
		directionOf,
		emphasised,
		numbered as numberedLine,
		speakerOf,
		type Entry,
		type Line
	} from '#lib/apparatus.js';
	import { lettered } from '#lib/entities.js';
	import { clearFound, markFound } from '#lib/found.js';
	import { messages } from '#lib/i18n/index.js';
	import { rovingStop, rovingTarget, scrollableByKeys } from '#lib/keys.js';
	import {
		blocksOf,
		piecesOf,
		textOf,
		type Piece,
		type ShownCell,
		type ShownTable
	} from '#lib/tables.js';

	let {
		lines = null,
		parts = [],
		speakers = [],
		entries,
		marked,
		selected,
		hovered,
		corrected = () => false,
		emptyLabel,
		controls = null,
		find = '',
		current = -1,
		stop = null,
		onfound,
		onpick,
		onmove,
		onpoint,
		onaway
	}: {
		/** The reading text, numbered by line. */
		lines?: Line[] | null;
		/** A compared text, when there are no lines. */
		parts?: Line['parts'];
		/** A transcript's speakers, whose label opening a line is set apart from the words said. */
		speakers?: string[];
		entries: Entry[];
		/** Whether the differences are highlighted, or only underlined when corrected. */
		marked: boolean;
		selected: number | null;
		hovered: number | null;
		/** Whether a place is the researcher's correction, marked in their hand. */
		corrected?: (entry: number) => boolean;
		/** What a mark with no words in it stands for, for screen readers. */
		emptyLabel: string;
		/** The id of the readings a place opens, if it opens them. */
		controls?: string | null;
		/** Words searched for, marked in the reading text. */
		find?: string;
		/** Which of them (from 0) is the match gone to. */
		current?: number;
		/** Given where the match gone to stands, each time the marks are drawn. */
		onfound?: (at: Range) => void;
		/** The place that holds the tab stop, when it is in this text; else the first. */
		stop?: number | null;
		/** A place chosen, and whether from the keyboard (Enter or Space) rather than a click. */
		onpick: (entry: number, keyboard: boolean) => void;
		/** The focus moved to a place with the arrow keys. */
		onmove?: (entry: number) => void;
		onpoint: (e: PointerEvent, entry: number) => void;
		onaway: () => void;
	} = $props();
	const m = messages();

	let root = $state<HTMLElement | null>(null);

	// The marks follow the words, the match gone to and the text as drawn.
	$effect(() => {
		if (!lines || !root || !find) return;
		const now = markFound(root, '.t', find, current);
		if (now) onfound?.(now);
		return clearFound;
	});

	/** The places in the order they stand in this text, each once though it runs over lines. */
	const order = $derived([
		...new Set(
			(lines ? lines.flatMap((l) => l.parts) : parts).flatMap((p) =>
				p.entry === null ? [] : [p.entry]
			)
		)
	]);
	const tabStop = $derived(rovingStop(order, stop));

	/** The reading text's lines, those a table runs over set together. */
	const blocks = $derived(lines ? blocksOf(lines) : []);
	/** A compared text cut at its tables; null when it holds none. */
	const run = $derived(lines ? null : piecesOf(parts));

	/** Whether words beside a table are only the space around it, with nothing to mark there. */
	const isSpace = (words: Line['parts']) =>
		textOf(words).trim() === '' && words.every((p) => p.entry === null);

	function rove(e: KeyboardEvent, id: number) {
		if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
		const to = rovingTarget(order, id, e.key);
		if (to === null) return;
		e.preventDefault();
		root?.querySelector<HTMLElement>(`[data-entry="${to}"]`)?.focus();
		onmove?.(to);
	}
</script>

<!-- Characters of the text that are kept and not shown. -->
{#snippet hidden(text: string)}<span class="kept">{text}</span>{/snippet}

<!-- Words as written; in a table's cell, an entity (`&amp;`) as the character it stands for. -->
<!-- prettier-ignore -->
{#snippet said(text: string, inCell: boolean)}{#if inCell}{#each lettered(text) as l, i (i)}{#if l.stands === null}{l.text}{:else}<span class="entity" data-stands={l.stands}>{@render hidden(l.text)}</span>{/if}{/each}{:else}{text}{/if}{/snippet}

<!-- Words between Markdown's emphasis marks set in italics or bold, the marks kept, hidden, as
	 a heading's are (#388); a place of variation is set as written. -->
<!-- prettier-ignore -->
{#snippet plain(text: string, inCell: boolean)}{#each emphasised(text) as run, r (r)}{#if run.kind === 'mark'}{@render hidden(run.text)}{:else if run.kind === 'em'}<em>{@render said(run.text, inCell)}</em>{:else if run.kind === 'strong'}<strong>{@render said(run.text, inCell)}</strong>{:else}{@render said(run.text, inCell)}{/if}{/each}{/snippet}

<!-- A place where the texts differ, over `text`; `unseen`: a table's tags alone, not shown.
	 Inline, with no white space between the parts: the text is set as written. -->
<!-- prettier-ignore -->
{#snippet mark(id: number, text: string, inCell: boolean, unseen: boolean)}{const corr = $derived(corrected(id))}{const empty = $derived(unseen || text === '')}<button class={['mark', { empty, marked, corr, on: selected === id, linked: hovered === id }]} data-entry={id} aria-expanded={controls ? selected === id : undefined} aria-controls={controls && selected === id ? controls : undefined} aria-label={empty ? emptyLabel : undefined} tabindex={tabStop === id ? 0 : -1} onclick={(e) => onpick(id, e.detail === 0)} onkeydown={(e) => rove(e, id)} onpointerenter={(e) => onpoint(e, id)} onpointerleave={onaway}>{#if unseen}{@render hidden(text)}{:else}{@render said(text, inCell)}{/if}</button>{/snippet}

<!-- prettier-ignore -->
{#snippet text(part: Line['parts'][number], inCell = false)}{#if part.entry !== null}{@render mark(part.entry, part.text, inCell, false)}{:else}{@render plain(part.text, inCell)}{/if}{/snippet}

<!-- prettier-ignore -->
{#snippet cellOf(cell: ShownCell)}{#each cell.runs as run, k (k)}{#if run.kind === 'words'}{#if run.newLine}<br />{/if}{@render text(run.part, true)}{:else if run.entry !== null}{@render mark(run.entry, run.text, true, true)}{:else}{@render hidden(run.text)}{/if}{/each}{/snippet}

<!-- A table wider than the pane scrolls on its own. -->
<!-- prettier-ignore -->
{#snippet tableOf(table: ShownTable)}<div class="table" dir={table.fromTheRight ? 'rtl' : undefined} {@attach scrollableByKeys(m.review.table, true)}><table>{#if table.caption}<caption dir={table.caption.direction}>{@render cellOf(table.caption)}</caption>{/if}<tbody>{#each table.rows as row, y (y)}<tr>{#each row as cell, x (x)}<svelte:element this={cell.heading ? 'th' : 'td'} colspan={cell.columns > 1 ? cell.columns : undefined} rowspan={cell.rows > 1 ? cell.rows : undefined} dir={cell.direction}>{@render cellOf(cell)}</svelte:element>{/each}</tr>{/each}</tbody></table></div>{/snippet}

<!-- Tables and the words around them, each on lines of its own. -->
<!-- prettier-ignore -->
{#snippet set(pieces: Piece[])}{#each pieces as piece, i (i)}{#if piece.table}{@render tableOf(piece.table)}{:else if isSpace(piece.words)}{@render hidden(textOf(piece.words))}{:else}<div class={{ 'own-direction': !lines }} dir={lines ? directionOf(piece.words) : undefined}>{#each piece.words as part, k (k)}{@render text(part)}{/each}</div>{/if}{/each}{/snippet}

{#if lines}
	<div class="text numbered" lang="" bind:this={root}>
		{#each blocks as { lines: [line, ...more], pieces }, b (b)}
			<!-- A Markdown heading's marks stay in the text, hidden; the line is set as a heading. -->
			{const heading = $derived(pieces ? null : headingOf(line))}
			<!-- A speaker's label is set apart, so the line takes the direction of the words said. -->
			{const who = $derived(heading || pieces ? null : speakerOf(line, speakers))}
			<div class={['line', { blank: line.number === 0 }]}>
				{#if [line, ...more].some((l) => numberedLine(l.number, entries))}<span
						class="n num"
						aria-hidden="true"
					>
						{line.number}
					</span>{/if}
				{#if pieces}
					<div class="t">{@render set(pieces)}</div>
				{:else}
					<!-- prettier-ignore -->
					<span class={['t', { heading }]} dir={directionOf(heading?.parts ?? who?.parts ?? line.parts)}>{#if heading}<span class="heading-mark">{heading.mark}</span>{/if}{#if who}<span class="who" dir="auto">{who.label}</span>{/if}{#each heading?.parts ?? who?.parts ?? line.parts as part, k (k)}{@render text(part)}{/each}</span>
				{/if}
			</div>
		{/each}
	</div>
{:else if run}
	<div class="text run" lang="" bind:this={root}>{@render set(run)}</div>
{:else}
	<!-- prettier-ignore -->
	<div class="text run own-direction" lang="" bind:this={root}>{#each parts as part, k (k)}{@render text(part)}{/each}</div>
{/if}

<style>
	.text {
		font-family: var(--font-text);
		font-size: var(--type-reading);
		line-height: 1.7;
		color: var(--text-body);
	}
	/* The numbers hang in the page's margin, so the text lines up with the other panes'. */
	.numbered {
		margin-left: calc(var(--space-4) - var(--space-6));
	}
	.run {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	/* Each line sits in a grid with its number, on the line's first baseline. */
	.line {
		display: grid;
		grid-template-columns: 2.25rem minmax(0, 1fr);
		column-gap: var(--space-3);
		align-items: baseline;
		min-height: 1.7em;
	}
	.line.blank {
		min-height: 0.7em;
	}
	/* Where a passage of the original that nothing translates would stand: under the line it
	   would follow, or over the first (`translationDoubts.svelte.ts`). */
	.line:global([data-gap='after']) {
		box-shadow: 0 4px 0 var(--marker);
	}
	.line:global([data-gap='before']) {
		box-shadow: 0 -4px 0 var(--marker);
	}
	/* Each line carries its own direction (`dir`, from its first letter) and starts on its own
	   side. Not `unicode-bidi: plaintext`: WebKit reads a speaker's label into the paragraph's
	   direction there, and starts the line by `direction` alone. */
	.t {
		grid-column: 2;
		text-align: start;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	/* A line written as a Markdown heading: set in bold, its marks ("# ") not shown, though
	   they stay in the text that is stored, searched and exported. */
	.t.heading {
		font-weight: 600;
	}
	.heading-mark,
	.kept {
		display: none;
	}
	.entity::before {
		content: attr(data-stands);
	}
	/* A table as it stands on its page: every cell ruled, so an empty one or one that covers
	   several is seen and can be checked. Its words wrap between them, never within one, so no
	   number is cut over two lines: a table too wide for that scrolls. */
	.table {
		margin: 0.4em 0;
		overflow-x: auto;
		white-space: normal;
		overflow-wrap: normal;
	}
	table {
		border-collapse: collapse;
		font-size: 0.92em;
		line-height: 1.45;
	}
	caption {
		padding-bottom: 0.4em;
		text-align: start;
	}
	th,
	td {
		min-width: 1.6em;
		height: 1.9em;
		padding: 0.2em 0.65em;
		border: 1px solid var(--line-strong);
		text-align: start;
		vertical-align: top;
	}
	th {
		font-weight: 600;
	}
	/* Bold from the model's marks, in the text's own weight for bold. */
	.t strong,
	.run strong {
		font-weight: 600;
	}
	.who {
		unicode-bidi: isolate;
	}
	.n {
		grid-column: 1;
		justify-self: end;
		font-family: var(--font-mono);
		font-size: 0.75rem;
		color: var(--text-faint);
	}
	.mark {
		display: inline;
		padding: 0;
		border: 0;
		border-radius: 2px;
		background: none;
		color: inherit;
		font: inherit;
		line-height: inherit;
		text-align: inherit;
		white-space: pre-wrap;
		/* Its words in their own direction, whatever the line's. */
		unicode-bidi: plaintext;
		cursor: pointer;
		transition:
			background-color 120ms ease-out,
			box-shadow 120ms ease-out;
	}
	.mark.marked {
		background: var(--marker);
		color: var(--on-marker);
		box-shadow: 0 0 0 2px var(--marker);
	}
	.mark.corr {
		background: none;
		color: inherit;
		box-shadow: none;
		text-decoration: underline;
		text-decoration-color: var(--hand);
		text-decoration-thickness: 2px;
		text-underline-offset: 0.25em;
	}
	.mark.on,
	.mark:hover,
	.mark.linked {
		box-shadow:
			0 0 0 2px var(--marker),
			0 0 0 3.5px var(--text-bright);
	}
	.mark.corr.on,
	.mark.corr:hover,
	.mark.corr.linked {
		box-shadow: none;
		background: var(--hand-wash);
	}
	/* Words one text has and the other lacks: a mark the width of a narrow letter. */
	.mark.empty::before {
		content: '';
		display: inline-block;
		width: 0.3em;
		height: 1em;
		margin: 0 0.1em;
		vertical-align: -0.15em;
		border-radius: 1px;
		background: var(--text-faint);
	}
	.mark.empty.marked {
		box-shadow: none;
		background: none;
	}
	.mark.empty.marked::before {
		background: var(--marker);
		box-shadow: 0 0 0 1px var(--on-marker);
	}
	@media (max-width: 820px) {
		.numbered {
			margin-left: calc(var(--space-2) - var(--space-4));
		}
	}
	/* A contrast theme (forced colours) drops the highlighter's fill and every shadow: the
	   differences take the theme's highlight, the one pointed at or open a ring in its text
	   colour, and words another text adds a bar in it; corrections keep their underline. */
	@media (forced-colors: active) {
		.line:global([data-gap='after']) {
			border-bottom: 4px solid Highlight;
		}
		.line:global([data-gap='before']) {
			border-top: 4px solid Highlight;
		}
		.mark.marked {
			forced-color-adjust: none;
			background: Highlight;
			color: HighlightText;
			box-shadow: 0 0 0 2px Highlight;
		}
		.mark.marked.on,
		.mark.marked:hover,
		.mark.marked.linked {
			box-shadow:
				0 0 0 2px Highlight,
				0 0 0 3.5px CanvasText;
		}
		.mark.empty::before {
			forced-color-adjust: none;
			background: GrayText;
		}
		.mark.empty.marked {
			background: none;
			box-shadow: none;
		}
		.mark.empty.marked::before {
			background: Highlight;
			box-shadow: 0 0 0 1px CanvasText;
		}
		.mark.corr {
			text-decoration-color: CanvasText;
		}
	}
</style>
