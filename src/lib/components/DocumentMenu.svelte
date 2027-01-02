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
	import { hasText, isOcrXml, isTranscript, selectionPaths, taskFor } from '#lib/projects.js';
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
		isTranscript(row)
			? m.transcripts.useItsText
			: isOcrXml(row)
				? m.ocrXml.useItsText
				: row.missing
					? m.projects.missing
					: undefined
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
	<div class="menu-target" aria-hidden="true">{label}</div>
	<button
		type="button"
		role="menuitem"
		class="menu-item"
		onclick={() =>
			choose(() => go({ name: 'projects', projectId, collectionId, documentId: doc.id }))}
	>
		<Icon name="file" size={14} /><span>{m.projects.openDocument}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		class="menu-item"
		disabled={unavailable}
		title={unavailable ? why : undefined}
		onclick={() => choose(() => go({ name: 'new', task: taskFor([row]), paths, project }))}
	>
		<Icon name="plus" size={14} /><span>{m.projects.newJobForDocument}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		class="menu-item"
		disabled={unavailable}
		title={unavailable ? why : undefined}
		onclick={() => choose(() => go({ name: 'workflows', paths, project }))}
	>
		<Icon name="workflow" size={14} /><span>{m.projects.workflowWith}</span>
	</button>
	<button
		type="button"
		role="menuitem"
		class="menu-item"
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
		class="menu-item"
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
	<div class="menu-line" role="separator"></div>
	<button
		type="button"
		role="menuitem"
		class="menu-item danger no-icon"
		onclick={() => choose(onremove)}
	>
		<span>{m.projects.removeDocuments}</span>
	</button>
</ContextMenu>
