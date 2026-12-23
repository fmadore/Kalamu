<script lang="ts" module>
	// Whether a pointer's button is held: on macOS and Linux a right click's `contextmenu` comes
	// with the press, before the button is let go.
	let pressed = false;
	if (typeof window !== 'undefined') {
		const held = (e: PointerEvent) => (pressed = e.buttons !== 0);
		const clear = () => (pressed = false);
		for (const type of ['pointerdown', 'pointerup', 'pointercancel'] as const) {
			window.addEventListener(type, held, true);
		}
		// Only leaving the window releases the press. Capturing a row's blur when focus
		// moves to another row opens its menu too soon and WebKit closes it on pointerup.
		window.addEventListener('blur', clear);
		window.addEventListener('keydown', clear, true);
	}
</script>

<script lang="ts">
	// A menu opened at the pointer or under the button that opened it, kept inside the window, in
	// the top layer: the job list's (`JobMenu`) and an analysis name's (`ItemMenu`). The arrow
	// keys move round its items, passing over a disabled one, the focus starting on the first;
	// Home and End go to the first and the last.
	// Escape, a click elsewhere or a choice closes it, and the focus goes back to what had it
	// unless the choice took it elsewhere. Each menu gives its own items, labels and width.
	import type { Snippet } from 'svelte';
	import { currentOpener, giveFocusBack } from '#lib/keys.js';
	import { menuTarget } from '#lib/menu.js';

	let {
		x,
		y,
		label,
		role = 'menu',
		width,
		moves = true,
		onclose,
		children
	}: {
		/** Where it opens, in the window. */
		x: number;
		y: number;
		/** Its accessible name. */
		label: string;
		/** `menu`, or `dialog` while it holds a form instead of its items. */
		role?: 'menu' | 'dialog';
		/** Its width, as CSS. */
		width: string;
		/** Whether the arrow keys, Home and End move between the items (not while it holds a
		 * form, whose box keeps them). */
		moves?: boolean;
		onclose: () => void;
		children: Snippet;
	} = $props();

	let box = $state<HTMLElement | null>(null);
	/** What had the focus when the menu opened, given it back when the menu closes. */
	const opener = currentOpener();

	/** Places it at the point it opened from, kept inside the window, as large as it now is. */
	export function place() {
		if (!box) return;
		const { offsetWidth: w, offsetHeight: h } = box;
		box.style.left = `${Math.max(8, Math.min(x, innerWidth - w - 8))}px`;
		box.style.top = `${Math.max(8, Math.min(y, innerHeight - h - 8))}px`;
	}

	export function close() {
		box?.hidePopover();
	}

	export function toggle() {
		if (box?.matches(':popover-open')) close();
		else show();
	}

	/** Opens it, or opens it again: a menu just closed gives the focus back at once, and is told
	 * so (`toggle`) a moment later, so its button can be pressed again in between. */
	export function show() {
		if (!box?.isConnected || box.matches(':popover-open')) return;
		box.showPopover();
		place();
		items()[0]?.focus();
	}

	// Opened by a right click whose button is still held, the menu waits for it to be let go:
	// its corner is at the pointer, rounded, so the release lands outside it, and WebKit takes
	// a release outside a popover that the press was outside of too as a click elsewhere, which
	// closes it at once.
	$effect(() => {
		if (!box) return;
		if (!pressed) return show();
		const released = () => setTimeout(show);
		window.addEventListener('pointerup', released, { once: true });
		window.addEventListener('pointercancel', released, { once: true });
		return () => {
			window.removeEventListener('pointerup', released);
			window.removeEventListener('pointercancel', released);
		};
	});

	const items = () =>
		box ? [...box.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)')] : [];

	function keys(e: KeyboardEvent) {
		if (!moves) return;
		const all = items();
		const at = all.indexOf(document.activeElement as HTMLButtonElement);
		const to = menuTarget(all.length, at, e.key);
		if (to < 0) return;
		e.preventDefault();
		all[to]?.focus();
	}
</script>

<div
	bind:this={box}
	class="menu"
	style:width
	popover="auto"
	{role}
	tabindex="-1"
	aria-label={label}
	onkeydown={keys}
	ontoggle={(e) => {
		if (e.newState !== 'closed') return;
		giveFocusBack(opener, box);
		onclose();
	}}
>
	{@render children()}
</div>

<style>
	/* In the top layer, placed at the pointer by `place`. Its content's height, said outright and
	   aligned to its start: WebKit on macOS otherwise stretched it from its top to the window's
	   bottom, and its rows with it (#378). Never taller than the window, scrolling past it. */
	.menu {
		position: fixed;
		inset: auto;
		align-self: start;
		justify-self: start;
		height: max-content;
		max-height: calc(100vh - 16px);
		margin: 0;
		padding: var(--space-1);
		border: 0;
		border-radius: var(--radius-card);
		background: var(--surface-2);
		box-shadow: var(--shadow-pop);
		font-family: var(--font-ui);
		font-size: var(--type-sm);
		color: var(--text-body);
	}
	/* One column no wider than the menu: a long label is cut short, never scrolled. */
	.menu:popover-open {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		align-content: start;
		gap: 1px;
	}
</style>
