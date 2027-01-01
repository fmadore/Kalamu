<script lang="ts">
	// Every project, newest change first, and a form to start one. Archived projects are kept
	// whole and listed on request. Each row opens a menu (its ⋯ button, a right click or
	// Shift+F10 / the menu key) to rename inline, archive or restore, save to a file or delete.
	import { onMount, tick } from 'svelte';
	import CheckProjectDialog from './CheckProjectDialog.svelte';
	import Icon from './Icon.svelte';
	import NameCut from './NameCut.svelte';
	import ProgressBar from './ProgressBar.svelte';
	import ProjectMenu from './ProjectMenu.svelte';
	import type { ProjectFileOpened } from '#lib/bindings/ProjectFileOpened.js';
	import { Action } from '#lib/action.svelte.js';
	import { formatDateTime, messages } from '#lib/i18n/index.js';
	import { focusName, RowRename } from '#lib/jobActions.svelte.js';
	import { go } from '#lib/nav.svelte.js';
	import {
		focusAfterProjectRemoval,
		ProjectMenuController,
		renameProject,
		type ProjectMenuOpener
	} from '#lib/projectActions.svelte.js';
	import { pickProjectFile } from '#lib/projectFile.js';
	import { app, refreshJobs, refreshProjects } from '#lib/state.svelte.js';
	import { sayFailure } from '#lib/toast.svelte.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';

	const m = messages();
	let loaded = $state(app.projectListStatus === 'ready');
	/** Reading and starting projects, what went wrong said above the list. */
	const action = new Action();
	let showArchived = $state(false);
	let creating = $state(false);
	let name = $state('');
	let description = $state('');

	/** A project file being opened, how far it has got, and what came in once it is open. */
	let opening = $state<{ done: number; total: number } | null>(null);
	let opened = $state<ProjectFileOpened | null>(null);
	/** A project file being checked without opening it. */
	let checking = $state<string | null>(null);

	let list = $state<HTMLUListElement | null>(null);
	let newButton = $state<HTMLButtonElement | null>(null);
	const menu = new ProjectMenuController();
	const rename = new RowRename(
		(id) =>
			list?.querySelector<HTMLButtonElement>(`button[data-project-menu="${CSS.escape(id)}"]`) ??
			null,
		renameProject
	);

	const projects = $derived(app.projects);
	const shown = $derived(projects.filter((p) => showArchived || !p.project.archived));
	const archivedCount = $derived(projects.filter((p) => p.project.archived).length);

	let lastMenuIndex = 0;
	$effect(() => {
		const id = menu.current?.project.project.id;
		if (!id) return;
		const idx = shown.findIndex((p) => p.project.id === id);
		if (idx >= 0) lastMenuIndex = idx;
	});

	async function afterRemoval(openerKind: ProjectMenuOpener) {
		await tick();
		focusAfterProjectRemoval({
			list,
			rowCount: shown.length,
			removedIndex: lastMenuIndex,
			openerKind,
			fallback: () => newButton
		});
	}

	async function load() {
		try {
			app.projects = await api.listProjects();
			app.projectListStatus = 'ready';
		} catch (e) {
			app.projectListStatus = 'failed';
			action.fail(e);
		} finally {
			loaded = true;
		}
	}

	async function create(e: SubmitEvent) {
		e.preventDefault();
		await action.run(
			() => api.createProject(name, description),
			(project) => {
				void refreshProjects();
				go({ name: 'projects', projectId: project.id });
			}
		);
	}

	/** Opens a project file as a new project, beside the others, and says what came in. */
	async function openFile() {
		const path = await pickProjectFile();
		if (!path) return;
		opened = null;
		opening = { done: 0, total: 0 };
		await action.run(
			() => api.openProjectFile(path),
			async (found) => {
				opened = found;
				await load();
				// Its jobs, copied in, are listed at once with the others.
				void refreshJobs().catch(sayFailure);
			}
		);
		opening = null;
	}

	/** Checks a project file without opening it, in a dialog that says what it found. */
	async function checkFile() {
		checking = await pickProjectFile();
	}

	onMount(() => {
		void load();
		return listenWhileMounted(() =>
			on.projectFileProgress((p) => {
				if (opening) opening = p;
			})
		);
	});
</script>

{#if menu.current}
	{const at = $derived(menu.current)}
	<ProjectMenu
		project={at.project}
		x={at.x}
		y={at.y}
		opener={at.opener}
		onrename={() => rename.start({ id: at.project.project.id, name: at.project.project.name })}
		onremoved={() => void afterRemoval(at.openerKind)}
		onclose={() => menu.close(at)}
	/>
{/if}

<header class="masthead">
	<div>
		<h1>{m.projects.title}</h1>
		<p class="lede">{m.projects.lede}</p>
	</div>
	{#if !creating}
		<div class="tools">
			<button class="btn" onclick={openFile} disabled={!!opening}>
				<Icon name="folder" />{m.projectFile.open}
			</button>
			<button class="btn" onclick={checkFile} disabled={!!opening}>
				<Icon name="check" />{m.projectFile.check}
			</button>
			<button bind:this={newButton} class="btn primary" onclick={() => (creating = true)}>
				<Icon name="plus" />{m.projects.newProject}
			</button>
		</div>
	{/if}
</header>

<div class="sheet">
	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}

	{#if opening}
		<div class="card opening" role="status">
			<span>{m.projectFile.opening}</span>
			<ProgressBar done={opening.done} total={opening.total || 1} label={m.projectFile.opening} />
		</div>
	{/if}
	{#if opened}
		{const project = $derived(opened)}
		<div class="card opened" role="status">
			<p>{m.projectFile.opened(project.name, project.documents, project.jobs)}</p>
			{#if !project.with_originals}<p class="muted">{m.projectFile.openedWithout}</p>{/if}
			{#if project.preparations > 0}
				<p class="muted">
					{m.projectFile.openedPreparations(project.preparations, project.preparations_kept_here)}
				</p>
			{/if}
			{#if project.missing_texts.length > 0}
				<div class="missing">
					<p>{m.projectFile.missingTexts(project.missing_texts.length)}</p>
					<ul class="bulleted">
						{#each project.missing_texts as text, i (i)}
							<li>
								{m.projectFile.missingText(
									text.documents.length > 0 ? text.documents.join(', ') : text.file_name,
									text.jobs.join(', ')
								)}
							</li>
						{/each}
					</ul>
				</div>
			{/if}
			<div>
				<button
					class="btn primary sm"
					onclick={() => go({ name: 'projects', projectId: project.project_id })}
				>
					<Icon name="project" size={14} />{project.name}
				</button>
			</div>
		</div>
	{/if}

	{#if creating}
		<form class="card create" onsubmit={create} aria-labelledby="new-project">
			<h2 id="new-project">{m.projects.newProject}</h2>
			<label class="field">
				<span>{m.projects.name}</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input type="text" bind:value={name} required autofocus />
			</label>
			<label class="field">
				<span>{m.projects.description}</span>
				<textarea rows="2" bind:value={description} placeholder={m.projects.descriptionHint}
				></textarea>
			</label>
			<div class="actions end">
				<button type="button" class="btn ghost" onclick={() => (creating = false)}>
					{m.projects.cancel}
				</button>
				<button class="btn primary" disabled={!name.trim()}>{m.projects.create}</button>
			</div>
		</form>
	{/if}

	{#if loaded && projects.length === 0 && !creating}
		<p class="muted">{m.projects.empty}</p>
	{/if}

	{#if shown.length > 0}
		<ul class="list" bind:this={list}>
			{#each shown as item, i (item.project.id)}
				{const { project, documents, collections, jobs } = $derived(item)}
				<li class={{ 'menu-open': menu.isOpen(project.id) }} data-row={i}>
					{#if rename.editing?.id === project.id}
						<div class="rename-row">
							<input
								class="rename"
								aria-label={m.projects.nameLabel}
								bind:value={rename.editing.name}
								onkeydown={rename.keys}
								onblur={rename.commit}
								{@attach focusName}
							/>
						</div>
					{:else}
						<button
							class="project"
							onclick={() => go({ name: 'projects', projectId: project.id })}
							oncontextmenu={(e) => menu.open(e, item)}
							onkeydown={(e) => menu.key(e, item)}
						>
							<span class="name">
								<Icon name="project" size={16} />
								<NameCut name={project.name} />
								{#if project.archived}<span class="chip">{m.projects.archived}</span>{/if}
								{#if project.kept_here != null}
									<span class="chip"><Icon name="lock" size={12} />{m.projects.keptBadge}</span>
								{/if}
							</span>
							{#if project.description}
								<span class="description">{project.description}</span>
							{/if}
							<span class="meta num">
								{m.projects.counts(documents, collections, jobs)} ·
								{m.projects.updated(formatDateTime(project.updated_at))}
							</span>
						</button>
						<button
							class="more btn ghost sm icon"
							data-project-menu={project.id}
							aria-label={m.projects.projectMenuLabel(project.name)}
							title={m.projects.projectMenuLabel(project.name)}
							aria-haspopup="menu"
							aria-expanded={menu.isOpen(project.id)}
							onpointerdown={(e) => menu.press(e, project.id)}
							onclick={(e) => menu.open(e, item)}
							onkeydown={(e) => menu.key(e, item)}
						>
							<Icon name="more" size={16} />
						</button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}

	{#if archivedCount > 0}
		<label class="inline archived">
			<input type="checkbox" bind:checked={showArchived} />
			{m.projects.showArchived} <span class="num muted">({archivedCount})</span>
		</label>
	{/if}
</div>

{#if checking}
	<CheckProjectDialog path={checking} onclose={() => (checking = null)} />
{/if}

<style>
	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.opening,
	.opened {
		display: grid;
		gap: var(--space-2);
		max-width: 48rem;
		padding-top: var(--space-3);
	}
	.missing {
		color: var(--text-secondary);
		font-size: var(--type-sm);
	}
	.missing ul {
		margin: var(--space-1) 0 0;
	}
	.create {
		display: grid;
		gap: var(--space-3);
		padding-top: var(--space-4);
		max-width: 36rem;
	}
	.list {
		display: grid;
		border-top: 1px solid var(--line);
	}
	.list li {
		position: relative;
		border-bottom: 1px solid var(--line-soft);
	}
	.more {
		position: absolute;
		top: var(--space-3);
		right: var(--space-2);
		opacity: 0;
		transition: opacity 120ms ease-out;
	}
	.list li:hover .more,
	.list li:focus-within .more,
	.list li.menu-open .more {
		opacity: 1;
	}
	.list li:hover .project,
	.list li:focus-within .project,
	.list li.menu-open .project {
		padding-right: calc(var(--control-sm) + var(--space-3));
	}
	.rename-row {
		padding: var(--space-3) var(--space-2);
	}
	.rename {
		width: min(28rem, 100%);
		font-weight: 600;
	}
	.project {
		display: grid;
		gap: var(--space-1);
		width: 100%;
		padding: var(--space-3) var(--space-2);
		border: 0;
		background: none;
		text-align: left;
		cursor: pointer;
	}
	.project:hover {
		background: var(--wash);
	}
	.name {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--text-bright);
		font-weight: 600;
		min-width: 0;
	}
	.description {
		color: var(--text-secondary);
		font-size: var(--type-sm);
		max-width: 75ch;
	}
	.meta {
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.archived {
		color: var(--text-secondary);
	}
</style>
