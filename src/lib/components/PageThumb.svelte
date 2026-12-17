<script lang="ts" module>
	// Thumbnails drawn once per page and kept for the session, the most recent of them
	// (`thumbnails.ts`). Drawn two at a time: a 400-page strip asks for them as it scrolls into
	// view, not all at once.
	const waiting: (() => Promise<void>)[] = [];
	let running = 0;

	function enqueue(task: () => Promise<void>) {
		waiting.push(task);
		pump();
	}

	function pump() {
		while (running < 2 && waiting.length > 0) {
			const task = waiting.shift();
			if (!task) break;
			running++;
			// Each task catches its own failure, so the queue only has to move on.
			void task().finally(() => {
				running--;
				pump();
			});
		}
	}
</script>

<script lang="ts">
	// One page of a source, small, in the review's strip of pages: drawn by the app at the
	// thumbnail's size, so a few kilobytes cross over rather than the whole page.
	import { api } from '#lib/tauri.js';
	import { drawThumbnail, thumbKey, thumbnails, type ThumbPage } from '#lib/thumbnails.js';

	let {
		jobId,
		sourceId,
		index,
		width = 40
	}: {
		jobId: string;
		sourceId: string;
		index: number;
		/** The thumbnail's width in CSS pixels (2.5rem in the review's strip), drawn at twice that
		 * or the screen's density. */
		width?: number;
	} = $props();
	/** The strip's own size keeps its key, so the thumbnails kept stay the review's. */
	const sized = $derived(width === 40 ? undefined : width);
	const key = $derived(thumbKey({ jobId, sourceId, index, width: sized }));
	let src = $state<string | null>(null);
	let box = $state<HTMLElement | null>(null);

	/** Draws the page asked for, kept under its own key; shown only if it is still this one's. */
	async function draw(page: ThumbPage, k: string) {
		const pixels = Math.round(width * Math.max(2, window.devicePixelRatio || 1));
		const url = await drawThumbnail(page, (p) =>
			api.pieceThumbnail(p.jobId, p.sourceId, p.index, pixels)
		);
		if (k === key) src = url;
	}

	$effect(() => {
		const page = { jobId, sourceId, index, width: sized };
		const k = key;
		src = thumbnails.get(k) ?? null;
		if (src || !box) return;
		const observer = new IntersectionObserver((entries) => {
			if (!entries.some((e) => e.isIntersecting)) return;
			observer.disconnect();
			enqueue(() => draw(page, k).catch(() => {}));
		});
		observer.observe(box);
		return () => observer.disconnect();
	});
</script>

<span class="thumb" bind:this={box} aria-hidden="true" style:width="{width / 16}rem">
	{#if src}<img {src} alt="" />{/if}
</span>

<style>
	.thumb {
		display: block;
		width: 2.5rem;
		aspect-ratio: 3 / 4;
		overflow: hidden;
		border-radius: 2px;
		background: var(--paper);
		box-shadow: 0 0 0 1px var(--line);
	}
	img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: top;
	}
</style>
