<script lang="ts">
	// The grips of a box laid on a page, at its corners and its sides: the box of a region of the
	// review and the one *Turn or crop…* keeps of a photograph. Each is 24 pixels to take, whatever
	// the zoom, and a small square to see. The box they stand in follows the pointer once one is
	// taken, so it is the box that listens to the pointer's moves.
	import type { Grip } from '#lib/regionBox.js';

	let {
		take,
		shown = () => true
	}: {
		take: (e: PointerEvent, grip: Grip) => void;
		/** Which of them there is room for. */
		shown?: (grip: Grip) => boolean;
	} = $props();

	const GRIPS: Grip[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'];
</script>

{#each GRIPS.filter(shown) as g (g)}
	<span class="grip {g}" aria-hidden="true" onpointerdown={(e) => take(e, g)}></span>
{/each}

<style>
	/* Centred on its corner or side. */
	.grip {
		position: absolute;
		width: 24px;
		height: 24px;
		margin: -12px 0 0 -12px;
		touch-action: none;
	}
	.grip::after {
		content: '';
		position: absolute;
		inset: 7px;
		border: 2px solid var(--hand-on-page);
		border-radius: 2px;
		background: white;
	}
	.nw {
		left: 0;
		top: 0;
		cursor: nwse-resize;
	}
	.n {
		left: 50%;
		top: 0;
		cursor: ns-resize;
	}
	.ne {
		left: 100%;
		top: 0;
		cursor: nesw-resize;
	}
	.e {
		left: 100%;
		top: 50%;
		cursor: ew-resize;
	}
	.se {
		left: 100%;
		top: 100%;
		cursor: nwse-resize;
	}
	.s {
		left: 50%;
		top: 100%;
		cursor: ns-resize;
	}
	.sw {
		left: 0;
		top: 100%;
		cursor: nesw-resize;
	}
	.w {
		left: 0;
		top: 50%;
		cursor: ew-resize;
	}
	@media (forced-colors: active) {
		.grip::after {
			border-color: Highlight;
			background: Canvas;
		}
	}
</style>
