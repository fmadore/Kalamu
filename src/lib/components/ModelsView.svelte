<script lang="ts">
	// Which model read a project's documents with the fewest errors (#588), task by task, from the
	// pages the researcher checked: in the whole project, a collection or a tag, and exported as a
	// table. Counted in Rust; nothing is sent.
	import ModelsTable from './ModelsTable.svelte';
	import ScopePicks from './ScopePicks.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { ModelScores } from '#lib/bindings/ModelScores.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { blankScope, keptFor } from '#lib/reading.svelte.js';
	import { projectsApi } from '#lib/tauriProjects.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		projectId,
		projectName,
		collections,
		tags
	}: {
		projectId: string;
		projectName: string;
		collections: CollectionView[];
		tags: TagView[];
	} = $props();
	const m = messages();
	const t = m.models;

	// svelte-ignore state_referenced_locally
	const kept = keptFor(projectId);
	const asked = kept.models ?? blankScope();
	// A collection or a tag deleted since is no longer asked for.
	// svelte-ignore state_referenced_locally
	let scope = $state({
		...asked,
		collection: collections.some((c) => c.collection.id === asked.collection)
			? asked.collection
			: null,
		tag: tags.some((g) => g.name === asked.tag) ? asked.tag : null
	});
	let found = $state.raw<ModelScores | null>(null);
	const action = new Action();
	const exporting = new Action();
	let ticket = 0;

	$effect(() => {
		kept.models = { ...scope };
	});

	$effect(() => {
		const { collection, tag } = scope;
		const mine = ++ticket;
		void action.run(
			() => projectsApi.models(projectId, collection, tag),
			(answer) => {
				if (mine === ticket) found = answer;
			}
		);
	});

	async function save() {
		const path = await pickTableSave(t.file(projectName));
		if (!path) return;
		await exporting.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(
				tableExported(
					t.exported,
					await projectsApi.exportModels(projectId, scope.collection, scope.tag, path)
				)
			);
		});
	}
</script>

<div class="view" aria-busy={action.busy}>
	<p class="lede muted">{t.lede}</p>
	<div class="controls">
		<ScopePicks bind:scope {collections} {tags} documentsOnly />
		<button
			type="button"
			class="btn sm"
			disabled={exporting.busy || !found?.tasks.length}
			onclick={save}
		>
			{t.export}
		</button>
	</div>
	{#if action.error || exporting.error}
		<p class="chip danger" role="alert">{action.error ?? exporting.error}</p>
	{/if}
	{#if found}
		{#each found.tasks as of (of.task)}
			<ModelsTable {of} enough={found.enough_pages} />
		{:else}
			<p>{t.empty}</p>
		{/each}
	{:else if action.busy}
		<p class="muted" role="status">{t.loading}</p>
	{/if}
</div>

<style>
	.view {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
		align-content: start;
		min-width: 0;
	}
	.lede {
		max-width: 44rem;
		font-size: var(--type-sm);
	}
	.controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
</style>
