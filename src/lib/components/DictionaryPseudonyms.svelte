<script lang="ts">
	// The dictionary's Pseudonyms, once asked for (#214): what replacement cannot promise, said
	// before any is set, and the replacement table saved on request, apart from every other
	// export, with what it is: the key from each pseudonym back to the name.
	import Icon from './Icon.svelte';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { toast } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		projectName,
		replacements
	}: { projectId: string; projectName: string; replacements: boolean } = $props();
	const m = messages();
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	async function saveTable() {
		const path = await pickTableSave(m.pseudonyms.tableFileName(projectName));
		if (!path) return;
		await action.run(async () => {
			// The CSV goes beside the workbook: in the Mac App Store's build, its folder is asked for.
			if (!(await askForFolders([path]))) return;
			const renamed = await api.exportReplacementTable(projectId, path);
			toast(tableExported(m.pseudonyms.tableSaved, renamed));
		}, null);
	}
</script>

<div class="pseudonyms">
	<p class="notice" role="note">{m.pseudonyms.notice}</p>
	{#if replacements}
		<button class="btn sm" disabled={action.busy} onclick={saveTable}>
			<Icon name="download" size={14} />{m.pseudonyms.exportTable}
		</button>
	{/if}
</div>

<style>
	.pseudonyms {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		gap: var(--space-2) var(--space-3);
	}
	.notice {
		flex: 1 1 28rem;
		max-width: 48rem;
		margin: 0;
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
</style>
