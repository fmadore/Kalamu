<script lang="ts">
	// The recording, over the turns of its transcript: the piece under review plays here, the
	// turn being spoken is highlighted (and told to the review, which marks it in the text), and
	// clicking a turn plays from it. Times are shown on the recording's clock; the player plays
	// only this piece, from the recording itself when it can. A search that goes to a line plays
	// it too, once the piece is loaded.
	import { untrack } from 'svelte';
	import Icon from './Icon.svelte';
	import TranscriptLines from './TranscriptLines.svelte';
	import type { PieceAudio } from '#lib/bindings/PieceAudio.js';
	import type { Segment } from '#lib/bindings/Segment.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { clock, sounding } from '#lib/pieces.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		setupId,
		sourceId,
		index,
		offsetMs,
		segments,
		seek = null,
		transcript = true,
		video = false,
		onheard
	}: {
		jobId: string;
		/** The set-up whose piece plays: another may have cut the recording otherwise. None while
		 * the pieces are being read. */
		setupId: string | undefined;
		sourceId: string;
		index: number;
		offsetMs: number;
		segments: Segment[];
		/** Play from this time into the piece; a new `id` plays again. */
		seek?: { ms: number; id: number } | null;
		/** Whether timed transcript lines (or a no-timings note) are shown under the player. */
		transcript?: boolean;
		/** Show a local video element when the original file plays directly. */
		video?: boolean;
		/** Told the line being heard (its place in `segments`, -1 for none) and whether the
		 * recording plays, each time either changes. */
		onheard?: (line: number, playing: boolean) => void;
	} = $props();

	const m = messages();
	let audio = $state<PieceAudio | null>(null);
	let url = $state<string | null>(null);
	let failed = $state(false);
	let player = $state<HTMLAudioElement | null>(null);
	/** Where the player is in the file, in seconds. */
	let position = $state(0);
	let duration = $state(0);
	let paused = $state(true);
	let request = 0;

	// Where the piece starts and ends in the file, in seconds: a span of the recording itself,
	// or the whole of a converted copy.
	const start = $derived(audio ? Number(audio.start_ms) / 1000 : 0);
	const end = $derived(
		audio && Number(audio.end_ms) > 0
			? Number(audio.end_ms) / 1000
			: Number.isFinite(duration)
				? duration
				: 0
	);
	/** Seconds into the piece. */
	const now = $derived(Math.max(0, position - start));

	function load(setup: string | undefined, i: number, convert: boolean) {
		const mine = ++request;
		audio = null;
		url = null;
		failed = false;
		position = 0;
		if (!setup) return;
		api
			.pieceAudio(jobId, setup, sourceId, i, convert)
			.then(async (found) => {
				const src = await api.fileUrl(found.path);
				if (mine !== request) return;
				audio = found;
				url = src;
			})
			.catch(() => {
				if (mine === request) failed = true;
			});
	}

	// Load the piece whenever it changes.
	$effect(() => load(setupId, index, false));

	// The player could not read the recording after all: ask for a converted copy instead.
	function unplayable() {
		if (audio?.original) load(setupId, index, true);
		else failed = true;
	}

	/** Where to play from once the piece has loaded, in milliseconds into it. */
	let cued: number | null = null;

	function ready() {
		if (player && start > 0) player.currentTime = start;
		if (cued !== null) playFrom(cued);
	}

	$effect(() => {
		const s = seek;
		if (!s) return;
		untrack(() => {
			if (player && audio && player.readyState > 0) playFrom(s.ms);
			else cued = s.ms;
		});
	});

	// The recording plays on past the piece; stop where the piece ends.
	function tick() {
		if (player && end > 0 && player.currentTime >= end) {
			player.pause();
			player.currentTime = end;
		}
	}

	/** Plays; a play cut short by the next piece's recording (or a pause) is no failure. */
	function play() {
		player?.play().catch((e: unknown) => {
			if (!(e instanceof DOMException && e.name === 'AbortError'))
				toast(describeError(e, m), { kind: 'error' });
		});
	}

	function playFrom(ms: number) {
		cued = null;
		if (!player) return;
		player.currentTime = start + ms / 1000;
		play();
	}

	const jump = (segment: Segment) => playFrom(Number(segment.start_ms));

	function toggle() {
		if (!player) return;
		if (!player.paused) return player.pause();
		if (end > 0 && player.currentTime >= end) player.currentTime = start;
		play();
	}

	const playing = (s: Segment) => sounding(s, now);
	const heard = $derived(segments.findIndex(playing));
	$effect(() => onheard?.(heard, !paused));
	/** The piece's length in seconds; 0 until the player has read it. */
	const length = $derived(Math.max(0, end - start));
	const done = $derived(length > 0 ? (100 * now) / length : 0);
</script>

<div class={['audio', { bare: !transcript }]}>
	{#if url && video && audio?.original}
		<div class="stage">
			<!-- svelte-ignore a11y_media_has_caption -->
			<video
				class="video-player"
				src={url}
				controls
				preload="metadata"
				onloadedmetadata={ready}
				onerror={unplayable}
			></video>
		</div>
	{:else if url}
		<audio
			src={url}
			preload="metadata"
			bind:this={player}
			bind:currentTime={position}
			bind:duration
			bind:paused
			onloadedmetadata={ready}
			ontimeupdate={tick}
			onerror={unplayable}
		></audio>
		<div class="player">
			<button
				class="play"
				aria-label={paused ? m.review.play : m.review.pausePlayback}
				title={paused ? m.review.play : m.review.pausePlayback}
				onclick={toggle}
			>
				<Icon name={paused ? 'play' : 'pause'} size={14} />
			</button>
			<span class="time num">{clock(offsetMs + now * 1000)}</span>
			<input
				class="scrub"
				type="range"
				min="0"
				max={length}
				step="0.1"
				value={now}
				style:--done="{done}%"
				aria-label={m.review.position}
				aria-valuetext={clock(offsetMs + now * 1000)}
				oninput={(e) => {
					if (player) player.currentTime = start + Number(e.currentTarget.value);
				}}
			/>
			{#if length > 0}<span class="time num muted">{clock(offsetMs + length * 1000)}</span>{/if}
		</div>
	{:else if failed}
		<p class="muted pad">{m.review.noAudio}</p>
	{:else}
		<p class="muted pad">{m.common.loading}</p>
	{/if}
	{#if transcript}
		{#if segments.length > 0}
			<TranscriptLines {segments} {offsetMs} current={playing} follow={!paused} onpick={jump} />
		{:else}
			<p class="muted pad small">{m.review.noTimings}</p>
		{/if}
	{/if}
</div>

<style>
	.audio {
		display: grid;
		grid-template-rows: auto minmax(0, 1fr);
		gap: var(--space-3);
		min-height: 0;
		height: 100%;
	}
	.audio.bare {
		grid-template-rows: auto;
		align-content: start;
	}
	.stage {
		display: grid;
		place-items: center;
		padding: var(--space-3);
		border-radius: var(--radius-card);
		background: var(--stage);
	}
	.video-player {
		display: block;
		width: 100%;
		max-height: min(32rem, 65vh);
		border-radius: var(--radius-control);
		background: var(--stage-raised);
	}
	/* The player: a round ink button, mono times and a thin track filled in ink. */
	.player {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-2) var(--space-4) var(--space-2) var(--space-2);
		border-radius: var(--radius-card);
		background: var(--surface-2);
		box-shadow: var(--shadow-raised);
	}
	.play {
		display: grid;
		place-items: center;
		width: 2.5rem;
		height: 2.5rem;
		flex: none;
		border: 0;
		border-radius: 50%;
		background: var(--ink);
		color: var(--on-ink);
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.play:hover {
		background: var(--ink-hover);
	}
	.time {
		flex: none;
		font-family: var(--font-mono);
		font-size: var(--type-xs);
	}
	.scrub {
		flex: 1;
		min-width: 4rem;
		height: var(--control-sm);
		margin: 0;
		background: transparent;
		cursor: pointer;
		appearance: none;
	}
	.scrub::-webkit-slider-runnable-track {
		height: 4px;
		border-radius: 2px;
		background: linear-gradient(to right, var(--ink) var(--done, 0%), var(--line) var(--done, 0%));
	}
	.scrub::-webkit-slider-thumb {
		width: 14px;
		height: 14px;
		margin-top: -5px;
		border: 2px solid var(--surface-2);
		border-radius: 50%;
		background: var(--ink);
		box-shadow: 0 0 0 1px var(--ink);
		appearance: none;
	}
	.scrub::-moz-range-track {
		height: 4px;
		border-radius: 2px;
		background: var(--line);
	}
	.scrub::-moz-range-progress {
		height: 4px;
		border-radius: 2px;
		background: var(--ink);
	}
	.scrub::-moz-range-thumb {
		width: 10px;
		height: 10px;
		border: 2px solid var(--surface-2);
		border-radius: 50%;
		background: var(--ink);
	}
	.pad {
		padding: var(--space-3);
	}
</style>
