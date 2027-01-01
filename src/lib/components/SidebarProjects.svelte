<script lang="ts">
	// The projects listed under Projects in the sidebar, each opening its workspace. While a
	// finished job is dragged, each shows it can take it, and the one under the pointer is ringed.
	// A project's menu (its ⋯ button, shown on hover or focus and always reached by Tab; a right
	// click or Shift+F10 / the menu key) renames it inline, archives it, saves it to a file or
	// deletes it.
	import { tick } from 'svelte';
	import Icon from './Icon.svelte';
	import NameCut from './NameCut.svelte';
	import ProjectMenu from './ProjectMenu.svelte';
	import type { ProjectSummary } from '#lib/bindings/ProjectSummary.js';
	import { messages } from '#lib/i18n/index.js';
	import { focusName, RowRename } from '#lib/jobActions.svelte.js';
	import type { JobDrag } from '#lib/jobDrag.svelte.js';
	import { go } from '#lib/nav.svelte.js';
	import {
		focusAfterProjectRemoval,
		ProjectMenuController,
		renameProject,
		type ProjectMenuOpener
	} from '#lib/projectActions.svelte.js';
	import { app } from '#lib/state.svelte.js';

	let {
		projects,
		drag,
		fallback = () => null
	}: {
		projects: ProjectSummary[];
		drag: JobDrag;
		/** Where focus goes if archiving or deleting removes the last project from the list. */
		fallback?: () => HTMLElement | null;
	} = $props();
	const m = messages();

	const openProject = $derived(app.view.name === 'projects' ? app.view.projectId : undefined);
	let list = $state<HTMLUListElement | null>(null);
	const menu = new ProjectMenuController();
	const rename = new RowRename(
		(id) =>
			list?.querySelector<HTMLButtonElement>(`button[data-project-menu="${CSS.escape(id)}"]`) ??
			null,
		renameProject
	);

	let lastMenuIndex = 0;
	$effect(() => {
		const id = menu.current?.project.project.id;
		if (!id) return;
		const idx = projects.findIndex((p) => p.project.id === id);
		if (idx >= 0) lastMenuIndex = idx;
	});

	async function afterRemoval(openerKind: ProjectMenuOpener) {
		await tick();
		focusAfterProjectRemoval({
			list,
			rowCount: projects.length,
			removedIndex: lastMenuIndex,
			openerKind,
			fallback
		});
	}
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

<ul
	bind:this={list}
	class={['projects-list', { dropping: drag.dragging !== null }]}
	id="project-list"
	aria-label={m.nav.projects}
>
	{#each projects as p, i (p.project.id)}
		<li class={{ 'menu-open': menu.isOpen(p.project.id) }} data-row={i} data-project={p.project.id}>
			{#if rename.editing?.id === p.project.id}
				<input
					class="rename"
					aria-label={m.projects.nameLabel}
					bind:value={rename.editing.name}
					onkeydown={rename.keys}
					onblur={rename.commit}
					{@attach focusName}
				/>
			{:else}
				<button
					class={[
						'project',
						{ current: openProject === p.project.id, drop: drag.dropOn === p.project.id }
					]}
					aria-current={openProject === p.project.id ? 'page' : undefined}
					data-project={p.project.id}
					onclick={() => go({ name: 'projects', projectId: p.project.id })}
					oncontextmenu={(e) => menu.open(e, p)}
					onkeydown={(e) => menu.key(e, p)}
				>
					<NameCut name={p.project.name} /><span class="num">{p.documents}</span>
				</button>
				<button
					class="more btn ghost sm icon"
					data-project-menu={p.project.id}
					aria-label={m.projects.projectMenuLabel(p.project.name)}
					title={m.projects.projectMenuLabel(p.project.name)}
					aria-haspopup="menu"
					aria-expanded={menu.isOpen(p.project.id)}
					onpointerdown={(e) => menu.press(e, p.project.id)}
					onclick={(e) => menu.open(e, p)}
					onkeydown={(e) => menu.key(e, p)}
				>
					<Icon name="more" size={16} />
				</button>
			{/if}
		</li>
	{/each}
</ul>
{#if drag.dragging}<p class="drop-hint">{m.shell.dropOnProject}</p>{/if}

<style>
	/* The projects under Projects, indented under its icon; a long list scrolls on its own. */
	.projects-list {
		padding: 0 0 0 1.625rem;
		display: grid;
		gap: 2px;
		max-height: 13rem;
		overflow: hidden auto;
	}
	.projects-list li {
		position: relative;
		min-width: 0;
	}
	.more {
		position: absolute;
		top: 50%;
		right: 2px;
		transform: translateY(-50%);
		opacity: 0;
		transition: opacity 120ms ease-out;
	}
	.projects-list:not(.dropping) li:hover .more,
	.projects-list:not(.dropping) li:focus-within .more,
	.projects-list:not(.dropping) li.menu-open .more {
		opacity: 1;
	}
	.projects-list:not(.dropping) li:hover .project,
	.projects-list:not(.dropping) li:focus-within .project,
	.projects-list:not(.dropping) li.menu-open .project {
		padding-right: calc(var(--control-sm) + var(--space-1));
	}
	.dropping .more {
		opacity: 0;
		pointer-events: none;
	}
	.rename {
		width: 100%;
		min-height: var(--control-sm);
		font-size: var(--type-sm);
		font-weight: 500;
	}
	.project {
		width: 100%;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2);
		min-height: var(--control-sm);
		padding: 0 0.625rem;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-body);
		font-size: var(--type-sm);
		text-align: left;
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.project .num {
		font-family: var(--font-mono);
		font-size: 0.75rem;
		color: var(--text-muted);
	}
	.project:hover {
		background: var(--wash);
	}
	.project.current {
		background: var(--surface-0);
		box-shadow: var(--shadow-raised);
		color: var(--text-bright);
		font-weight: 500;
	}
	/* While a job is dragged, each project shows it can take it; the one under the pointer is
	   ringed in ink. */
	.dropping .project {
		box-shadow: inset 0 0 0 1px var(--line-strong);
	}
	.dropping .project.drop {
		background: var(--surface-0);
		box-shadow: inset 0 0 0 1.5px var(--ink);
		color: var(--text-bright);
	}
	.drop-hint {
		padding: var(--space-1) 0.625rem 0 2.25rem;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
</style>
