<script lang="ts">
	// Projects: the list of them, one project's documents, or one document with its results.
	import DocumentView from './DocumentView.svelte';
	import ProjectList from './ProjectList.svelte';
	import ProjectWorkspace from './ProjectWorkspace.svelte';
	import type { ProjectPane, ReuseAsk } from '#lib/state.svelte.js';

	let {
		projectId,
		collectionId,
		documentId,
		pane,
		selection,
		handoffId,
		pipelineId,
		documents,
		reuse
	}: {
		projectId?: string;
		collectionId?: string;
		documentId?: string;
		pane?: ProjectPane;
		selection?: string[];
		handoffId?: string;
		pipelineId?: string;
		documents?: string[];
		reuse?: ReuseAsk;
	} = $props();
</script>

{#if !projectId}
	<ProjectList />
{:else if documentId}
	{#key documentId}
		<DocumentView {projectId} {documentId} />
	{/key}
{:else}
	{#key projectId}
		<ProjectWorkspace
			{projectId}
			{collectionId}
			opening={pane}
			{selection}
			{handoffId}
			{pipelineId}
			{documents}
			{reuse}
		/>
	{/key}
{/if}
