<script lang="ts">
	// What can be done with the documents chosen in a project's table: send them to New job or a
	// workflow, organise their collections and tags (`DocumentOrganiseDialog`), or open More for
	// comparison, what to check, screening and removal (`ProjectActionMenu`). While the table is
	// filtered by an answer, the researcher's own decision on them, Keep or Set aside, is one
	// click: one of two tags, the other taken off, so the model's answer is never changed.
	import type { ComponentProps } from 'svelte';
	import CompareDialog from './CompareDialog.svelte';
	import DocumentOrganiseDialog from './DocumentOrganiseDialog.svelte';
	import Icon from './Icon.svelte';
	import ProjectActionMenu from './ProjectActionMenu.svelte';
	import ScreeningDialog from './ScreeningDialog.svelte';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import type { Job } from '#lib/bindings/Job.js';
	import type { SelectionComparison } from '#lib/bindings/SelectionComparison.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import type { Action } from '#lib/action.svelte.js';
	import { selectionWhyNot } from '#lib/compareWith.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		isImportedDocument,
		isOcrXml,
		isTranscript,
		selectionPaths,
		tagsOf,
		taskFor
	} from '#lib/projects.js';
	import { forgetDocuments, go } from '#lib/nav.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { ask } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		projectName,
		collectionId,
		collections,
		tags,
		chosen,
		action,
		deciding,
		onclear,
		onchange
	}: {
		projectId: string;
		projectName: string;
		collectionId?: string;
		collections: CollectionView[];
		tags: TagView[];
		chosen: DocumentRow[];
		/** Runs a change to the documents chosen, then clears the choice and reads the project. */
		action: Action;
		/** The table is filtered by an answer: the researcher's decision is offered. */
		deciding: boolean;
		onclear: () => void;
		onchange: () => Promise<void>;
	} = $props();
	const m = messages();
	const compareWhyId = $props.id();

	let organising = $state(false);
	let screening = $state<string[] | null>(null);

	const chosenTags = $derived(tagsOf(chosen));
	const paths = $derived(selectionPaths(chosen));
	/** Why a selection of imported transcripts or XML extractions alone gives a job no file. */
	const noFiles = $derived(
		chosen.every(isTranscript)
			? m.transcripts.useItsText
			: chosen.every(isOcrXml)
				? m.ocrXml.useItsText
				: chosen.every(isImportedDocument)
					? m.ocrXml.useItsText
					: undefined
	);
	const ids = () => chosen.map((r) => r.document.id);
	const project = $derived({ id: projectId, name: projectName, collectionId });

	async function addTo(id: string) {
		if (!id) return;
		const of = ids();
		await action.run(() => api.addToCollection(projectId, id, of));
	}

	async function addTag(name: string) {
		const of = ids();
		await action.run(() => api.tagDocuments(projectId, of, name));
	}

	async function removeTag(name: string) {
		if (!name) return;
		const of = ids();
		await action.run(() => api.untagDocuments(projectId, of, name));
	}

	/** Keep or Set aside: one tag given, every other decision tag taken off, in any language
	 * (Rust's rule, `decide_documents`). */
	async function decide(keep: boolean) {
		const of = ids();
		await action.run(
			() => api.decideDocuments(projectId, of, keep ? 'keep' : 'set_aside', m.locale.tag),
			async (decided) => {
				onclear();
				await onchange();
				toast(m.screening.decided(decided.given ?? '', of.length));
			}
		);
	}

	async function removeFromCollection() {
		if (!collectionId) return;
		const from = collectionId;
		const of = ids();
		const name = collections.find((c) => c.collection.id === from)?.collection.name ?? '';
		await action.run(
			() => api.removeFromCollection(projectId, from, of),
			async () => {
				onclear();
				await onchange();
				// Put back from the toast: the documents themselves stay in the project.
				toast(m.projects.removedFromCollection(of.length, name), {
					action: {
						label: m.common.undo,
						run: () => void action.run(() => api.addToCollection(projectId, from, of))
					}
				});
			}
		);
	}

	async function removeDocuments() {
		if (!(await ask(m.projects.removeDocumentsConfirm(chosen.length)))) return;
		const of = ids();
		await action.run(async () => {
			await api.deleteDocuments(projectId, of);
			forgetDocuments(projectId, of);
		});
	}

	/** Whether the documents chosen can be compared with another model, as the project says:
	 * read again whenever the choice changes, the slower answer for an older choice dropped. */
	let comparable = $state<SelectionComparison | null>(null);
	let comparableTicket = 0;
	$effect(() => {
		const of = ids();
		const mine = ++comparableTicket;
		comparable = null;
		void api
			.selectionComparison(projectId, of)
			.then((found) => {
				if (mine === comparableTicket) comparable = found;
			})
			.catch(() => undefined);
	});
	const whyNot = $derived(comparable ? selectionWhyNot(comparable, m) : null);
	/** The comparison's dialog, for the job that read the documents and its files chosen. */
	let comparing = $state<{ job: Job; sources: string[] } | null>(null);

	async function compare() {
		if (comparable?.kind !== 'one_job') {
			if (whyNot) toast(whyNot);
			return;
		}
		const { job_id, sources } = comparable;
		await action.run(async () => {
			comparing = { job: await api.getJob(job_id), sources };
		}, null);
	}

	function newJob() {
		go({ name: 'new', task: taskFor(chosen), paths, project });
	}

	const moreItems: ComponentProps<typeof ProjectActionMenu>['items'] = $derived([
		// Not hidden when it cannot be done: why is said on it, and in a toast when chosen.
		{
			id: 'compare',
			label: m.newJob.compareAdd,
			icon: 'compare',
			ariaDisabled: comparable?.kind !== 'one_job',
			title: whyNot ?? undefined,
			describedBy: whyNot ? compareWhyId : undefined,
			run: () => void compare()
		},
		{
			id: 'check',
			label: m.queue.checkSelection,
			icon: 'flag',
			run: () => go({ name: 'projects', projectId, collectionId, pane: 'queue', selection: ids() })
		},
		{
			id: 'screen',
			label: m.screening.action,
			icon: 'search',
			run: () => (screening = ids())
		},
		{
			id: 'remove',
			label: m.projects.removeDocuments,
			danger: true,
			separated: true,
			run: () => void removeDocuments()
		}
	]);
</script>

<div class="selection-bar" role="toolbar" aria-label={m.projects.selected(chosen.length)}>
	<div class="summary">
		<span class="num">{m.projects.selected(chosen.length)}</span>
		<button type="button" class="btn ghost sm" onclick={onclear}>
			{m.projects.clearSelection}
		</button>
	</div>
	<div class="actions">
		{#if deciding}
			<button type="button" class="btn sm" onclick={() => decide(true)}>
				<Icon name="check" size={14} />{m.screening.keep}
			</button>
			<button type="button" class="btn sm" onclick={() => decide(false)}>
				{m.screening.setAside}
			</button>
		{/if}
		<button
			type="button"
			class="btn primary sm"
			disabled={paths.length === 0}
			title={noFiles}
			onclick={newJob}
		>
			<Icon name="plus" size={14} />{m.projects.newJobWith}
		</button>
		<button
			type="button"
			class="btn sm"
			disabled={paths.length === 0}
			title={noFiles}
			onclick={() => go({ name: 'workflows', paths, project })}
		>
			<Icon name="workflow" size={14} />{m.projects.workflowWith}
		</button>
		<button
			type="button"
			class="btn sm"
			aria-haspopup="dialog"
			aria-expanded={organising}
			onclick={() => (organising = true)}
		>
			<Icon name="tag" size={14} />{m.projects.organise}
		</button>
		<ProjectActionMenu
			label={m.projects.moreActions}
			menuLabel={m.projects.moreActionsLabel(chosen.length)}
			items={moreItems}
		/>
	</div>
</div>

{#if whyNot}<span id={compareWhyId} class="sr-only">{whyNot}</span>{/if}

{#if organising}
	<DocumentOrganiseDialog
		count={chosen.length}
		{collections}
		{collectionId}
		{tags}
		{chosenTags}
		busy={action.busy}
		onaddtocollection={addTo}
		onremovefromcollection={removeFromCollection}
		onaddtag={addTag}
		onremovetag={removeTag}
		onclose={() => (organising = false)}
	/>
{/if}

{#if comparing}
	<CompareDialog
		job={comparing.job}
		sources={comparing.sources}
		onclose={() => (comparing = null)}
	/>
{/if}

{#if screening}
	<ScreeningDialog {project} documents={screening} onclose={() => (screening = null)} />
{/if}

<style>
	.selection-bar {
		position: sticky;
		top: var(--space-2);
		z-index: 3;
		gap: var(--space-1) var(--space-2);
		font-size: var(--type-xs);
	}
	.summary,
	.actions {
		gap: var(--space-1);
		min-width: 0;
	}
	.summary {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		margin-right: auto;
		gap: var(--space-2);
	}
	@media (max-width: 680px) {
		.actions > button :global(svg.icon) {
			display: none;
		}
	}
	@media (max-width: 640px) {
		.actions :global(.btn) {
			white-space: normal;
			text-align: left;
		}
	}
	@media (max-height: 420px) {
		.selection-bar {
			position: static;
		}
	}
</style>
