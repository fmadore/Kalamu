<script lang="ts">
	// A project's missing original files found again (#213): a folder chosen, looked through by
	// the shell for files with the same content (never by name alone), with a Stop; then what was
	// found, the files of the same name but other content that are not used, and what is still
	// missing. Only once confirmed are the documents pointed at the files found.
	import { onMount } from 'svelte';
	import type { OriginalsSearch } from '#lib/bindings/OriginalsSearch.js';
	import { Action } from '#lib/action.svelte.js';
	import { pickFolder } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { toast } from '#lib/state.svelte.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';
	import Dialog from './Dialog.svelte';

	let {
		projectId,
		onclose,
		onchange
	}: { projectId: string; onclose: () => void; onchange: () => void } = $props();
	const t = messages().originals;

	let looked = $state(0);
	let search = $state<OriginalsSearch | null>(null);
	const finding = new Action();
	const using = new Action();
	const busy = $derived(finding.busy || using.busy);

	async function choose() {
		const folder = await pickFolder();
		if (!folder) return;
		looked = 0;
		search = null;
		await finding.run(
			() => api.findOriginals(projectId, folder),
			(found) => (search = found)
		);
	}

	async function use() {
		const found = search?.found ?? [];
		if (found.length === 0) return;
		await using.run(
			() => api.relinkOriginals(projectId, found),
			(n) => {
				toast(t.used(n));
				onchange();
				onclose();
			}
		);
	}

	onMount(() =>
		listenWhileMounted(() =>
			on.originalsProgress((p) => {
				if (finding.busy) looked = p.looked_at;
			})
		)
	);
</script>

<Dialog labelledby="find-originals-title" size="medium" onescape={busy ? undefined : onclose}>
	<h2 id="find-originals-title">{t.title}</h2>
	<p class="muted">{t.lede}</p>

	{#if finding.error}<p class="chip danger" role="alert">{finding.error}</p>{/if}
	{#if using.error}<p class="chip danger" role="alert">{using.error}</p>{/if}

	{#if finding.busy}
		<div class="looking" role="status">
			<span>{t.looking(looked)}</span>
			<button class="btn sm" onclick={() => void api.stopFindingOriginals()}>{t.stop}</button>
		</div>
	{:else if search}
		<div class="report" role="status">
			<p class="muted path">{t.looked(search.folder, search.looked_at)}</p>
			{#if search.stopped}<p>{t.stopped}</p>{/if}
			{#if search.cut_short}<p>{t.cutShort}</p>{/if}
			{#if search.found.length > 0}
				<h3>{t.found(search.found.length)}</h3>
				<ul>
					{#each search.found as f (f.path)}
						<li class="path">{t.foundAt(f.documents.join(', '), f.found)}</li>
					{/each}
				</ul>
			{:else}
				<p>{t.none}</p>
			{/if}
			{#if search.different.length > 0}
				<h3>{t.different}</h3>
				<p class="muted">{t.differentHint}</p>
				<ul>
					{#each search.different as d (d.found)}
						<li class="path">{t.foundAt(d.documents.join(', '), d.found)}</li>
					{/each}
				</ul>
			{/if}
			{#if search.missing.length > 0}
				<h3>{t.missing(search.missing.length)}</h3>
				<ul>
					{#each search.missing as m (m.path)}
						<li class="path">{t.foundAt(m.documents.join(', '), m.file_name)}</li>
					{/each}
				</ul>
			{/if}
		</div>
	{/if}

	<div class="actions">
		<button class="btn ghost" onclick={onclose} disabled={busy}>{t.close}</button>
		<button
			class="btn"
			class:primary={!search || search.found.length === 0}
			onclick={choose}
			disabled={busy}
		>
			{search ? t.another : t.choose}
		</button>
		{#if search && search.found.length > 0}
			<button class="btn primary" onclick={use} disabled={busy}>
				{t.use(search.found.length)}
			</button>
		{/if}
	</div>
</Dialog>

<style>
	.looking {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		margin-top: var(--space-3);
	}
	.report {
		display: grid;
		gap: var(--space-2);
		margin-top: var(--space-3);
	}
	.report h3 {
		font-size: var(--type-base);
		margin-top: var(--space-2);
	}
	.report ul {
		margin: 0;
		padding-left: var(--space-4);
	}
	.path {
		font-size: var(--type-sm);
		overflow-wrap: anywhere;
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--space-2);
		margin-top: var(--space-4);
	}
</style>
