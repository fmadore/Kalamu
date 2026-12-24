<script lang="ts">
	// A transcript's turns, under the player: when each begins, who speaks, and its opening words
	// on one line to know it by. The words themselves are read and corrected in the text beside
	// it, shown once; this is where to listen from. Clicking a turn plays the recording or video
	// from that moment.
	import type { Segment } from '#lib/bindings/Segment.js';
	import { messages } from '#lib/i18n/index.js';
	import { clock } from '#lib/pieces.js';

	let {
		segments,
		offsetMs,
		current = () => false,
		follow = false,
		onpick
	}: {
		segments: Segment[];
		/** Where the piece starts in the recording, so times read on its clock. */
		offsetMs: number;
		/** The line being heard now. */
		current?: (segment: Segment) => boolean;
		/** Keep the line being heard in view, as while the recording or video plays. */
		follow?: boolean;
		onpick: (segment: Segment) => void;
	} = $props();

	const m = messages();

	/** Each speaker keeps one of two colours, in the order they first speak. */
	const voices = $derived([...new Set(segments.flatMap((s) => (s.speaker ? [s.speaker] : [])))]);
	const voice = (speaker: string) => (voices.indexOf(speaker) % 2) + 1;

	let list = $state<HTMLOListElement | null>(null);
	const heard = $derived(segments.findIndex((s) => current(s)));
	/** When the researcher last scrolled the lines; following waits a moment after it. */
	let scrolledAt = 0;
	$effect(() => {
		const el = list;
		if (!el) return;
		const scrolled = () => (scrolledAt = Date.now());
		const events = ['wheel', 'touchmove', 'keydown'] as const;
		for (const name of events) el.addEventListener(name, scrolled, { passive: true });
		return () => events.forEach((name) => el.removeEventListener(name, scrolled));
	});

	$effect(() => {
		const i = heard;
		if (!follow || i < 0 || !list || Date.now() - scrolledAt < 4_000) return;
		const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
		list.children[i]?.scrollIntoView({ block: 'nearest', behavior: reduce ? 'auto' : 'smooth' });
	});
</script>

<ol class="lines" aria-label={m.review.lines} bind:this={list}>
	{#each segments as s, k (k)}
		{const time = $derived(clock(offsetMs + Number(s.start_ms)))}
		<li>
			<button
				class={['line', { now: current(s) }]}
				aria-current={current(s) ? 'true' : undefined}
				onclick={() => onpick(s)}
			>
				<span class="num stamp">{time}</span>
				{#if s.speaker}<span class="speaker v{voice(s.speaker)}" dir="auto">{s.speaker}</span>{/if}
				<span class="said" dir="auto">{s.text}</span>
			</button>
		</li>
	{/each}
</ol>

<style>
	.lines {
		list-style: none;
		margin: 0;
		padding: 0;
		overflow: auto;
		min-height: 0;
		display: grid;
		align-content: start;
		gap: 2px;
	}
	/* One turn: its time, who speaks, how it opens. */
	.line {
		display: grid;
		grid-template-columns: 4.75rem auto minmax(0, 1fr);
		gap: var(--space-3);
		align-items: baseline;
		width: 100%;
		padding: var(--space-1) var(--space-3);
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: inherit;
		font: inherit;
		text-align: start;
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.line:hover {
		background: var(--wash);
	}
	.line.now {
		background: var(--surface-2);
		box-shadow: var(--shadow-raised);
	}
	.stamp {
		font-family: var(--font-mono);
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.now .stamp {
		color: var(--text-bright);
		font-weight: 500;
	}
	.speaker {
		justify-self: start;
		padding: 1px var(--space-2);
		border-radius: var(--radius-tag);
		font-size: var(--type-xs);
		font-weight: 500;
		white-space: nowrap;
	}
	.speaker.v1 {
		background: var(--speaker-1-wash);
		color: var(--speaker-1-text);
	}
	.speaker.v2 {
		background: var(--speaker-2-wash);
		color: var(--speaker-2-text);
	}
	/* The turn's opening words, to know it by: one line in the interface's face, the words read
	   in the text beside it. */
	.said {
		overflow: hidden;
		white-space: nowrap;
		text-overflow: ellipsis;
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
	.now .said {
		color: var(--text-body);
	}
	.line:not(:has(.speaker)) {
		grid-template-columns: 4.75rem minmax(0, 1fr);
	}
	/* A contrast theme repaints the speakers' washes: each tag keeps an edge, and the name says
	   who speaks. */
	@media (forced-colors: active) {
		.speaker {
			border: 1px solid;
		}
	}
</style>
