<script lang="ts">
	// One document: its original and how an archive describes it, its collections and tags, and
	// every result read from it across jobs, task by task, each opening its review. The researcher
	// can mark the result they rely on as
	// preferred; a newer run never takes its place.
	import DocumentGroups from './DocumentGroups.svelte';
	import DocumentReading from './DocumentReading.svelte';
	import DocumentResults from './DocumentResults.svelte';
	import DescriptionFields from './DescriptionFields.svelte';
	import MemoPanel from './MemoPanel.svelte';
	import PseudonymisedCopy from './PseudonymisedCopy.svelte';
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import SameContent from './SameContent.svelte';
	import type { DocumentDetail } from '#lib/bindings/DocumentDetail.js';
	import type { DocumentResult } from '#lib/bindings/DocumentResult.js';
	import { changed, type Draft } from '#lib/described.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { forgetDocuments, go, guardDraft, returnTo } from '#lib/nav.svelte.js';
	import { TEXT_TASKS } from '#lib/profiles.js';
	import { app, refreshProjects } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { ask } from '#lib/dialogs.js';
	import { api, revealInFolder } from '#lib/tauri.js';

	let { projectId, documentId }: { projectId: string; documentId: string } = $props();
	const m = messages();

	let detail = $state<DocumentDetail | null>(null);
	const project = $derived(detail?.project.project);

	// Renamed from the sidebar while open: update the project name in the back link.
	$effect(() => {
		const listed = app.projects.find((p) => p.project.id === projectId)?.project;
		if (detail && listed && detail.project.project.name !== listed.name) {
			detail.project.project.name = listed.name;
		}
	});
	const action = new Action({
		after: async () => {
			await load();
			// The sidebar counts each project's documents, one merged into another then gone from
			// them, and lists the project changed last first.
			void refreshProjects();
		}
	});
	let draftTitle = $state<string | null>(null);
	/** The description as the researcher edits it, from what is kept. */
	let draftDescription = $state<Draft>({});
	let resultsHeading = $state<HTMLHeadingElement | null>(null);
	const hasText = $derived(
		!!detail?.results.some((r) => r.finished > 0 && TEXT_TASKS.includes(r.task))
	);
	const describing = $derived(
		!!detail && changed(draftDescription, detail.document.source_description)
	);

	/** The collection the table showed, to go back to it. */
	const from = $derived(app.view.name === 'projects' ? app.view.collectionId : undefined);

	function openReview(r: DocumentResult) {
		go({ name: 'review', jobId: r.job_id, sourceId: r.source_id, setupId: r.setup_id });
	}

	function jumpToResults() {
		if (!resultsHeading) return;
		resultsHeading.scrollIntoView({
			behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth',
			block: 'start'
		});
		resultsHeading.tabIndex = -1;
		resultsHeading.addEventListener('blur', () => resultsHeading?.removeAttribute('tabindex'), {
			once: true
		});
		resultsHeading.focus({ preventScroll: true });
	}

	/** Reads the document again. A description being edited is kept, unless `fresh` (the first
	 * reading, or once the description is saved): a tag or a collection changed meanwhile does not
	 * throw it away. */
	async function load(fresh = false) {
		const keep = !fresh && describing;
		try {
			detail = await api.documentDetail(projectId, documentId);
			if (!keep) draftDescription = { ...detail.document.source_description };
		} catch (e) {
			action.fail(e);
		}
	}

	async function rename() {
		const title = draftTitle?.trim();
		draftTitle = null;
		if (!title || title === detail?.document.title) return;
		await action.run(() => api.renameDocument(projectId, documentId, title));
	}

	function renameKeys(e: KeyboardEvent) {
		if (e.key === 'Enter') void rename();
		else if (e.key === 'Escape') draftTitle = null;
	}

	async function saveDescription(e: SubmitEvent) {
		e.preventDefault();
		const description = $state.snapshot(draftDescription);
		await action.run(
			() => api.describeDocument(projectId, documentId, description),
			() => load(true)
		);
		if (!action.error) toast(m.projects.describe.saved);
	}

	function forgetReference() {
		void action.run(
			() => api.forgetReference(projectId, documentId),
			() => load(false)
		);
	}

	async function addTag(tag: string) {
		await action.run(() => api.tagDocuments(projectId, [documentId], tag));
	}

	function removeTag(tag: string) {
		void action.run(() => api.untagDocuments(projectId, [documentId], tag));
	}

	function toggleCollection(id: string, member: boolean) {
		void action.run(() =>
			member
				? api.removeFromCollection(projectId, id, [documentId])
				: api.addToCollection(projectId, id, [documentId])
		);
	}

	function prefer(r: DocumentResult) {
		void action.run(() =>
			r.preferred
				? api.setPreferred(projectId, documentId, r.task, null, null)
				: api.setPreferred(projectId, documentId, r.task, r.job_id, r.setup_id)
		);
	}

	async function detach(r: DocumentResult) {
		if (!(await ask(m.projects.document.detachConfirm))) return;
		await action.run(() => api.detachJob(projectId, documentId, r.job_id, r.source_id));
	}

	async function merge(id: string, title: string) {
		if (!(await ask(m.projects.document.mergeConfirm(title)))) return;
		await action.run(async () => {
			await api.mergeDocuments(projectId, id, documentId);
			forgetDocuments(projectId, [id]);
		});
	}

	onMount(() => {
		void load(true);
		return guardDraft({
			dirty: () => describing,
			discard: () => (draftDescription = { ...detail?.document.source_description })
		});
	});
</script>

<header class="masthead">
	<div>
		<button
			class="back"
			onclick={() => returnTo({ name: 'projects', projectId, collectionId: from })}
		>
			<Icon name="back" size={14} />{project?.name ?? m.projects.back}
		</button>
		{#if draftTitle !== null}
			<!-- svelte-ignore a11y_autofocus -->
			<input
				type="text"
				class="title-input"
				dir="auto"
				bind:value={draftTitle}
				aria-label={m.projects.document.title}
				autofocus
				onkeydown={renameKeys}
				onblur={rename}
			/>
		{:else}
			<h1 dir="auto">{detail?.document.title ?? ''}</h1>
			{#if detail}
				<button
					class="btn ghost sm icon"
					aria-label={m.projects.document.rename}
					title={m.projects.document.rename}
					onclick={() => (draftTitle = detail?.document.title ?? '')}
				>
					<Icon name="edit" size={14} />
				</button>
			{/if}
		{/if}
	</div>
</header>

{#if action.error}<p class="chip danger set-in" role="alert">{action.error}</p>{/if}

{#if detail && project}
	{const doc = $derived(detail.document)}
	<DocumentReading
		results={detail.results}
		kind={doc.source.kind}
		missing={detail.missing}
		onopen={openReview}
		onall={jumpToResults}
		onreused={hasText
			? () => go({ name: 'projects', projectId, pane: 'search', reuse: { documentId } })
			: undefined}
	/>

	<div class="sheet">
		<DocumentResults
			results={detail.results}
			kind={doc.source.kind}
			project={{ id: projectId, name: project.name }}
			bind:heading={resultsHeading}
			onopen={openReview}
			onprefer={prefer}
			ondetach={(r) => void detach(r)}
			onerror={(e) => (action.error = e)}
		/>

		<section class="card block" aria-labelledby="source-title">
			<h2 id="source-title">{m.projects.document.source}</h2>
			<p class="path mono">{doc.source.path}</p>
			<p class="facts">
				<span>{m.projects.kind[doc.source.kind]}</span>
				{#if doc.source.page_count}<span class="num">
						{m.newJob.pages(doc.source.page_count)}
					</span>{/if}
				{#if detail.missing}
					<span class="chip danger">{m.projects.missing}</span>
				{:else if doc.source.kind !== 'youtube'}
					<button
						class="btn ghost sm"
						onclick={() => action.run(() => revealInFolder(doc.source.path), null)}
					>
						<Icon name="folder" size={14} />{m.projects.document.reveal}
					</button>
				{/if}
			</p>
			{#if detail.missing}<p class="muted">{m.projects.missingHint}</p>{/if}
		</section>

		<section class="card block" aria-labelledby="description-title">
			<h2 id="description-title">{m.projects.describe.title}</h2>
			<p class="muted lede">{m.projects.describe.lede}</p>
			<form class="describe" onsubmit={saveDescription}>
				<DescriptionFields bind:value={draftDescription} inherited={project.source_defaults} />
				<div class="actions end">
					<button class="btn primary sm" disabled={!describing}>{m.projects.describe.save}</button>
				</div>
			</form>
			{#if detail.document.reference}
				<div class="reference">
					<p>
						{detail.document.reference.key
							? m.references.keptKey(detail.document.reference.key)
							: m.references.keptNoKey}
					</p>
					<button class="btn ghost sm" onclick={forgetReference} disabled={action.busy}>
						{m.references.forget}
					</button>
				</div>
			{/if}
		</section>

		<DocumentGroups
			project={detail.project}
			collections={detail.collections}
			tags={detail.document.tags}
			oncollection={toggleCollection}
			ontag={addTag}
			onuntag={removeTag}
		/>

		{#if detail.same_content.length > 0}
			<SameContent
				{projectId}
				documents={detail.same_content}
				onmerge={(id, title) => void merge(id, title)}
			/>
		{/if}

		<MemoPanel
			{projectId}
			projectName={project.name}
			target={{ kind: 'document', document_id: documentId }}
			showExport
		/>

		<PseudonymisedCopy {projectId} {documentId} project={{ id: projectId, name: project.name }} />
	</div>
{/if}

<style>
	.describe {
		display: grid;
		gap: var(--space-3);
	}
	.reference {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: center;
		font-size: var(--type-sm);
	}
	.reference p {
		margin: 0;
		overflow-wrap: anywhere;
	}
	.masthead h1 {
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.title-input {
		min-width: 18rem;
	}
	.block {
		gap: var(--space-2);
		padding-top: var(--space-4);
	}
	.path {
		color: var(--text-secondary);
	}
	.facts {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		font-size: var(--type-sm);
		color: var(--text-secondary);
	}
</style>
