<script lang="ts">
	// A button in a project's header or toolbar that opens a small menu of actions using
	// `ContextMenu`: arrows, Home and End move between enabled items, Escape or a click elsewhere
	// closes it, and focus goes back to the button whether the menu was dismissed or opened a
	// dialog.
	import type { ComponentProps } from 'svelte';
	import ContextMenu from './ContextMenu.svelte';
	import Icon from './Icon.svelte';

	type IconName = ComponentProps<typeof Icon>['name'];

	type ActionItem = {
		id: string;
		label: string;
		icon?: IconName;
		title?: string;
		disabled?: boolean;
		/** Marks the item unavailable to assistive technology while keeping it focusable and
		 * clickable (for example to explain why it cannot run). Kept separate from `disabled`. */
		ariaDisabled?: boolean;
		describedBy?: string;
		danger?: boolean;
		/** Separated from the previous item by a hairline. */
		separated?: boolean;
		run: () => void;
	};

	let {
		label,
		menuLabel,
		items,
		width = 'min(22rem, calc(100vw - 16px))'
	}: {
		/** Visible label on the trigger button. */
		label: string;
		/** Accessible name of the open menu. */
		menuLabel: string;
		items: ActionItem[];
		/** Menu width, as CSS. */
		width?: string;
	} = $props();

	const hasIcons = $derived(items.some((item) => Boolean(item.icon)));

	let trigger = $state<HTMLButtonElement | null>(null);
	let menu = $state<ContextMenu | null>(null);
	let at = $state<{ x: number; y: number } | null>(null);
	/** Pressing the trigger while the menu is already open lets light-dismiss close it without
	 * reopening it on the click that follows. */
	let dismissing = false;

	function open() {
		if (!trigger) return;
		trigger.focus({ preventScroll: true });
		const rect = trigger.getBoundingClientRect();
		at = { x: rect.left, y: rect.bottom + 4 };
	}

	function press() {
		if (!at) return;
		dismissing = true;
		const reset = () => {
			window.removeEventListener('pointerup', reset);
			window.removeEventListener('pointercancel', reset);
			setTimeout(() => (dismissing = false));
		};
		window.addEventListener('pointerup', reset);
		window.addEventListener('pointercancel', reset);
	}

	function toggle() {
		if (dismissing) {
			dismissing = false;
			return;
		}
		if (at) {
			menu?.toggle();
			return;
		}
		open();
	}

	function triggerKeys(e: KeyboardEvent) {
		if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
			e.preventDefault();
			if (at) menu?.show();
			else open();
		}
	}

	function choose(item: ActionItem) {
		if (item.disabled) return;
		menu?.close();
		// Put focus back on the trigger before running the action so any dialog it opens returns
		// focus here when closed instead of to the unmounted menu item.
		trigger?.focus({ preventScroll: true });
		item.run();
	}
</script>

<button
	bind:this={trigger}
	type="button"
	class="btn sm trigger"
	aria-haspopup="menu"
	aria-expanded={at !== null}
	onpointerdown={press}
	onclick={toggle}
	onkeydown={triggerKeys}
>
	<span>{label}</span><Icon name="expand" size={14} />
</button>

{#if at}
	<ContextMenu
		bind:this={menu}
		x={at.x}
		y={at.y}
		label={menuLabel}
		{width}
		onclose={() => (at = null)}
	>
		{#each items as item (item.id)}
			{#if item.separated}
				<div class="sep" role="separator"></div>
			{/if}
			<button
				type="button"
				role="menuitem"
				class="item"
				class:danger={item.danger}
				class:no-icon={hasIcons && !item.icon}
				disabled={item.disabled}
				aria-disabled={item.disabled ? undefined : item.ariaDisabled}
				aria-describedby={item.describedBy}
				title={item.title}
				onclick={() => choose(item)}
			>
				{#if item.icon}
					<Icon name={item.icon} size={14} />
				{/if}
				<span>{item.label}</span>
			</button>
		{/each}
	</ContextMenu>
{/if}

<style>
	.trigger {
		gap: var(--space-1);
	}
	.trigger[aria-expanded='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
	}
	.trigger :global(.icon) {
		color: var(--text-secondary);
	}
	.item {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		width: 100%;
		min-height: 2rem;
		padding: var(--space-1) var(--space-2);
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-bright);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}
	.item span {
		min-width: 0;
		overflow-wrap: break-word;
	}
	/* An iconless row in a menu with icons reserves the 14px icon slot and gap. */
	.item.no-icon {
		padding-inline-start: calc(var(--space-2) + 14px + var(--space-2));
	}
	.item:hover:not(:disabled):not([aria-disabled='true']) {
		background: var(--wash);
	}
	/* The keyboard's place, told apart from the pointer's: the app's focus ring, inside the row. */
	.item:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: calc(-1 * var(--focus-width));
	}
	/* Unavailable, yet legible: muted beside the bright items, with no hover. */
	.item:disabled {
		color: var(--text-muted);
		cursor: default;
	}
	.item[aria-disabled='true'] {
		color: var(--text-muted);
		cursor: not-allowed;
	}
	.danger:not(:disabled):not([aria-disabled='true']) {
		color: var(--danger-text);
	}
	.sep {
		height: 0;
		margin: var(--space-1) 0;
		border-top: 1px solid var(--line-soft);
	}
</style>
