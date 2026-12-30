<script lang="ts" module>
	import type Icon from './Icon.svelte';
	import type { ComponentProps } from 'svelte';

	/** One thing the menu offers. */
	export interface Action {
		label: string;
		icon?: ComponentProps<typeof Icon>['name'];
		run: () => void;
	}
</script>

<script lang="ts">
	// A menu of actions opened from a right click or the menu key, over a part of the review that
	// has things to offer (the text compared, a region of the scan): each action closes it, then
	// runs. `ContextMenu` places it, moves the keyboard round it and gives the focus back.
	import ContextMenu from './ContextMenu.svelte';
	import IconGlyph from './Icon.svelte';

	let {
		actions,
		x,
		y,
		label,
		width = '17rem',
		onclose
	}: {
		actions: Action[];
		/** Where it opens, in the window. */
		x: number;
		y: number;
		/** Its accessible name. */
		label: string;
		width?: string;
		onclose: () => void;
	} = $props();

	let menu = $state<ContextMenu | null>(null);
</script>

<ContextMenu bind:this={menu} {x} {y} {label} {width} {onclose}>
	{#each actions as action (action.label)}
		<button
			type="button"
			role="menuitem"
			class="menu-item"
			onclick={() => {
				menu?.close();
				action.run();
			}}
		>
			{#if action.icon}<IconGlyph name={action.icon} size={14} />{/if}<span>{action.label}</span>
		</button>
	{/each}
</ContextMenu>
