<script lang="ts">
	// A step of the pipeline diagram drawn as a picture: pages, what is read or found on them,
	// a recording's pieces, a transcript. Decoration: the step's words are beside it.
	import { messages } from '#lib/i18n/index.js';
	import {
		BAR_STEP,
		BARS,
		barsOf,
		CUT_GAP,
		cutsOf,
		FLAWS,
		pieceOf,
		row,
		W,
		waveLeft,
		type Art
	} from '#lib/pipeline.js';

	let {
		kind,
		pages,
		pieces,
		pageNumbers,
		pieced
	}: {
		kind: Art;
		/** The pages the job reads. */
		pages: number;
		/** The pieces a recording is cut into. */
		pieces: number;
		/** The numbers of the pages read, when they are a sample or those chosen; empty otherwise,
		 * the pages counted from 1. */
		pageNumbers: number[];
		/** Whether a transcript is put together from several pieces. */
		pieced: boolean;
	} = $props();

	const m = messages();

	const shownPages = $derived(Math.min(pages, 3));
	/** The number under the `j`th page drawn: the page read there, else `j + 1`. */
	const pageNumber = (j: number) => pageNumbers[j] ?? j + 1;
	const shownPieces = $derived(Math.min(pieces, 5));
	const cuts = $derived(cutsOf(shownPieces));
	const bars = $derived(barsOf(cuts));
	const left = $derived(waveLeft(shownPieces));
</script>

{#snippet sheet(x: number, y: number, w: number, h: number, lines: number, ink = 'stub')}
	<rect class="paper" {x} {y} width={w} height={h} rx="2" />
	{#each { length: lines } as _, k (k)}
		<rect
			class={ink}
			x={x + 5}
			y={y + 7 + k * 6}
			width={(w - 10) * (k % 3 === 2 ? 0.6 : 1)}
			height="2"
			rx="1"
		/>
	{/each}
{/snippet}

{#snippet transcript(split: boolean)}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each [0, 1, 2, 3] as k (k)}
			{const y = $derived(8 + k * 15 + (split && k > 1 ? 4 : 0))}
			{const second = $derived(split && k > 1 ? k % 2 === 0 : k % 2 === 1)}
			<g class="grow" style="--j: {k}">
				<rect class="time" x="14" {y} width="16" height="3" rx="1" />
				<rect
					class={second ? 'speaker-2' : 'speaker-1'}
					x="36"
					y={y - 2}
					width="12"
					height="7"
					rx="2"
				/>
				<rect class="stub" x="54" {y} width={[66, 50, 58, 40][k]} height="3" rx="1.5" />
			</g>
		{/each}
		{#if split}
			<line class="rule" x1="14" x2="126" y1="40" y2="40" />
		{/if}
	</svg>
{/snippet}

{#if kind === 'entries'}
	<!-- Each page read for its articles: their titles found, and one continued overleaf. -->
	{const xs = $derived(row(shownPages + (pages > shownPages ? 1 : 0), 26, 8))}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each xs.slice(0, shownPages) as x, j (j)}
			<rect class="paper" {x} y="6" width="26" height="40" rx="2" />
			{#each [0, 1] as k (k)}
				{const y = $derived(11 + k * 17)}
				<g class="marker" style="--j: {j * 2 + k}">
					<rect class="mark" x={x + 4} y={y - 0.5} width={k === 0 ? 16 : 12} height="5" rx="1" />
					<rect class="on-mark" x={x + 6} {y} width={k === 0 ? 12 : 8} height="2" rx="1" />
				</g>
				{#each [0, 1] as l (l)}
					<rect
						class="stub grow"
						style="--j: {j * 2 + k + l * 0.4}"
						x={x + 4}
						y={y + 7 + l * 4}
						width={l === 0 ? 18 : 12}
						height="2"
						rx="1"
					/>
				{/each}
			{/each}
			<text class="num" x={x + 13} y="60">{pageNumber(j)}</text>
		{/each}
		{#if shownPages > 1}
			<!-- "Continued on page 2": the first article goes on to the next page. -->
			<path
				class="continues grow"
				style="--j: 2"
				d="M{xs[0] + 24} 40 C {xs[0] + 32} 46, {xs[1] - 6} 4, {xs[1] + 2} 12"
			/>
		{/if}
		{#if pages > shownPages}
			<text class="num" x={xs[shownPages] + 13} y="30">+{pages - shownPages}</text>
		{/if}
	</svg>
{:else if kind === 'combine'}
	<!-- The pages' readings, joined into one list: each article once, with all its pages. -->
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each [0, 1, 2] as p (p)}
			{const y = $derived(6 + p * 22)}
			<rect class="paper" x="10" {y} width="16" height="18" rx="2" />
			<rect class="mark" x="13" y={y + 4} width="10" height="3" rx="1" />
			<rect class="stub" x="13" y={y + 10} width="8" height="2" rx="1" />
			<path
				class="rule grow"
				style="--j: {p}"
				d="M28 {y + 9} C 50 {y + 9}, 52 {p < 2 ? 22 : 46}, 70 {p < 2 ? 22 : 46}"
			/>
		{/each}
		<rect class="paper" x="70" y="8" width="58" height="54" rx="2" />
		{#each [0, 1] as e (e)}
			{const y = $derived(18 + e * 24)}
			<g class="grow" style="--j: {3 + e}">
				<rect class="mark" x="75" y={y - 0.5} width="30" height="5" rx="1" />
				<rect class="on-mark" x="77" {y} width="26" height="2" rx="1" />
				<text class="num small" x="118" y={y + 4}>{e === 0 ? '1–2' : '3'}</text>
				<rect class="stub" x="75" y={y + 9} width="44" height="2" rx="1" />
			</g>
		{/each}
	</svg>
{:else if kind === 'ocr' || kind === 'correct' || kind === 'text' || kind === 'translate'}
	<!-- A page of machine-read text: its misreadings, then the same lines corrected; or a
	     page of text, then the same page written anew in another language. -->
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		<rect class="paper" x="44" y="4" width="52" height="64" rx="2" />
		{#each { length: 7 } as _, k (k)}
			<rect
				class={kind === 'ocr' || kind === 'text' ? 'print' : 'stub'}
				x="50"
				y={12 + k * 7}
				width={k % 3 === 2 ? 26 : 40}
				height="2"
				rx="1"
			/>
		{/each}
		{#each kind === 'ocr' || kind === 'correct' ? FLAWS : [] as [line, x, w], j (j)}
			{#if kind === 'ocr'}
				<rect class="flaw" x={50 + x} y={12 + line * 7 - 1} width={w} height="4" rx="1" />
			{:else}
				<g class="marker" style="--j: {j}">
					<rect
						class="mark"
						x={50 + x - 1}
						y={12 + line * 7 - 1.5}
						width={w + 2}
						height="5"
						rx="1"
					/>
					<rect class="on-mark" x={50 + x} y={12 + line * 7} width={w} height="2" rx="1" />
				</g>
			{/if}
		{/each}
	</svg>
{:else if kind === 'compare' || kind === 'beside'}
	<!-- The original and the correction side by side, each change marked in both; or the
	     original and its translation side by side, with nothing to mark between them. -->
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each [0, 1] as side (side)}
			{const x = $derived(side === 0 ? 30 : 74)}
			<rect class="paper" {x} y="4" width="36" height="50" rx="2" />
			{#each { length: 5 } as _, k (k)}
				<rect
					class={side === 0 ? 'print' : 'stub'}
					x={x + 4}
					y={11 + k * 8}
					width={k % 3 === 2 ? 18 : 28}
					height="2"
					rx="1"
				/>
			{/each}
			{#each kind === 'compare' ? [[1, 10], [3, 4]] : [] as [line, dx], j (j)}
				<rect
					class="{side === 0 ? 'flaw' : 'mark'} marker"
					style="--j: {j}"
					x={x + 4 + dx}
					y={11 + line * 8 - 1.5}
					width="10"
					height="5"
					rx="1"
				/>
			{/each}
			<text class="num" {x} dx="18" y="66">{side === 0 ? m.review.originalSiglum : 'A'}</text>
		{/each}
	</svg>
{:else if kind === 'stack' || kind === 'whole'}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{@render sheet(56, 4, 40, 54, 0)}
		{@render sheet(50, 8, 40, 54, 0)}
		<!-- A scan's print is fainter than the text a model writes. -->
		{@render sheet(44, 12, 40, 54, 7, kind === 'stack' ? 'print' : 'stub')}
		{#if kind === 'whole'}
			<!-- One piece: the whole document in one outline; what the fields ask for, found. -->
			<rect class="outline" x="38" y="1" width="64" height="70" rx="6" />
			{#each [[49, 24, 14], [62, 42, 12], [49, 54, 10]] as [x, y, w], j (j)}
				<g class="marker" style="--j: {j}">
					<rect class="mark" {x} y={y - 0.5} width={w} height="5" rx="1" />
					<rect class="on-mark" x={x + 2} y={y + 1} width={w - 4} height="2" rx="1" />
				</g>
			{/each}
		{/if}
	</svg>
{:else if kind === 'pages' || kind === 'read' || kind === 'place'}
	{const xs = $derived(row(shownPages + (pages > shownPages ? 1 : 0), 22, 8))}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each xs.slice(0, shownPages) as x, j (j)}
			<g class={kind === 'pages' ? 'fan' : ''} style="--j: {j}; --dx: {W / 2 - 11 - x}px">
				<rect class="paper" {x} y="10" width="22" height="30" rx="2" />
				{#if kind === 'place'}
					<!-- Read with where each block of text sits: a box around it. -->
					{#each [13, 26] as y, b (b)}
						<rect
							class="box marker"
							style="--j: {j * 2 + b}"
							x={x + 2}
							{y}
							width="18"
							height="11"
							rx="1"
						/>
					{/each}
				{/if}
				{#if kind === 'pages'}
					{#each [0, 1, 2, 3] as k (k)}
						<rect
							class="print"
							x={x + 4}
							y={16 + k * 5}
							width={[14, 12, 14, 8][k]}
							height="2"
							rx="1"
						/>
					{/each}
				{:else}
					<!-- Boxed, the lines fall into two blocks with a space between them. -->
					{#each [0, 1, 2, 3] as k (k)}
						<rect
							class="stub grow"
							style="--j: {j * 2 + k * 0.4}"
							x={x + 4}
							y={kind === 'place' ? 15 + k * 5 + (k > 1 ? 3 : 0) : 16 + k * 5}
							width={[14, 12, 14, 8][k]}
							height="2"
							rx="1"
						/>
					{/each}
				{/if}
				<text class="num" x={x + 11} y="56">{pageNumber(j)}</text>
			</g>
		{/each}
		{#if pages > shownPages}
			<text class="num" x={xs[shownPages] + 11} y="30">+{pages - shownPages}</text>
		{/if}
	</svg>
{:else if kind === 'joined'}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		<rect class="paper" x="40" y="2" width="60" height="68" rx="2" />
		{#each { length: Math.min(pages, 3) } as _, g (g)}
			<g class="grow" style="--j: {g}">
				<text class="num" x="49" y={16 + g * 21}>{pageNumber(g)}</text>
				<rect class="stub" x="58" y={8 + g * 21} width="34" height="2" rx="1" />
				<rect class="stub" x="58" y={13 + g * 21} width="30" height="2" rx="1" />
				<rect class="stub" x="58" y={18 + g * 21} width="20" height="2" rx="1" />
			</g>
		{/each}
	</svg>
{:else if kind === 'searchable'}
	<!-- The scan as it was, its blocks of text laid invisibly over it: a word found. -->
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{@render sheet(44, 4, 52, 64, 0)}
		{#each { length: 6 } as _, k (k)}
			<rect class="print" x="50" y={12 + k * 7} width={k % 3 === 2 ? 26 : 40} height="2" rx="1" />
		{/each}
		{#each [10, 31] as y, b (b)}
			<rect class="box marker" style="--j: {b}" x="48" {y} width="44" height="19" rx="1" />
		{/each}
		<g class="marker" style="--j: 2">
			<rect class="mark" x="58" y="38.5" width="16" height="5" rx="1" />
			<rect class="on-mark" x="60" y="40" width="12" height="2" rx="1" />
		</g>
		<g class="lens grow" style="--j: 3">
			<circle cx="92" cy="58" r="6" />
			<line x1="96.5" y1="62.5" x2="101" y2="67" />
		</g>
	</svg>
{:else if kind === 'wave' || kind === 'cut'}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each { length: shownPieces } as _, p (p)}
			<!-- Cut apart, each piece moves from where it lay in the whole recording. -->
			{const whole = $derived(((shownPieces - 1) * CUT_GAP) / 2)}
			{const shift = $derived(kind === 'cut' ? p * CUT_GAP : whole)}
			<g class={kind === 'cut' ? 'part' : ''} style="--dx: {whole - shift}px">
				{#each bars as h, k (k)}
					{#if pieceOf(cuts, k) === p}
						<rect
							class="bar"
							x={left + k * BAR_STEP + shift}
							y={30 - h / 2}
							width="2"
							height={h}
							rx="1"
						/>
					{/if}
				{/each}
				{#if kind === 'cut'}
					{const from = $derived(cuts[p - 1] ?? 0)}
					{const to = $derived(cuts[p] ?? BARS)}
					<text class="num" x={left + ((from + to) / 2) * BAR_STEP + p * CUT_GAP} y="62">
						{p === shownPieces - 1 ? pieces : p + 1}
					</text>
				{/if}
			</g>
		{/each}
	</svg>
{:else if kind === 'transcribe'}
	{const xs = $derived(row(shownPieces, 20, 6))}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		{#each xs as x, p (p)}
			<rect class="paper" {x} y="12" width="20" height="34" rx="2" />
			{#each [0, 1, 2, 3] as k (k)}
				<rect
					class="stub grow"
					style="--j: {p * 1.5 + k * 0.4}"
					x={x + 4}
					y={18 + k * 6}
					width={[12, 10, 12, 7][k]}
					height="2"
					rx="1"
				/>
			{/each}
			<text class="num" x={x + 10} y="62">{p === shownPieces - 1 ? pieces : p + 1}</text>
		{/each}
	</svg>
{:else if kind === 'transcript'}
	{@render transcript(pieced)}
{:else if kind === 'watch'}
	<svg width={W} height="72" viewBox="0 0 {W} 72">
		<rect class="paper" x="34" y="4" width="72" height="44" rx="4" />
		<path class="play" d="M64 18 L64 34 L78 26 Z" />
		<rect class="track" x="34" y="56" width="72" height="3" rx="1.5" />
		<rect class="sweep" x="34" y="56" width="72" height="3" rx="1.5" />
	</svg>
{/if}

<style>
	svg {
		max-width: 100%;
		height: auto;
		overflow: visible;
	}

	/* The drawing's marks, in the interface's tokens so they follow the theme. */
	.paper {
		fill: var(--surface-2);
		stroke: var(--line-strong);
		stroke-width: 1;
	}

	.stub {
		fill: var(--line-hover);
	}

	.print {
		fill: var(--line-strong);
	}

	.time {
		fill: var(--text-muted);
	}

	.speaker-1 {
		fill: var(--speaker-1);
	}

	.speaker-2 {
		fill: var(--speaker-2);
	}

	.rule {
		stroke: var(--line-strong);
		stroke-width: 1;
	}

	.outline {
		fill: none;
		stroke: var(--line-hover);
		stroke-width: 1.5;
	}

	/* A name the fields ask for, found: the highlighter, with ink on it as always. */
	.mark {
		fill: var(--marker);
	}

	.on-mark {
		fill: var(--on-marker);
	}

	.bar {
		fill: var(--text-secondary);
		shape-rendering: crispEdges;
	}

	.num {
		font-family: var(--font-mono);
		font-size: 12px;
		fill: var(--text-muted);
		text-anchor: middle;
	}

	.play {
		fill: var(--text-muted);
	}

	/* A misreading in machine-read text: a warning mark, which the correction turns into ink. */
	.flaw {
		fill: var(--warn-wash);
		stroke: var(--warn-text);
		stroke-width: 0.75;
	}

	/* Where a block of text sits, as a model that reports it gives it; laid over a scan, the
	   invisible text layer. */
	.box {
		fill: none;
		stroke: var(--ink);
		stroke-width: 0.75;
		stroke-dasharray: 2 1.5;
	}

	.lens circle {
		fill: var(--surface-1);
		stroke: var(--text-secondary);
		stroke-width: 1.5;
	}

	.lens line {
		stroke: var(--text-secondary);
		stroke-width: 2;
		stroke-linecap: round;
	}

	.continues {
		fill: none;
		stroke: var(--ink);
		stroke-width: 1.25;
		stroke-dasharray: 2 2;
	}

	.num.small {
		font-size: 10px;
	}

	.track {
		fill: var(--line);
	}

	.sweep {
		fill: var(--ink);
	}

	:global(.playing) .fan {
		animation: fan 520ms cubic-bezier(0.2, 0.7, 0.2, 1) calc(var(--at) + 120ms + var(--j) * 70ms)
			both;
	}

	:global(.playing) .part {
		animation: part 480ms ease-out calc(var(--at) + 160ms) both;
	}

	:global(.playing) .grow,
	:global(.playing) .marker {
		transform-box: fill-box;
		transform-origin: left center;
		animation: grow 260ms ease-out calc(var(--at) + 180ms + var(--j) * 120ms) both;
	}

	/* Marks light up after their step appears; in an analysis, the names found light up while
	   the next step fills in the fields. */
	:global(.playing) .marker {
		animation-delay: calc(var(--at) + 200ms + var(--j) * 180ms);
	}

	:global(.playing .analysis) .marker {
		animation-delay: calc(650ms + 200ms + var(--j) * 180ms);
	}

	:global(.playing) .sweep {
		transform-box: fill-box;
		transform-origin: left center;
		animation: grow 900ms ease-in-out calc(var(--at) + 150ms) both;
	}

	@keyframes fan {
		from {
			opacity: 0.4;
			transform: translateX(var(--dx));
		}
	}

	@keyframes part {
		from {
			transform: translateX(var(--dx));
		}
	}

	@keyframes grow {
		from {
			transform: scaleX(0);
		}
	}
</style>
