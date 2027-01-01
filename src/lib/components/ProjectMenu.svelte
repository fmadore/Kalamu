<script lang="ts">
	// What can be done to a project from the sidebar or the Projects home page, opened by its ⋯
	// button, a right click or Shift+F10 / the menu key: rename it inline, archive or restore it,
	// save it to a project file, or delete it. At the pointer or under the opener, kept inside the
	// window; closed by Escape, a click elsewhere or a choice, the focus going back to where it
	// was. The save dialog outlives the menu: the list hears the menu closed once the dialog is.
	import ContextMenu from './ContextMenu.svelte';
	import Icon from './Icon.svelte';
	import SaveProjectDialog from './SaveProjectDialog.svelte';
	import type { ProjectSummary } from '#lib/bindings/ProjectSummary.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { archiveProject, deleteProject } from '#lib/projectActions.svelte.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		project,
		x,
		y,
		opener = null,
		onrename,
		onremoved,
		onclose
	}: {
		project: ProjectSummary;
		/** Where it opens, in the window. */
		x: number;
		y: number;
		/** What opened the menu, focused before opening a dialog so closing it returns there. */
		opener?: HTMLElement | null;
		onrename: () => void;
		/** Called once archiving or deleting changed the list, so the list can place focus. */
		onremoved?: () => void;
		onclose: () => void;
	} = $props();
	const m = messages();
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });

	let menu = $state<ContextMenu | null>(null);
	/** Save to a file… is open and outlives the menu. */
	let saving = $state(false);
	const item = $derived(project.project);
	const label = $derived(m.projects.projectMenuLabel(item.name));

	function close() {
		menu?.close();
	}

	function closed() {
		if (!saving) onclose();
	}

	function saveFile() {
		saving = true;
		close();
		// Put focus back on the opener before the dialog mounts so closing it returns there
		// instead of to the unmounted menu item.
		opener?.focus({ preventScroll: true });
	}

	async function toggleArchive() {
		close();
		const done = await action.run(() => archiveProject(item.id, !item.archived));
		if (done) onremoved?.();
	}

	async function remove() {
		close();
		const done = await action.run(() => deleteProject(item.id));
		if (done) onremoved?.();
	}
</script>

{#if !saving}
	<ContextMenu
		bind:this={menu}
		{x}
		{y}
		{label}
		width="min(21rem, calc(100vw - 16px))"
		onclose={closed}
	>
		<div class="menu-target" aria-hidden="true">{label}</div>
		<button
			type="button"
			role="menuitem"
			class="menu-item"
			onclick={() => {
				close();
				onrename();
			}}
		>
			<Icon name="edit" size={14} /><span>{m.projects.rename}</span>
		</button>
		<button type="button" role="menuitem" class="menu-item" onclick={toggleArchive}>
			<Icon name={item.archived ? 'restore' : 'archive'} size={14} />
			<span>{item.archived ? m.projects.restore : m.projects.archive}</span>
		</button>
		<button type="button" role="menuitem" class="menu-item" onclick={saveFile}>
			<Icon name="download" size={14} /><span>{m.projectFile.save}</span>
		</button>
		<div class="menu-line" role="separator"></div>
		<button type="button" role="menuitem" class="menu-item danger no-icon" onclick={remove}>
			<span>{m.projects.delete}</span>
		</button>
	</ContextMenu>
{/if}

{#if saving}
	<SaveProjectDialog
		projectId={item.id}
		onclose={() => {
			saving = false;
			onclose();
		}}
	/>
{/if}
