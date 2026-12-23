<script module lang="ts">
	/** One bar: a year or a decade. */
	export interface YearBar {
		/** Its first year. */
		start: number;
		value: number;
		/** How much of `value` is drawn lighter, at the top: what is less certain. */
		lighter?: number;
		/** The bar in words, as it is read aloud and shown when pointed at. */
		label: string;
	}

	/** Something that covers several bars, drawn as a line under them. */
	export interface YearRange {
		id: string;
		from: number;
		to: number;
		label: string;
	}
</script>

<script lang="ts">
	// Bars over years, in ink: one measure, one series. The bar pointed at or reached with the
	// arrow keys is said in words above the plot; every value is in those words, and in the table
	// or the list the screen shows beside it. A year with nothing keeps its place on the axis.
	import { ticks, yearLabels } from '#lib/reading.svelte.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		label,
		bars,
		first,
		last,
		step,
		most = Math.max(0, ...bars.map((b) => b.value)),
		whole = false,
		ranges = [],
		chosen = null,
		format = (n: number) => n.toLocaleString(m.locale.tag),
		onpick
	}: {
		label: string;
		bars: YearBar[];
		/** The first and the last bar of the axis. */
		first: number;
		last: number;
		/** The years a bar covers. */
		step: number;
		/** The highest value of the axis, for several plots to share one. */
		most?: number;
		/** The values are counts: the axis names whole numbers only. */
		whole?: boolean;
		ranges?: YearRange[];
		chosen?: number | null;
		format?: (n: number) => string;
		/** A bar pressed; none when there is nothing to list. */
		onpick?: (start: number) => void;
	} = $props();
	const m = messages();
	/** The most ranges drawn one under another; the rest are in the list. */
	const MOST_RANGES = 12;

	const count = $derived(Math.max(1, (last - first) / step + 1));
	const lines = $derived(ticks(most, whole));
	const top = $derived(lines[lines.length - 1] || 1);
	const at = (year: number) => (((year - first) / step) * 100) / count;
	let shown = $state<string | null>(null);
	/** The one bar Tab stops at: the one reached last, else the first. */
	let reached = $state<number | null>(null);
	const stop = $derived(bars.find((b) => b.start === reached)?.start ?? bars[0]?.start);
	let plot = $state<HTMLDivElement | null>(null);

	function step_(e: KeyboardEvent, i: number) {
		const to = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: bars.length - 1 }[e.key];
		if (to === undefined) return;
		e.preventDefault();
		plot
			?.querySelectorAll<HTMLElement>('.bar')
			[Math.min(Math.max(to, 0), bars.length - 1)]?.focus();
	}
</script>

<div class="chart">
	<p class="said num" aria-hidden="true">{shown ?? '\u00a0'}</p>
	<div class="frame">
		<div class="axis num" aria-hidden="true">
			{#each lines as line (line)}
				<span style:bottom="{(line / top) * 100}%">{format(line)}</span>
			{/each}
		</div>
		<div class="plot" role="group" aria-label={label} bind:this={plot}>
			{#each lines as line (line)}
				<div class="line" class:base={line === 0} style:bottom="{(line / top) * 100}%"></div>
			{/each}
			{#each bars as b, i (b.start)}
				<button
					type="button"
					class="bar"
					class:chosen={chosen === b.start}
					style:left="{at(b.start)}%"
					style:width="{100 / count}%"
					tabindex={b.start === stop ? 0 : -1}
					aria-label={b.label}
					aria-pressed={onpick ? chosen === b.start : undefined}
					onclick={() => onpick?.(b.start)}
					onkeydown={(e) => step_(e, i)}
					onfocus={() => ((reached = b.start), (shown = b.label))}
					onblur={() => (shown = null)}
					onpointerenter={() => (shown = b.label)}
					onpointerleave={() => (shown = null)}
				>
					<!-- Shares that add up to 1: less, and the bar would not reach its base. -->
					<span class="fill" style:height="{(b.value / top) * 100}%">
						{#if b.lighter}
							<span class="lighter" style:flex-grow={b.lighter / b.value}></span>
						{/if}
						{#if b.value > (b.lighter ?? 0)}
							<span class="solid" style:flex-grow={1 - (b.lighter ?? 0) / b.value}></span>
						{/if}
					</span>
				</button>
			{/each}
		</div>
		<div class="years num" aria-hidden="true">
			{#each yearLabels(first, last, step) as year (year)}
				<span style:left="{at(year) + 50 / count}%">{year}</span>
			{/each}
		</div>
		{#if ranges.length > 0}
			<div class="ranges" aria-hidden="true">
				{#each ranges.slice(0, MOST_RANGES) as r (r.id)}
					<div class="range-row">
						<span
							class="range"
							style:left="{at(r.from)}%"
							style:width="{at(r.to) - at(r.from) + 100 / count}%"
							role="presentation"
							onpointerenter={() => (shown = r.label)}
							onpointerleave={() => (shown = null)}
						></span>
					</div>
				{/each}
			</div>
		{/if}
	</div>
</div>

<style>
	.chart {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
	}
	.said {
		min-height: 1.4em;
		color: var(--text-bright);
		font-size: var(--type-sm);
	}
	.frame {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		column-gap: var(--space-2);
	}
	.axis {
		position: relative;
		min-width: 2.75rem;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.axis span {
		position: absolute;
		right: 0;
		transform: translateY(50%);
	}
	.plot {
		position: relative;
		height: 9rem;
	}
	.line {
		position: absolute;
		inset-inline: 0;
		border-bottom: 1px solid var(--line);
		pointer-events: none;
	}
	.line.base {
		border-color: var(--line-strong);
	}
	/* The whole column is the target, whatever the bar's height. */
	.bar {
		position: absolute;
		inset-block: 0;
		display: flex;
		align-items: flex-end;
		justify-content: center;
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
	}
	.fill {
		display: flex;
		flex-direction: column;
		gap: 2px;
		width: calc(100% - min(2px, 20%));
		min-width: 1px;
		max-width: 24px;
		min-height: 2px;
		border-radius: 4px 4px 0 0;
		overflow: hidden;
	}
	.fill span {
		flex-basis: 0;
		background: var(--text-secondary);
	}
	.fill .lighter {
		background: var(--line-hover);
	}
	.bar:hover .solid,
	.bar:focus-visible .solid,
	.bar.chosen .solid {
		background: var(--ink);
	}
	.bar.chosen,
	.bar:hover {
		background: var(--wash);
	}
	.years {
		position: relative;
		grid-column: 2;
		height: 1.5rem;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.years span {
		position: absolute;
		top: var(--space-1);
		transform: translateX(-50%);
	}
	.ranges {
		grid-column: 2;
		display: grid;
		padding-top: var(--space-1);
	}
	.range-row {
		position: relative;
		height: 10px;
	}
	.range {
		position: absolute;
		top: 4px;
		height: 3px;
		border-radius: 2px;
		background: var(--line-hover);
	}
	@media (forced-colors: active) {
		.fill span {
			background: CanvasText;
		}
		.fill .lighter,
		.range {
			background: GrayText;
		}
	}
</style>
