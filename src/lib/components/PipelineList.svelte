<script lang="ts">
	// Saved pipelines at the top of New job: apply one, export its record, delete it, or import
	// one shared by a colleague.
	import TermLink from './TermLink.svelte';
	import Icon from './Icon.svelte';
	import type { Pipeline } from '#lib/bindings/Pipeline.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { baseName } from '#lib/paths.js';
	import { ask, askForFolders, pickJsonSave, pickPresetFile } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		pipelines = $bindable(),
		onapply,
		onerror
	}: {
		pipelines: Pipeline[];
		onapply: (p: Pipeline) => void;
		onerror: (message: string) => void;
	} = $props();

	const m = $derived(messages());

	const action = new Action({ report: (message) => onerror(message) });
	const attempt = (work: () => Promise<void>) => action.run(work);

	const exportPipeline = (p: Pipeline) =>
		attempt(async () => {
			const path = await pickJsonSave(p.name);
			if (!path) return;
			// The Markdown goes beside the JSON: in the Mac App Store's build, its folder is asked for.
			if (!(await askForFolders([path]))) return;
			const markdown = await api.exportPipeline(p.id, path);
			const file = (baseName(path) || path).replace(/\.json$/i, '');
			toast(m.newJob.pipelineExported(file, baseName(markdown) || markdown));
		});

	const importPipeline = () =>
		attempt(async () => {
			const path = await pickPresetFile();
			if (!path) return;
			const imported = await api.importPipeline(path);
			pipelines = await api.listPipelines();
			toast(m.newJob.pipelineImported(imported.name));
		});

	const deletePipeline = (p: Pipeline) =>
		attempt(async () => {
			if (!(await ask(m.newJob.pipelineDeleteConfirm(p.name)))) return;
			await api.deletePipeline(p.id);
			pipelines = await api.listPipelines();
		});
</script>

<section class="pipelines" aria-labelledby="pipelines-label">
	<div class="head">
		<h2 id="pipelines-label" class="label">
			{m.newJob.pipelinesTitle}<TermLink term="pipeline" />
		</h2>
		<button class="btn sm ghost" onclick={importPipeline}>{m.newJob.pipelineImport}</button>
	</div>
	{#if pipelines.length > 0}
		<ul>
			{#each pipelines as p (p.id)}
				<li>
					<button class="pipeline" onclick={() => onapply(p)}>
						<strong>{p.name}</strong>
						<span class="muted">{m.task[p.task]}</span>
					</button>
					<button
						class="x"
						aria-label={m.newJob.pipelineExport(p.name)}
						title={m.newJob.pipelineExport(p.name)}
						onclick={() => exportPipeline(p)}
					>
						<Icon name="download" size={14} />
					</button>
					<button
						class="x"
						aria-label={m.newJob.pipelineDelete(p.name)}
						title={m.newJob.pipelineDelete(p.name)}
						onclick={() => deletePipeline(p)}
					>
						<Icon name="close" size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.pipelines {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-1) var(--space-3);
	}
	.head h2 {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	li {
		display: flex;
		max-width: 100%;
		align-items: stretch;
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
	}
	li:hover {
		border-color: var(--line-hover);
	}
	.pipeline {
		display: grid;
		min-width: 0;
		overflow-wrap: anywhere;
		text-align: left;
		gap: 1px;
		padding: var(--space-2) var(--space-3);
		border: 0;
		background: none;
		cursor: pointer;
		color: var(--text-body);
		font-size: var(--type-sm);
	}
	.pipeline strong {
		color: var(--text-bright);
		font-weight: 500;
	}
	.pipeline .muted {
		font-size: var(--type-xs);
	}
	.x {
		display: grid;
		place-items: center;
		border: 0;
		border-left: 1px solid var(--line);
		background: none;
		cursor: pointer;
		padding: 0 var(--space-2);
		color: var(--text-muted);
	}
	.x:hover {
		color: var(--text-bright);
	}
	@media (max-width: 520px) {
		ul {
			max-height: 8.5rem;
			overflow-y: auto;
			padding: var(--space-1);
		}
		li {
			width: 100%;
		}
		.pipeline {
			flex: 1;
			padding-block: var(--space-1);
		}
	}
</style>
