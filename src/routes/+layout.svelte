<script lang="ts">
	import '@fontsource-variable/instrument-sans/wght.css';
	import '@fontsource-variable/source-serif-4/opsz.css';
	import '@fontsource-variable/source-serif-4/opsz-italic.css';
	import '@fontsource/ibm-plex-mono/400.css';
	import '@fontsource/ibm-plex-mono/500.css';
	import '../app.css';
	import { keepsOwnMenu } from '#lib/menu.js';

	let { children } = $props();

	/** The webview's own menu only where it helps: in a field or on a selection (`keepsOwnMenu`).
	 * Kept whole while developing, for the inspector. */
	function onContextMenu(e: MouseEvent) {
		if (import.meta.env.DEV || e.defaultPrevented) return;
		if (!keepsOwnMenu(e.target, getSelection()?.toString() ?? '')) e.preventDefault();
	}
</script>

<svelte:window oncontextmenu={onContextMenu} />

{@render children()}
