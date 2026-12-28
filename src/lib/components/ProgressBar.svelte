<script lang="ts">
	// A determinate bar: finished in ink, failed in red, the rest the track.
	let {
		done,
		failed = 0,
		total,
		label
	}: { done: number; failed?: number; total: number; label: string } = $props();

	const pct = (n: number) => (total > 0 ? (100 * n) / total : 0);
</script>

<div
	class="bar"
	role="progressbar"
	aria-label={label}
	aria-valuemin={0}
	aria-valuemax={total}
	aria-valuenow={done}
>
	<span class="done" style:width="{pct(done)}%"></span>
	{#if failed > 0}
		<span class={['failed', { beside: done > 0 }]} style:width="{pct(failed)}%"></span>
	{/if}
</div>

<style>
	.bar {
		display: flex;
		height: 6px;
		border-radius: 3px;
		background: var(--line);
		overflow: hidden;
	}
	.done {
		background: var(--ink);
		transition: width 0.3s ease;
	}
	/* One failure among a thousand pages still shows. */
	.failed {
		min-width: 3px;
		background: var(--danger);
	}
	/* The red is under 3:1 beside the ink, and over 5:1 on the track, in both themes: the track
	   shows between the two. */
	.beside {
		margin-left: 2px;
	}
	/* A contrast theme repaints the grounds: the bar keeps its edge, what is done is filled in the
	   text's colour, what failed in a stripe of it. */
	@media (forced-colors: active) {
		.bar {
			border: 1px solid CanvasText;
		}
		.done,
		.failed {
			forced-color-adjust: none;
			background: CanvasText;
		}
		.failed {
			background: repeating-linear-gradient(45deg, CanvasText 0 2px, Canvas 2px 4px);
		}
	}
</style>
