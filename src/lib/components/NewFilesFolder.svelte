<script lang="ts">
	// One of the folders looked in for what is new (#589): the files that came into it, each with
	// its box, and those left out once they are asked for. A folder that cannot be looked in says
	// so, and offers to be chosen: moved or renamed, or, in the Mac App Store's copy, one the
	// researcher must hand over before it may be read.
	import type { SvelteSet } from 'svelte/reactivity';
	import type { NewFile } from '#lib/bindings/NewFile.js';
	import type { NewInFolder } from '#lib/bindings/NewInFolder.js';
	import { formatDate, messages } from '#lib/i18n/index.js';
	import { Paging } from '#lib/paging.svelte.js';
	import MoreRows from './MoreRows.svelte';

	let {
		folder,
		switched,
		busy,
		onstop,
		onchoose
	}: {
		folder: NewInFolder;
		/** The files whose box was clicked: a new one is ticked until then, one left out is not. */
		switched: SvelteSet<string>;
		busy: boolean;
		onstop: () => void;
		onchoose: () => void;
	} = $props();
	const t = messages().newFiles;
	const uid = $props.id();

	/** The files listed one under the other: those that came, and those left out. */
	const lists = $derived(
		[
			{ files: folder.new, fresh: true, all: t.tickAll(folder.name) },
			{ files: folder.left_out, fresh: false, all: t.tickAllLeftOut(folder.name) }
		].filter((l) => l.files.length > 0)
	);
	const pages = { fresh: new Paging(), before: new Paging() };

	const ticked = (file: NewFile, fresh: boolean) => fresh !== switched.has(file.path);

	function tick(file: NewFile, fresh: boolean, on: boolean) {
		if (on === fresh) switched.delete(file.path);
		else switched.add(file.path);
	}
</script>

<section aria-labelledby={uid}>
	<div class="head">
		<h3 id={uid}>{folder.name}</h3>
		<button
			type="button"
			class="btn ghost sm"
			aria-label={t.stopLookingIn(folder.name)}
			disabled={busy}
			onclick={onstop}
		>
			{t.stopLooking}
		</button>
	</div>
	<p class="path hint">{folder.folder}{folder.deep ? ` (${t.withSubFolders})` : ''}</p>
	{#if folder.away}
		<div class="notice">
			<span>{t.away}</span>
			<button type="button" class="btn sm" disabled={busy} onclick={onchoose}>{t.choose}</button>
		</div>
	{:else}
		{#if folder.cut_short}<p class="notice">{t.cutShort}</p>{/if}
		{#if folder.new.length === 0}<p class="muted small">{t.nothing}</p>{/if}
	{/if}
	{#each lists as { files, fresh, all } (fresh)}
		{const on = $derived(files.filter((f) => ticked(f, fresh)).length)}
		{const paging = $derived(fresh ? pages.fresh : pages.before)}
		<table class="data-table">
			<thead>
				<tr>
					<th class="check">
						<input
							type="checkbox"
							checked={on === files.length}
							indeterminate={on > 0 && on < files.length}
							aria-label={all}
							onchange={(e) => {
								for (const f of files) tick(f, fresh, e.currentTarget.checked);
							}}
						/>
					</th>
					<th>{fresh ? t.new(files.length) : t.leftOut(files.length)}</th>
					<th class="date">{t.changed}</th>
				</tr>
			</thead>
			<tbody>
				{#each paging.of(files) as file, i (file.path)}
					<tr data-row={i}>
						<td class="check">
							<input
								type="checkbox"
								checked={ticked(file, fresh)}
								aria-label={t.tick(file.file_name)}
								onchange={(e) => tick(file, fresh, e.currentTarget.checked)}
							/>
						</td>
						<td title={file.path}>
							<span class="mono name">{file.file_name}</span>
							{#if file.within}<span class="path hint">{file.within}</span>{/if}
						</td>
						<td class="date">{file.modified_ms === null ? '' : formatDate(file.modified_ms)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
		<MoreRows {paging} total={files.length} />
	{/each}
</section>

<style>
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
	}
	h3 {
		min-width: 0;
		font-size: var(--type-md);
		overflow-wrap: anywhere;
	}
	.data-table {
		table-layout: fixed;
	}
	.name {
		margin-right: var(--space-2);
		overflow-wrap: anywhere;
	}
	.date {
		width: 9rem;
		color: var(--text-muted);
	}
</style>
