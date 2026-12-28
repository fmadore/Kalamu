<script lang="ts">
	// What came into the folders a project's documents came from (#589): said in a quiet line
	// above them, and listed in a dialog, whose ticked files join the project while the others are
	// left out. New job then opens on those added, when asked, set up as the project's last job
	// that read such files was.
	import Icon from './Icon.svelte';
	import NewFilesDialog from './NewFilesDialog.svelte';
	import type { Collection } from '#lib/bindings/Collection.js';
	import type { NewFile } from '#lib/bindings/NewFile.js';
	import type { Project } from '#lib/bindings/Project.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { countNewFiles, newIn, type Alike } from '#lib/newFiles.svelte.js';
	import { api } from '#lib/tauri.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		project,
		collection,
		adding,
		open = $bindable(),
		add,
		onerror
	}: {
		project: Project;
		/** The collection shown, which the files added join. */
		collection?: Collection;
		/** Files are being added to the project. */
		adding: boolean;
		/** Whether the dialog is open: the page's *Add* menu opens it too. */
		open: boolean;
		/** Adds files as the page does, says how many could not be read, and returns those added. */
		add: (paths: string[], notRead: (files: number) => string) => Promise<string[]>;
		onerror: (message: string) => void;
	} = $props();
	const m = messages();
	const leaving = new Action({ report: (message) => onerror(message) });

	/** The project's folders into which files came, as last counted. */
	const cameIn = $derived(newIn(project.id));

	/** Adds the files ticked and leaves out those unticked, then opens New job on the ones `then`
	 * can read, set up as it was. */
	async function use(ticked: NewFile[], unticked: NewFile[], then: Alike | null) {
		open = false;
		if (
			unticked.length > 0 &&
			!(await leaving.run(() => api.leaveNewFilesOut(project.id, unticked)))
		) {
			return;
		}
		if (ticked.length === 0) {
			toast(m.newFiles.left(unticked.length));
			void countNewFiles(project.id);
			return;
		}
		const added = await add(
			ticked.map((f) => f.path),
			m.newFiles.unread
		);
		const paths = (then?.files ?? []).map((f) => f.path).filter((path) => added.includes(path));
		if (then && paths.length > 0) {
			const from = { id: project.id, name: project.name, collectionId: collection?.id };
			go({ name: 'new', task: then.task, paths, project: from, like: then.job });
		}
	}

	function close() {
		open = false;
		// A folder may be looked in, or no more, since: this also stops a look under way.
		void countNewFiles(project.id);
	}
</script>

{#if cameIn.length > 0}
	<p class="notice slim quiet">
		<span>{m.newFiles.notice(cameIn)}</span>
		<button type="button" class="btn sm" disabled={adding} onclick={() => (open = true)}>
			<Icon name="add-file" size={14} />{m.newFiles.open}
		</button>
	</p>
{/if}

{#if open}
	<NewFilesDialog
		projectId={project.id}
		collection={collection?.name}
		onadd={(ticked, unticked, then) => void use(ticked, unticked, then)}
		onclose={close}
	/>
{/if}
