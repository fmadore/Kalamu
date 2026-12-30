<script lang="ts">
	// What can be done to one document from a project's table, opened by its ⋯ button, a right
	// click on its row, or Shift+F10 / the menu key on its title or button: open the document,
	// start a new job or a workflow on it, see what needs checking in it, find the passages it
	// shares with the others, or remove it from the project. Acts on this document alone, whatever
	// rows are ticked.
	import ContextMenu from './ContextMenu.svelte';
	import Icon from './Icon.svelte';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import { messages } from '#lib/i18n/index.js';
	import { hasText, isTranscript, selectionPaths, taskFor } from '#lib/projects.js';
	import { go } from '#lib/nav.svelte.js';

	let {
		projectId,
		projectName,
		collectionId,
		row,
		x,
		y,
		onremove,
		onclose
	}: {
		projectId: string;
		projectName: string;
		collectionId?: string;
		row: DocumentRow;
		/** Where it opens, in the window. */
		x: number;
		y: number;
		onremove: () => void;
		onclose: () => void;
	} = $props();
	const m = messages();

	let menu = $state<ContextMenu | null>(null);
	const doc = $derived(row.document);
	const label = $derived(m.projects.documentMenu(doc.title));
	const paths = $derived(selectionPaths([row]));
	const unavailable = $derived(paths.length === 0);
	/** Why its file can be given to no job, when it cannot. */
	const why = $derived(
		isTranscript(row) ? m.transcripts.useItsText : row.missing ? m.projects.missing : undefined
	);
	const project = $derived({ id: projectId, name: projectName, collectionId });

	function close() {
		menu?.close();
	}

	function choose(run: () => void) {
		close();
		run();
	}
</script>

<ContextMenu bind:this={menu} {x} {y} {label} width="min(21rem, calc(100vw - 16px))" {onclose}>
	<div class="target" aria-hidden="true">{label}</div>
	<button
		type="button"
		role="menuitem"
		onclick={() =>
			choose(() => go({ name: 'projects', projectId, collectionId, documentId: doc.id }))}
	>
		<Icon name="file" size={14} /><span>{m.projects.openDocument}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		disabled={unavailable}
		title={unavailable ? why : undefined}
		onclick={() => choose(() => go({ name: 'new', task: taskFor([row]), paths, project }))}
	>
		<Icon name="plus" size={14} /><span>{m.projects.newJobForDocument}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		disabled={unavailable}
		title={unavailable ? why : undefined}
		onclick={() => choose(() => go({ name: 'workflows', paths, project }))}
	>
		<Icon name="workflow" size={14} /><span>{m.projects.workflowWith}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		onclick={() =>
			choose(() =>
				go({ name: 'projects', projectId, collectionId, pane: 'queue', selection: [doc.id] })
			)}
	>
		<Icon name="flag" size={14} /><span>{m.queue.checkSelection}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		disabled={!hasText(row)}
		title={hasText(row) ? undefined : m.reuse.noText}
		onclick={() =>
			choose(() =>
				go({
					name: 'projects',
					projectId,
					collectionId,
					pane: 'search',
					reuse: { documentId: doc.id }
				})
			)}
	>
		<Icon name="elsewhere" size={14} /><span>{m.reuse.ofDocument}</span>
	</button>
	<div class="sep" role="separator"></div>
	<button type="button" role="menuitem" class="danger no-icon" onclick={() => choose(onremove)}>
		<span>{m.projects.removeDocuments}</span>
	</button>
</ContextMenu>

<style>
	.target {
		padding: var(--space-2);
		border-bottom: 1px solid var(--line-soft);
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	button {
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
	button span {
		min-width: 0;
		overflow-wrap: break-word;
	}
	/* An iconless row in a menu with icons reserves the 14px icon slot and gap. */
	button.no-icon {
		padding-inline-start: calc(var(--space-2) + 14px + var(--space-2));
	}
	button:hover:not(:disabled) {
		background: var(--wash);
	}
	/* The keyboard's place, told apart from the pointer's: the app's focus ring, inside the row. */
	button:focus-visible {
		outline: var(--focus-width) solid var(--focus);
		outline-offset: calc(-1 * var(--focus-width));
	}
	/* Unavailable, yet legible: muted beside the bright items, with no hover. */
	button:disabled {
		color: var(--text-muted);
		cursor: default;
	}
	.danger:not(:disabled) {
		color: var(--danger-text);
	}
	.sep {
		height: 0;
		margin: var(--space-1) 0;
		border-top: 1px solid var(--line-soft);
	}
</style>
