<script lang="ts">
	// A text with the places where the witnesses differ marked. The reading text comes in
	// numbered lines, a number in the margin every fifth line and on every line that differs; a
	// compared text runs on as written. Where one text has words the other lacks, a narrow mark
	// stands for them. A place pointed at is shown linked in both texts. Words searched for are
	// marked in the reading text, the match gone to more strongly. The places are one tab stop
	// between them, however many there are: ← and → (Home and End) go from one to the next.
	import {
		headingOf,
		directionOf,
		emphasised,
		numbered as numberedLine,
		speakerOf,
		type Entry,
		type Line
	} from '#lib/apparatus.js';
	import { clearFound, markFound } from '#lib/found.js';
	import { rovingStop, rovingTarget } from '#lib/keys.js';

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

	function rove(e: KeyboardEvent, id: number) {
		if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
		const to = rovingTarget(order, id, e.key);
		if (to === null) return;
		e.preventDefault();
		root?.querySelector<HTMLElement>(`[data-entry="${to}"]`)?.focus();
		onmove?.(to);
	}
</script>

<!-- Words between Markdown's emphasis marks set in italics or bold, the marks kept, hidden, as
	 a heading's are (#388); a place of variation is set as written. -->
<!-- prettier-ignore -->
{#snippet plain(text: string)}{#each emphasised(text) as run, r (r)}{#if run.kind === 'mark'}<span class="emphasis-mark">{run.text}</span>{:else if run.kind === 'em'}<em>{run.text}</em>{:else if run.kind === 'strong'}<strong>{run.text}</strong>{:else}{run.text}{/if}{/each}{/snippet}

<!-- Inline, with no white space between the parts: the text is set as written. -->
<!-- prettier-ignore -->
{#snippet text(part: Line['parts'][number])}{#if part.entry !== null}{const id = $derived(part.entry)}{const corr = $derived(corrected(id))}<button class={['mark', { empty: part.text === '', marked, corr, on: selected === id, linked: hovered === id }]} data-entry={id} aria-expanded={controls ? selected === id : undefined} aria-controls={controls && selected === id ? controls : undefined} aria-label={part.text === '' ? emptyLabel : undefined} tabindex={tabStop === id ? 0 : -1} onclick={(e) => onpick(id, e.detail === 0)} onkeydown={(e) => rove(e, id)} onpointerenter={(e) => onpoint(e, id)} onpointerleave={onaway}>{part.text}</button>{:else}{@render plain(part.text)}{/if}{/snippet}

{#if lines}
	<div class="text numbered" lang="" bind:this={root}>
		{#each lines as line, li (li)}
			<!-- A Markdown heading's marks stay in the text, hidden; the line is set as a heading. -->
			{const heading = $derived(headingOf(line))}
			<!-- A speaker's label is set apart, so the line takes the direction of the words said. -->
			{const who = $derived(heading ? null : speakerOf(line, speakers))}
			<div class={['line', { blank: line.number === 0 }]}>
				{#if numberedLine(line.number, entries)}<span class="n num" aria-hidden="true">
						{line.number}
					</span>{/if}
				<!-- prettier-ignore -->
				<span class={['t', { heading }]} dir={directionOf(heading?.parts ?? who?.parts ?? line.parts)}>{#if heading}<span class="heading-mark">{heading.mark}</span>{/if}{#if who}<span class="who" dir="auto">{who.label}</span>{/if}{#each heading?.parts ?? who?.parts ?? line.parts as part, k (k)}{@render text(part)}{/each}</span>
			</div>
		{/each}
	</div>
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
	.emphasis-mark {
		display: none;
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
