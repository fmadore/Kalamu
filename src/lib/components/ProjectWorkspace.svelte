<script lang="ts">
	// One project: its collections down the side, the documents of the one chosen (or all) in a
	// table, a search through the text of every document, what in them needs checking, its
	// dictionary of the names its analyses found, and its activity, the jobs that read them.
	// It opens on the pane it was left on, remembered on this computer. Files dropped on the
	// window join it.
	import { onMount } from 'svelte';
	import AttachDialog from './AttachDialog.svelte';
	import DictionaryView from './DictionaryView.svelte';
	import DocumentTable from './DocumentTable.svelte';
	import ExportDialog from './ExportDialog.svelte';
	import FindOriginalsDialog from './FindOriginalsDialog.svelte';
	import HandoffView from './HandoffView.svelte';
	import Icon from './Icon.svelte';
	import TermLink from './TermLink.svelte';
	import ProjectActionMenu from './ProjectActionMenu.svelte';
	import ProjectActivity from './ProjectActivity.svelte';
	import ProjectEditForm from './ProjectEditForm.svelte';
	import ProjectNewFiles from './ProjectNewFiles.svelte';
	import ProjectSearch from './ProjectSearch.svelte';
	import ProjectMap from './ProjectMap.svelte';
	import MatrixView from './MatrixView.svelte';
	import ModelsView from './ModelsView.svelte';
	import TimelineView from './TimelineView.svelte';
	import ProjectSections from './ProjectSections.svelte';
	import ProjectStart from './ProjectStart.svelte';
	import ReferencesDialog from './ReferencesDialog.svelte';
	import ReviewQueue from './ReviewQueue.svelte';
	import SaveProjectDialog from './SaveProjectDialog.svelte';
	import OcrXmlImport from './OcrXmlImport.svelte';
	import SubtitlesImport from './SubtitlesImport.svelte';
	import ThemesView from './ThemesView.svelte';
	import type { ProjectView } from '#lib/bindings/ProjectView.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { changed, type Draft } from '#lib/described.js';
	import { Action } from '#lib/action.svelte.js';
	import { formatDate, messages } from '#lib/i18n/index.js';
	import { forgetBrief } from '#lib/interviewBrief.svelte.js';
	import { countNewFiles, stopCounting } from '#lib/newFiles.svelte.js';
	import { forget, go, guardDraft, leaveThen, returnTo, settle } from '#lib/nav.svelte.js';
	import {
		app,
		refreshProjects,
		takeDrops,
		type ProjectPane,
		type ReuseAsk
	} from '#lib/state.svelte.js';
	import { OcrXmlFiles } from '#lib/ocrXml.svelte.js';
	import { Subtitles } from '#lib/subtitles.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { keepFor, recallFor } from '#lib/stored.js';
	import { ask, pickDocuments, pickFolder } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';
	import type { DescriptionField } from '#lib/bindings/DescriptionField.js';
	import type { LibraryFetched } from '#lib/bindings/LibraryFetched.js';
	import type { Volume } from '#lib/bindings/Volume.js';
	import { describedBy } from '#lib/library.js';
	import LibraryDialog from './LibraryDialog.svelte';

	let {
		projectId,
		collectionId,
		opening,
		selection = [],
		handoffId,
		pipelineId,
		documents,
		reuse
	}: {
		projectId: string;
		collectionId?: string;
		/** The pane to open on; the one it was left on when not given. */
		opening?: ProjectPane;
		/** Documents chosen in the table, for the list of what to check. */
		selection?: string[];
		/** A reviewed selection that went on, to open among those that did. */
		handoffId?: string;
		/** The pipeline the reviewed selection opens with, and the documents alone it takes. */
		pipelineId?: string;
		documents?: string[];
		/** A document whose reused passages the search opens on. */
		reuse?: ReuseAsk;
	} = $props();
	const m = messages();

	let view = $state<ProjectView | null>(null);
	const action = new Action({ after: () => load() });
	const PANE_KEY = 'kalamu.project.pane';
	const PANES: ProjectPane[] = [
		'documents',
		'search',
		'timeline',
		'map',
		'queue',
		'handoff',
		'matrix',
		'models',
		'dictionary',
		'themes',
		'activity'
	];
	let pane = $state<ProjectPane>(
		// svelte-ignore state_referenced_locally
		opening ??
			recallFor(PANE_KEY, projectId, (v) => PANES.find((p) => p === v) ?? null) ??
			'documents'
	);
	let editing = $state(false);
	let draftName = $state('');
	let draftDescription = $state('');
	let draftDefaults = $state<Draft>({});
	let naming = $state<null | { id: string | null; name: string }>(null);
	let attaching = $state(false);
	/** Add from a digital library (IIIF) is open. */
	let fromLibrary = $state(false);
	let exporting = $state(false);
	/** Fill descriptions from Zotero (#217) is open. */
	let referencing = $state(false);
	let saving = $state(false);
	let adding = $state(false);
	/** Find the files… (#213) is open. */
	let finding = $state(false);
	const missing = $derived(view?.documents.filter((d) => d.missing).length ?? 0);
	/** Add what is new… (#589) is open. */
	let addingNew = $state(false);
	/** Transcripts to import (#674), chosen from the menu or dropped. */
	const subtitles = new Subtitles();
	/** Placed PAGE/ALTO XML extractions to import (#699), chosen from the menu or dropped. */
	const ocrXml = new OcrXmlFiles();

	// Asked again for a pane (the list of what to check, from the table's selection), it opens.
	$effect(() => {
		if (opening) {
			pane = opening;
			keepFor(PANE_KEY, projectId, opening, 100);
		}
	});

	/** Shows a pane, remembered on this computer and in the view, so Back returns to it. A note
	 * being written on the one left is asked about first. */
	function showPane(to: ProjectPane) {
		if (to === pane) return;
		leaveThen(() => {
			pane = to;
			keepFor(PANE_KEY, projectId, to, 100);
			// What the reviewed selection or the search was opened with was for that once.
			const once = { pipelineId: undefined, documents: undefined, reuse: undefined };
			if (app.view.name === 'projects') settle({ ...app.view, ...once, pane: to });
		});
	}

	const project = $derived(view?.project);
	const collection = $derived(view?.collections.find((c) => c.collection.id === collectionId));

	// Renamed from the sidebar while open: follow the sidebar's updated name immediately.
	$effect(() => {
		const listed = app.projects.find((p) => p.project.id === projectId)?.project;
		if (view && listed && view.project.name !== listed.name) {
			view.project.name = listed.name;
		}
	});

	/** Whether the project was read once already: the sidebar read the projects as it opened. */
	let read = false;

	/** Reads the project, after a change made to it here as when it opens. */
	async function load() {
		try {
			view = await api.projectView(projectId);
			// The sidebar lists the projects by name with their documents: a project renamed,
			// archived or given documents here changes there too.
			if (read) void refreshProjects();
			read = true;
		} catch (e) {
			action.fail(e);
		}
	}

	/** Reads the project, then counts what is new in its folders, which its page never waits for:
	 * as it opens, and when its documents name other files. */
	async function loadThenCount() {
		await load();
		void countNewFiles(projectId);
	}

	function show(id?: string) {
		keepFor(PANE_KEY, projectId, 'documents', 100);
		go({ name: 'projects', projectId, collectionId: id, pane: 'documents' });
	}

	function startEdit() {
		draftName = project?.name ?? '';
		draftDescription = project?.description ?? '';
		draftDefaults = { ...(project?.source_defaults ?? {}) };
		editing = true;
	}

	/** The project's details being edited are asked about before they are lost. */
	const unsaved = $derived(
		editing &&
			(draftName !== (project?.name ?? '') ||
				draftDescription !== (project?.description ?? '') ||
				changed(draftDefaults, project?.source_defaults ?? {}))
	);
	onMount(() => guardDraft({ dirty: () => unsaved, discard: () => (editing = false) }));

	async function saveEdit(e: SubmitEvent) {
		e.preventDefault();
		const defaults = $state.snapshot(draftDefaults);
		const defaultsChanged = changed(defaults, project?.source_defaults ?? {});
		await action.run(async () => {
			await api.updateProject(projectId, draftName, draftDescription);
			if (defaultsChanged) await api.setSourceDefaults(projectId, defaults);
		});
		if (!action.error) editing = false;
	}

	/** Keeps the project on this computer at once; lifting it asks first, saying what it means. */
	async function setKept(kept: boolean) {
		if (!project) return;
		if (!kept && !(await ask(m.projects.liftConfirm(project.name)))) return;
		await action.run(() => api.setProjectKeptHere(projectId, kept));
	}

	async function remove() {
		if (!project) return;
		if (!(await ask(m.projects.deleteConfirm(project.name, view?.copied_originals ?? 0)))) return;
		try {
			await api.deleteProject(projectId);
			forgetBrief(projectId);
			forget((v) => 'projectId' in v && v.projectId === projectId, { name: 'projects' });
		} catch (e) {
			action.fail(e);
		}
	}

	async function saveCollection(e: SubmitEvent) {
		e.preventDefault();
		if (!naming) return;
		const { id, name } = naming;
		naming = null;
		if (id) {
			await action.run(() => api.renameCollection(projectId, id, name));
		} else {
			let created: string | undefined;
			await action.run(async () => (created = (await api.createCollection(projectId, name)).id));
			if (created) show(created);
		}
	}

	async function removeCollection() {
		if (!collection) return;
		if (!(await ask(m.projects.deleteCollectionConfirm(collection.collection.name)))) return;
		await action.run(() => api.deleteCollection(projectId, collection.collection.id));
		show();
	}

	/** Files chosen, dropped or found in a folder, read and added as documents; `refused` files
	 * were already found to be of no kind Kalamu reads. The project looks from then on in the
	 * folders among `given`, what the researcher chose or dropped. Returns the files added. */
	async function addPaths(
		paths: string[],
		refused = 0,
		given: string[] = [],
		notRead = m.projects.notReadable
	): Promise<string[]> {
		if (paths.length === 0 && refused === 0) return [];
		adding = true;
		action.error = null;
		try {
			const inspected = paths.length > 0 ? await api.inspectFiles(paths) : [];
			const sources = inspected.map((f) => f.source).filter((s): s is SourceFile => !!s);
			const unread = inspected.length - sources.length + refused;
			if (sources.length > 0) {
				await api.addDocuments(projectId, sources, collectionId ?? null, given);
				toast(m.projects.addedFiles(sources.length));
			}
			if (unread > 0) action.error = notRead(unread);
			await loadThenCount();
			return sources.map((s) => s.path);
		} catch (e) {
			action.fail(e);
			return [];
		} finally {
			adding = false;
		}
	}

	/** Files and folders chosen or dropped, a folder opened to the files in it of every kind
	 * Kalamu reads, then added; subtitles are imported instead. */
	async function addExpanded(paths: string[]) {
		if (paths.length === 0) return;
		try {
			const found = await api.expandPaths(paths, null);
			subtitles.take(paths, found);
			ocrXml.take(paths, found);
			// A file it does not read is said to be left out; a folder with nothing in it is not.
			const refused = found.refused.filter((r) => !r.folder).length;
			await addPaths(found.paths, refused, paths);
		} catch (e) {
			action.fail(e);
		}
	}

	/** A library's volume, fetched and made one document (#286), added to the project, its
	 * description filled with the manifest's values the researcher ticked, where the document
	 * leaves a part empty. */
	async function addFetched(fetched: LibraryFetched, volume: Volume, ticked: DescriptionField[]) {
		fromLibrary = false;
		const document = fetched.document;
		if (!document) return;
		await action.run(async () => {
			const [id] = await api.addDocuments(projectId, [document.source], collectionId ?? null);
			if (id && ticked.length > 0) {
				const held = (await api.documentDetail(projectId, id)).document.source_description;
				await api.describeDocument(projectId, id, describedBy(volume.offered, ticked, held));
			}
			toast(m.library.added(document.source.pages?.length ?? 0));
			await load();
		});
	}

	async function addFolder() {
		const folder = await pickFolder();
		if (folder) await addExpanded([folder]);
	}

	onMount(() => {
		void loadThenCount();
		// The pane opened on is set in the view, for Back to come back to it whatever is
		// remembered by then.
		if (app.view.name === 'projects' && !app.view.pane) settle({ ...app.view, pane });
		const release = takeDrops(m.projects.dropHere, (paths) => void addExpanded(paths));
		return () => {
			release();
			stopCounting(projectId);
		};
	});
</script>

<header class="masthead">
	<div class="identity">
		<button type="button" class="back" onclick={() => returnTo({ name: 'projects' })}>
			<Icon name="back" size={14} />{m.projects.back}
		</button>
		<h1>{project?.name ?? ''}</h1>
		{#if project?.kept_here != null}
			<span class="chip kept-badge"><Icon name="lock" size={12} />{m.projects.keptBadge}</span>
		{/if}
		{#if project?.description}<p class="lede">{project.description}</p>{/if}
	</div>
	{#if project}
		<div class="tools">
			<ProjectActionMenu
				label={m.projects.projectMenu}
				menuLabel={m.projects.projectMenuLabel(project.name)}
				items={[
					{ id: 'edit', label: m.projects.edit, icon: 'edit', run: startEdit },
					{
						id: 'export',
						label: m.projects.describe.export,
						icon: 'download',
						run: () => (exporting = true)
					},
					{
						id: 'zotero',
						label: m.references.open,
						icon: 'glossary',
						title: m.references.openHint,
						run: () => (referencing = true)
					},
					{
						id: 'save',
						label: m.projectFile.save,
						icon: 'download',
						run: () => (saving = true)
					},
					{
						id: 'keep',
						label: project.kept_here == null ? m.projects.keep : m.projects.lift,
						icon: 'lock',
						run: () => void setKept(project.kept_here == null)
					},
					{
						id: 'archive',
						label: project.archived ? m.projects.restore : m.projects.archive,
						icon: project.archived ? 'restore' : 'archive',
						separated: true,
						run: () => void action.run(() => api.archiveProject(projectId, !project.archived))
					},
					{
						id: 'delete',
						label: m.projects.delete,
						danger: true,
						separated: true,
						run: () => void remove()
					}
				]}
			/>
		</div>
	{/if}
</header>

{#if action.error}<p class="chip danger set-in" role="alert">{action.error}</p>{/if}
{#if project}
	<SubtitlesImport
		{subtitles}
		project={{ id: project.id, name: project.name, collectionId }}
		onimported={() => void loadThenCount()}
	/>
	<OcrXmlImport
		{ocrXml}
		project={{ id: project.id, name: project.name, collectionId }}
		onimported={() => void loadThenCount()}
	/>
{/if}
{#if project?.archived}<p class="notice set-in">{m.projects.archivedNotice}</p>{/if}
{#if project?.kept_here != null}
	<p class="notice set-in">
		<Icon name="lock" size={14} /><span>
			{m.projects.keptNotice(formatDate(project.kept_here))}<TermLink term="keptHere" />
		</span>
	</p>
{/if}

{#if editing}
	<ProjectEditForm
		bind:name={draftName}
		bind:description={draftDescription}
		bind:defaults={draftDefaults}
		onsubmit={saveEdit}
		oncancel={() => (editing = false)}
	/>
{/if}

{#if view}
	<div class="frame">
		<div class="workspace">
			<ProjectSections
				{view}
				{pane}
				{collectionId}
				bind:naming
				onshow={show}
				onpane={showPane}
				onname={saveCollection}
			/>

			<section class="main">
				{#if pane === 'activity'}
					<ProjectActivity jobs={view.jobs} />
				{:else if pane === 'search'}
					<h2 class="sr-only">{m.search.title}</h2>
					<ProjectSearch
						{projectId}
						documents={view.documents}
						{reuse}
						collections={view.collections}
						tags={view.tags}
						ontimeline={() => showPane('timeline')}
						unread={view.documents.every((d) => d.tasks.length === 0)}
					/>
				{:else if pane === 'timeline'}
					<h2 class="sr-only">{m.timeline.title}</h2>
					<TimelineView
						{projectId}
						projectName={view.project.name}
						collections={view.collections}
						tags={view.tags}
					/>
				{:else if pane === 'map'}
					<h2 class="sr-only">{m.meaning.map.title}</h2>
					<ProjectMap
						{projectId}
						collections={view.collections}
						onsearch={() => showPane('search')}
					/>
				{:else if pane === 'queue'}
					{#key selection.join(',')}
						<ReviewQueue
							{projectId}
							projectName={view.project.name}
							collections={view.collections}
							{selection}
						/>
					{/key}
				{:else if pane === 'handoff'}
					<!-- Opened anew with the documents another table lacks. -->
					{#key documents}
						<HandoffView
							{view}
							{collectionId}
							{handoffId}
							opening={{ pipelineId, documents }}
							onchange={load}
						/>
					{/key}
				{:else if pane === 'matrix'}
					<MatrixView {view} {collectionId} onchange={load} />
				{:else if pane === 'models'}
					<h2 class="sr-only">{m.models.title}</h2>
					<ModelsView
						{projectId}
						projectName={view.project.name}
						collections={view.collections}
						tags={view.tags}
					/>
				{:else if pane === 'dictionary'}
					<DictionaryView
						{projectId}
						projectName={view.project.name}
						collections={view.collections}
					/>
				{:else if pane === 'themes'}
					<ThemesView
						{projectId}
						projectName={view.project.name}
						keptHere={view.project.kept_here != null}
					/>
				{:else}
					<div class="toolbar">
						{#if collection}
							{#if naming?.id === collection.collection.id}
								<form class="naming" onsubmit={saveCollection}>
									<!-- svelte-ignore a11y_autofocus -->
									<input
										type="text"
										bind:value={naming.name}
										aria-label={m.projects.collectionName}
										autofocus
										onkeydown={(e) => e.key === 'Escape' && (naming = null)}
									/>
								</form>
							{:else}
								<h2>{collection.collection.name}</h2>
								<button
									class="btn ghost sm"
									onclick={() =>
										(naming = { id: collection.collection.id, name: collection.collection.name })}
								>
									{m.projects.renameCollection}
								</button>
								<button class="btn ghost danger sm" onclick={removeCollection}>
									{m.projects.deleteCollection}
								</button>
							{/if}
						{:else}
							<h2>{m.projects.allDocuments}</h2>
						{/if}
						<span class="grow"></span>
						<div class="add-actions">
							<button
								type="button"
								class="btn sm"
								disabled={adding}
								onclick={async () => addPaths(await pickDocuments())}
							>
								<Icon name="add-file" size={14} />{m.projects.addFiles}
							</button>
							<ProjectActionMenu
								label={m.projects.addMenu}
								menuLabel={m.projects.addMenuLabel}
								items={[
									{
										id: 'folder',
										label: m.projects.addFolder,
										icon: 'folder',
										disabled: adding,
										run: () => void addFolder()
									},
									{
										id: 'new',
										label: m.newFiles.open,
										icon: 'add-file',
										title: m.newFiles.openHint,
										disabled: adding,
										run: () => (addingNew = true)
									},
									{
										id: 'library',
										label: m.library.open,
										icon: 'download',
										title: m.library.openHint,
										disabled: adding,
										run: () => (fromLibrary = true)
									},
									{
										id: 'transcripts',
										label: m.transcripts.open,
										icon: 'imported',
										title: m.transcripts.openHint,
										disabled: adding,
										run: () => subtitles.open()
									},
									{
										id: 'ocr-xml',
										label: m.ocrXml.open,
										icon: 'imported_ocr',
										title: m.ocrXml.openHint,
										disabled: adding,
										run: () => ocrXml.open()
									},
									{
										id: 'attach',
										label: m.projects.attachJob,
										icon: 'link',
										run: () => (attaching = true)
									}
								]}
							/>
						</div>
					</div>
					{#if missing > 0}
						<p class="notice slim">
							<span>{m.originals.notice(missing)}</span>
							<button type="button" class="btn sm" onclick={() => (finding = true)}>
								<Icon name="folder" size={14} />{m.originals.find}
							</button>
						</p>
					{/if}
					<ProjectNewFiles
						project={view.project}
						collection={collection?.collection}
						{adding}
						bind:open={addingNew}
						add={(paths, notRead) => addPaths(paths, 0, [], notRead)}
						onerror={(message) => (action.error = message)}
					/>
					{#if view.documents.length === 0}
						<ProjectStart />
					{:else}
						<DocumentTable
							{projectId}
							projectName={view.project.name}
							rows={view.documents}
							collections={view.collections}
							tags={view.tags}
							choices={view.choices}
							{collectionId}
							onchange={load}
							onerror={(e) => (action.error = e)}
						/>
					{/if}
				{/if}
			</section>
		</div>
	</div>
{/if}

{#if exporting}
	<ExportDialog
		{projectId}
		{collectionId}
		name={collection?.collection.name ?? project?.name ?? ''}
		onclose={() => (exporting = false)}
	/>
{/if}

{#if referencing}
	<ReferencesDialog {projectId} onclose={() => (referencing = false)} onchange={load} />
{/if}

{#if saving}
	<SaveProjectDialog {projectId} onclose={() => (saving = false)} />
{/if}

{#if finding}
	<FindOriginalsDialog
		{projectId}
		onclose={() => (finding = false)}
		onchange={() => void loadThenCount()}
	/>
{/if}

{#if fromLibrary}
	<LibraryDialog
		describe
		onclose={() => (fromLibrary = false)}
		ondone={(fetched, volume, ticked) => void addFetched(fetched, volume, ticked)}
	/>
{/if}

{#if attaching && view}
	<AttachDialog
		{projectId}
		{collectionId}
		documents={view.documents}
		onclose={(attached) => {
			attaching = false;
			if (attached > 0) {
				toast(m.projects.attach.attached(attached));
				void loadThenCount();
			}
		}}
	/>
{/if}

<style>
	.identity {
		flex: 1 1 14rem;
	}
	.identity h1 {
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.kept-badge {
		max-width: 100%;
	}
	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		flex: none;
	}
	/* Measured on itself, whether the app's sidebar is open or folded: `ProjectSections` follows it
	   too. */
	.frame {
		container: project / inline-size;
	}
	/* Down to the foot of the window, so the column of sections keeps its rule. */
	.workspace {
		display: grid;
		grid-template-columns: 14rem minmax(0, 1fr);
		min-height: calc(100vh - 3.5rem);
	}
	.grow {
		flex: 1;
		min-width: 0;
	}
	.naming {
		padding: var(--space-1) 0;
	}
	.naming input {
		width: 100%;
	}
	.main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		align-content: start;
		gap: var(--space-3);
		padding: var(--space-4) var(--space-5) var(--space-7);
		min-width: 0;
	}
	.toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.toolbar h2 {
		font-size: var(--type-lg);
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.add-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	@container project (max-width: 64rem) {
		.workspace {
			grid-template-columns: minmax(0, 1fr);
			grid-template-rows: auto 1fr;
		}
	}
	@media (max-width: 820px) {
		.main {
			padding: var(--space-4) var(--space-4) var(--space-6);
		}
	}
</style>
