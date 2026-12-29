<script lang="ts">
	// The files a comparison table writes: the documents and the columns shown, a row each; the
	// passages behind them, joined to the first by document; or the documents in the columns of a
	// saved export profile. As the command line writes them.
	import { onMount } from 'svelte';
	import ProjectActionMenu from './ProjectActionMenu.svelte';
	import type { ExportProfile } from '#lib/bindings/ExportProfile.js';
	import type { Action } from '#lib/action.svelte.js';
	import type { Comparing } from '#lib/comparing.svelte.js';
	import { askForFolders, pickJsonSave, pickTableSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { quotesText, type Compared } from '#lib/matrix.js';
	import { api } from '#lib/tauri.js';
	import { matrixApi } from '#lib/tauriMatrix.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		c,
		projectName,
		compared,
		action
	}: { c: Comparing; projectName: string; compared: Compared[]; action: Action } = $props();
	const m = messages();
	const t = m.matrix;

	let profiles = $state.raw<ExportProfile[]>([]);
	onMount(() => {
		api
			.listExportProfiles()
			.then((found) => (profiles = found))
			.catch(() => undefined);
	});
	/** Whether the columns shown quote their text: there are passages to write. */
	const quotes = $derived(quotesText(compared));

	async function write(
		pick: () => Promise<string | null>,
		to: (path: string, language: string) => Promise<string[]>,
		said: string
	) {
		const path = await pick();
		if (!path) return;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			toast(tableExported(said, await to(path, m.locale.tag)));
		}, null);
	}

	const table = () =>
		write(
			() => pickTableSave(t.tableName(projectName)),
			(path, language) => matrixApi.exportAnswerMatrix(c.ask, null, path, language),
			t.exportedTable
		);
	const passages = () =>
		write(
			() => pickTableSave(t.passagesName(projectName)),
			(path, language) => matrixApi.exportMatrixEvidence(c.ask, path, language),
			t.exportedPassages
		);
	const withProfile = (profile: ExportProfile) =>
		write(
			() => pickJsonSave(t.profileName(projectName, profile.name)),
			(path, language) => matrixApi.exportAnswerMatrix(c.ask, profile.id, path, language),
			t.exportedTable
		);

	const items = $derived([
		{
			id: 'table',
			label: t.exportTable,
			title: t.exportTableHint,
			disabled: action.busy,
			run: () => void table()
		},
		{
			id: 'passages',
			label: t.exportPassages,
			title: quotes ? t.exportPassagesHint : t.noPassages,
			disabled: action.busy || !quotes,
			run: () => void passages()
		},
		...profiles.map((profile, i) => ({
			id: `profile-${profile.id}`,
			label: t.exportProfile(profile.name),
			title: t.exportProfileHint,
			disabled: action.busy,
			separated: i === 0,
			run: () => void withProfile(profile)
		}))
	]);
</script>

<div class="actions">
	<ProjectActionMenu label={t.exportMenu} menuLabel={t.exportMenuLabel} {items} />
</div>
