<script lang="ts">
	// How a task's work is split and put back together, drawn with the user's own files once
	// they are added: a PDF's pages, a recording's pieces, the prompt's fields, the model that
	// combines a table of contents' pages. It plays once when
	// a task is chosen and on request; at rest, and under reduced motion, it shows its last frame.
	// Each step is a list item with its words, so the drawing itself is only decoration.
	import Icon from './Icon.svelte';
	import type { InspectedFile } from '#lib/bindings/InspectedFile.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Mode, YoutubeAsk } from '#lib/newJob.js';
	import {
		BAR_STEP,
		BARS,
		barsOf,
		CUT_GAP,
		cutsOf,
		diagramSources,
		fieldNamesOf,
		FLAWS,
		pageCount,
		pieceCount,
		pieceOf,
		recordPages,
		row,
		stagesFor,
		tableRows,
		tocRows,
		videoOf,
		W,
		waveLeft,
		type Art
	} from '#lib/pipeline.js';

	let {
		mode,
		ask = 'transcript',
		files,
		fields,
		records = false,
		models,
		mergeModels = [],
		searchable = [],
		untimed = [],
		sample = null,
		samplePageNumbers = [],
		pieceMinutes,
		play
	}: {
		mode: Mode;
		/** What a YouTube video is asked for: a transcript, or a description or summary drawn
		 * as an analysis's fields. */
		ask?: YoutubeAsk;
		files: InspectedFile[];
		/** The chosen prompt's fields, for an analysis or a table of contents' entries; for
		 * records, their columns. */
		fields: string[];
		/** Whether the analysis is records: one row per entry, read page by page. */
		records?: boolean;
		/** Names of the chosen models. */
		models: string[];
		/** Names of the models that combine a table of contents' pages. */
		mergeModels?: string[];
		/** Names of the chosen models that report where text sits, so a searchable PDF can be
		 * written: none when they return text only. */
		searchable?: string[];
		/** Names of the chosen transcription models that give no timestamps. */
		untimed?: string[];
		/** Pages of each document a sample reads (*Try on a few pages first*); null for all. */
		sample?: number | null;
		/** The page numbers the sample reads of the first document, as the engine chooses them
		 * (spread through it, #215); empty while not known, the pages then counted from 1. */
		samplePageNumbers?: number[];
		/** How long a recording's pieces are with the models chosen, in minutes; twenty while
		 * not known. */
		pieceMinutes?: number;
		/** Counts the times a task was chosen; each one plays the diagram again. */
		play: number;
	} = $props();

	const m = messages();

	let replays = $state(0);
	const run = $derived(play + replays);

	const sources = $derived(diagramSources(files));
	const first = $derived(sources[0]);
	const fieldNames = $derived(fieldNamesOf(fields, m));
	const stages = $derived(
		stagesFor(
			{
				mode,
				ask,
				files,
				fields,
				records,
				models,
				mergeModels,
				searchable,
				untimed,
				pieceMinutes
			},
			m
		)
	);

	/** The pages the job reads: a sample's few, not the document's. */
	const pages = $derived(sample === null ? pageCount(first) : Math.min(pageCount(first), sample));
	const pieces = $derived(pieceCount(first));
	const shownPages = $derived(Math.min(pages, 3));
	/** The number under the `j`th page drawn: the page the sample reads there, else `j + 1`. */
	const pageNumber = (j: number) => samplePageNumbers[j] ?? j + 1;
	const shownPieces = $derived(Math.min(pieces, 5));

	const cuts = $derived(cutsOf(shownPieces));
	const bars = $derived(barsOf(cuts));
	const left = $derived(waveLeft(shownPieces));
	const video = $derived(videoOf(first));
	const toc = $derived(tocRows(pages, m));
	const rows = $derived(tableRows(sources, m));
</script>

<figure class="diagram" class:playing={run > 0}>
	<figcaption class="head">
		<span class="title">{m.pipeline.title}</span>
		<button class="btn sm ghost replay" onclick={() => replays++}>
			<Icon name="replay" size={14} />{m.pipeline.replay}
		</button>
	</figcaption>
	{#key run}
		<ol
			class="stages"
			class:analysis={mode === 'analysis' && !records}
			class:records={mode === 'analysis' && records}
			class:contents={mode === 'contents'}
			style="--n: {stages.length}"
		>
			{#each stages as stage, i (stage.art)}
				<li class="stage" style="--i: {i}">
					{#if i > 0}<span class="connector">
							<Icon name={stage.also ? 'plus' : 'chevron'} size={14} />
						</span>{/if}
					<div class="art" aria-hidden="true">
						{@render art(stage.art)}
					</div>
					<p class="caption">{stage.caption}</p>
					{#each stage.detail ?? [] as line (line)}<p class="detail mono" title={line}>
							{line}
						</p>{/each}
					{#if stage.note}<p class="note">{stage.note}</p>{/if}
				</li>
			{/each}
		</ol>
	{/key}
</figure>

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
			{@const y = 8 + k * 15 + (split && k > 1 ? 4 : 0)}
			{@const second = split && k > 1 ? k % 2 === 0 : k % 2 === 1}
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

{#snippet art(kind: Art)}
	{#if kind === 'entries'}
		<!-- Each page read for its articles: their titles found, and one continued overleaf. -->
		{@const xs = row(shownPages + (pages > shownPages ? 1 : 0), 26, 8)}
		<svg width={W} height="72" viewBox="0 0 {W} 72">
			{#each xs.slice(0, shownPages) as x, j (j)}
				<rect class="paper" {x} y="6" width="26" height="40" rx="2" />
				{#each [0, 1] as k (k)}
					{@const y = 11 + k * 17}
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
				{@const y = 6 + p * 22}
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
				{@const y = 18 + e * 24}
				<g class="grow" style="--j: {3 + e}">
					<rect class="mark" x="75" y={y - 0.5} width="30" height="5" rx="1" />
					<rect class="on-mark" x="77" {y} width="26" height="2" rx="1" />
					<text class="num small" x="118" y={y + 4}>{e === 0 ? '1–2' : '3'}</text>
					<rect class="stub" x="75" y={y + 9} width="44" height="2" rx="1" />
				</g>
			{/each}
		</svg>
	{:else if kind === 'toc'}
		{@const columns = fieldNames.slice(0, 1)}
		<table class="table toc">
			<thead>
				<tr>
					<th>{m.review.entryTitle}</th>
					<th>{m.review.entryPages}</th>
					{#each columns as name, j (j)}<th>{name}</th>{/each}
				</tr>
			</thead>
			<tbody>
				{#each toc as entry, r (r)}
					<tr class="grow-row" style="--j: {r}">
						<td>{entry.title}</td>
						<td class="mono">{entry.pages}</td>
						{#each columns as _, j (j)}<td><span class="value"></span></td>{/each}
					</tr>
				{/each}
			</tbody>
		</table>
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
				{@const x = side === 0 ? 30 : 74}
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
		{@const xs = row(shownPages + (pages > shownPages ? 1 : 0), 22, 8)}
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
	{:else if kind === 'fields'}
		<!-- One document's answers, under its name: one row of the table to come. -->
		<div class="card">
			<p class="card-head" class:mono={sources.length > 0}>{rows[0]}</p>
			<dl>
				{#each fieldNames.slice(0, 3) as name, j (j)}
					<div class="field">
						<dt>{name}</dt>
						<dd>
							{#if j === 0}
								<span class="value grow" style="--j: {j}; width: 90%"></span>
							{:else}
								{#each { length: j % 2 === 1 ? 2 : 1 } as _, k (k)}
									<span class="chip-stub grow" style="--j: {j + k * 0.4}"></span>
								{/each}
							{/if}
						</dd>
					</div>
				{/each}
			</dl>
		</div>
	{:else if kind === 'table'}
		{@const columns = fieldNames.slice(0, 3)}
		<table class="table" style="--cols: {columns.length}">
			<thead>
				<tr>
					<th></th>
					{#each columns as name, j (j)}<th>{name}</th>{/each}
				</tr>
			</thead>
			<tbody>
				{#each rows as name, r (r)}
					<tr class="grow-row" style="--j: {r}">
						<td class:mono={sources.length > 0}>{name}</td>
						{#each columns as _, j (j)}
							<td>
								{#if j === 0}<span class="value"></span>
								{:else}<span class="chips">
										{#each { length: j % 2 === 1 ? 2 : 1 } as _, k (k)}<span class="chip-stub"
											></span>{/each}
									</span>{/if}
							</td>
						{/each}
					</tr>
				{/each}
				{#if sources.length > 3}
					<tr>
						<td class="mono" colspan={columns.length + 1}>+{sources.length - 2}</td>
					</tr>
				{/if}
			</tbody>
		</table>
	{:else if kind === 'rows'}
		<!-- Records: a row per entry, under the page it is on, its columns filled in. -->
		{@const columns = fieldNames.slice(0, 2)}
		<table class="table rows">
			<thead>
				<tr>
					<th>{m.pipeline.recordsPage}</th>
					{#each columns as name, j (j)}<th>{name}</th>{/each}
				</tr>
			</thead>
			<tbody>
				{#each recordPages(pages) as page, r (r)}
					<tr class="grow-row" style="--j: {r}">
						<td class="mono">{page}</td>
						{#each columns as _, j (j)}<td><span class="value"></span></td>{/each}
					</tr>
				{/each}
			</tbody>
		</table>
	{:else if kind === 'wave' || kind === 'cut'}
		<svg width={W} height="72" viewBox="0 0 {W} 72">
			{#each { length: shownPieces } as _, p (p)}
				<!-- Cut apart, each piece moves from where it lay in the whole recording. -->
				{@const whole = ((shownPieces - 1) * CUT_GAP) / 2}
				{@const shift = kind === 'cut' ? p * CUT_GAP : whole}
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
						{@const from = cuts[p - 1] ?? 0}
						{@const to = cuts[p] ?? BARS}
						<text class="num" x={left + ((from + to) / 2) * BAR_STEP + p * CUT_GAP} y="62">
							{p === shownPieces - 1 ? pieces : p + 1}
						</text>
					{/if}
				</g>
			{/each}
		</svg>
	{:else if kind === 'transcribe'}
		{@const xs = row(shownPieces, 20, 6)}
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
		{@render transcript(mode === 'audio_transcription' && pieces > 1)}
	{:else if kind === 'link'}
		<div class="link"><Icon name="link" size={14} /><span class="mono">{video}</span></div>
	{:else if kind === 'send'}
		<!-- The two icons and the wire share the first row, the names the second, so a name that
		     wraps (This computer, Cet ordinateur) never moves an icon off the wire's line. -->
		<div class="send">
			<span class="end-icon"><Icon name="laptop" size={20} /></span>
			<span class="wire"><span class="dot"></span></span>
			<span class="end-icon"><Icon name="cloud" size={20} /></span>
			<span class="end-name">{m.pipeline.thisPc}</span>
			<span class="end-name last">{m.pipeline.google}</span>
		</div>
	{:else if kind === 'watch'}
		<svg width={W} height="72" viewBox="0 0 {W} 72">
			<rect class="paper" x="34" y="4" width="72" height="44" rx="4" />
			<path class="play" d="M64 18 L64 34 L78 26 Z" />
			<rect class="track" x="34" y="56" width="72" height="3" rx="1.5" />
			<rect class="sweep" x="34" y="56" width="72" height="3" rx="1.5" />
		</svg>
	{/if}
{/snippet}

<style>
	/* A quiet panel under the tasks; each step is a column, read left to right. */
	.diagram {
		container-type: inline-size;
		margin: var(--space-3) 0 0;
		padding: var(--space-2) var(--space-4) var(--space-4);
		border-radius: var(--radius-card);
		background: var(--surface-1);
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-3);
	}
	.title {
		font-size: var(--type-xs);
		font-weight: 500;
		color: var(--text-secondary);
	}
	.stages {
		display: grid;
		grid-template-columns: repeat(var(--n), minmax(0, 1fr));
		gap: var(--space-5);
		margin: var(--space-2) 0 0;
		padding: 0;
		list-style: none;
	}
	/* An analysis has three steps, and its table needs the room. */
	.stages.analysis {
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1.3fr);
	}
	/* Records end with their table of entries, which needs the room. */
	.stages.records {
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.3fr);
	}
	/* A records table's first column holds only page numbers. */
	.table.rows th:first-child,
	.table.rows td:first-child {
		width: 25%;
	}
	/* A table of contents ends with its table, which needs room for titles. */
	.stages.contents {
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.4fr);
	}
	.toc td:first-child {
		color: var(--text-body);
	}
	.stage {
		position: relative;
		display: grid;
		align-content: start;
		gap: var(--space-1);
		min-width: 0;
	}
	.connector {
		position: absolute;
		top: calc(44px - 7px);
		left: calc(-1 * var(--space-5) / 2 - 7px);
		color: var(--line-hover);
	}
	.art {
		display: grid;
		place-items: center;
		height: 88px;
	}
	.art > :global(*) {
		min-width: 0;
		max-width: 100%;
	}
	.art svg {
		max-width: 100%;
		height: auto;
		overflow: visible;
	}
	.caption {
		margin: 0;
		font-size: var(--type-xs);
		line-height: 1.4;
		color: var(--text-secondary);
		text-align: center;
	}
	.note {
		margin: 0;
		font-size: 0.75rem;
		line-height: 1.4;
		color: var(--text-muted);
		text-align: center;
	}
	.detail {
		margin: 0;
		overflow: hidden;
		font-size: 0.75rem;
		color: var(--text-muted);
		text-align: center;
		text-overflow: ellipsis;
		white-space: nowrap;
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

	.card {
		display: grid;
		gap: 4px;
		width: 100%;
		max-width: 10rem;
		line-height: 1.3;
		margin: 0;
		padding: 6px 8px;
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
		background: var(--surface-2);
	}
	.card dl {
		display: grid;
		gap: 4px;
		margin: 0;
	}
	.card-head {
		margin: 0;
		overflow: hidden;
		padding-bottom: 4px;
		border-bottom: 1px solid var(--line);
		font-size: 0.75rem;
		color: var(--text-body);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.field {
		display: grid;
		grid-template-columns: 3.75rem minmax(0, 1fr);
		align-items: center;
		gap: var(--space-2);
	}
	.field dt {
		overflow: hidden;
		font-size: 0.75rem;
		font-weight: 500;
		color: var(--text-secondary);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.field dd {
		display: flex;
		gap: 3px;
		margin: 0;
	}
	.value,
	.chip-stub {
		display: block;
		height: 5px;
		border-radius: 3px;
		background: var(--line-hover);
	}
	.chip-stub {
		width: 1.25rem;
		height: 7px;
		border-radius: 2px;
		background: var(--chrome);
		box-shadow: inset 0 0 0 1px var(--line-strong);
	}

	.table {
		width: 100%;
		max-width: 18rem;
		border-collapse: collapse;
		table-layout: fixed;
		border: 1px solid var(--line-strong);
		background: var(--surface-2);
		font-size: 0.75rem;
		line-height: 1.3;
	}
	.table th,
	.table td {
		overflow: hidden;
		padding: 2px 5px;
		border: 1px solid var(--line);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.table th {
		font-weight: 500;
		color: var(--text-secondary);
		text-align: left;
		background: var(--surface-1);
	}
	.table th:first-child,
	.table td:first-child {
		width: 40%;
	}
	.chips {
		display: flex;
		gap: 3px;
	}
	.table td.mono {
		color: var(--text-body);
	}
	.table .value {
		width: 80%;
	}

	.link {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		max-width: 100%;
		padding: 3px 8px;
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-tag);
		background: var(--surface-2);
		color: var(--text-secondary);
		font-size: 0.75rem;
	}
	.link span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.send {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(1.25rem, 0.75fr) minmax(0, 1fr);
		grid-template-rows: 20px auto;
		align-items: center;
		column-gap: var(--space-1);
		row-gap: 2px;
		width: 100%;
		max-width: 10rem;
	}
	.end-icon {
		display: flex;
		justify-content: center;
		color: var(--text-secondary);
	}
	.end-name {
		grid-row: 2;
		grid-column: 1;
		align-self: start;
		justify-self: center;
		max-width: 100%;
		font-size: 0.75rem;
		line-height: 1.3;
		text-align: center;
		color: var(--text-secondary);
	}
	.end-name.last {
		grid-column: 3;
	}
	.wire {
		position: relative;
		height: 1px;
		background: var(--line-hover);
	}
	.dot {
		position: absolute;
		top: -3px;
		right: 0;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--ink);
	}

	/* Playing: each step in turn, then its marks. The resting styles are the last frame, so
	   reduced motion (which removes every animation) shows it whole. */
	.playing .stage {
		--at: calc(var(--i) * 650ms);
		animation: appear 360ms ease-out var(--at) both;
	}
	.playing .connector {
		animation: appear 240ms ease-out calc(var(--at) - 120ms) both;
	}
	.playing .fan {
		animation: fan 520ms cubic-bezier(0.2, 0.7, 0.2, 1) calc(var(--at) + 120ms + var(--j) * 70ms)
			both;
	}
	.playing .part {
		animation: part 480ms ease-out calc(var(--at) + 160ms) both;
	}
	.playing .grow,
	.playing .marker {
		transform-box: fill-box;
		transform-origin: left center;
		animation: grow 260ms ease-out calc(var(--at) + 180ms + var(--j) * 120ms) both;
	}
	/* Marks light up after their step appears; in an analysis, the names found light up while
	   the next step fills in the fields. */
	.playing .marker {
		animation-delay: calc(var(--at) + 200ms + var(--j) * 180ms);
	}
	.playing .analysis .marker {
		animation-delay: calc(650ms + 200ms + var(--j) * 180ms);
	}
	.playing .grow-row {
		animation: appear 260ms ease-out calc(var(--at) + 180ms + var(--j) * 160ms) both;
	}
	.playing .sweep {
		transform-box: fill-box;
		transform-origin: left center;
		animation: grow 900ms ease-in-out calc(var(--at) + 150ms) both;
	}
	.playing .dot {
		animation: travel 700ms ease-in-out calc(var(--at) + 150ms) both;
	}
	@keyframes appear {
		from {
			opacity: 0;
			transform: translateY(3px);
		}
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
	@keyframes travel {
		from {
			right: calc(100% - 7px);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.replay {
			display: none;
		}
	}

	/* A narrow form: two steps a row, read in order, without the arrows. */
	@container (max-width: 34rem) {
		.stages,
		.stages.analysis,
		.stages.records,
		.stages.contents {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			row-gap: var(--space-4);
		}
		.connector {
			display: none;
		}
		/* The table, the point of an analysis, keeps a whole row. */
		.analysis .stage:last-child {
			grid-column: 1 / -1;
		}
	}
</style>
