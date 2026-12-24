<script lang="ts">
	// Analytic memos and fieldwork notes attached to a document, theme or quotation: kept locally
	// in SQLite, never altered by models, exported to Markdown when asked.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import type { Memo } from '#lib/bindings/Memo.js';
	import type { MemoTarget } from '#lib/bindings/MemoTarget.js';
	import { Action } from '#lib/action.svelte.js';
	import { ask, askForFolders, pickMarkdownSave } from '#lib/dialogs.js';
	import { formatDateTime, messages } from '#lib/i18n/index.js';
	import { guardDraft, leaveThen } from '#lib/nav.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { citedApi } from '#lib/tauriCited.js';

	let {
		projectId,
		projectName = '',
		target,
		refresh = 0,
		compact = false,
		showExport = false
	}: {
		projectId: string;
		projectName?: string;
		target: MemoTarget;
		refresh?: number;
		compact?: boolean;
		showExport?: boolean;
	} = $props();

	const m = messages();
	const action = new Action();
	let memos = $state<Memo[]>([]);
	let editing = $state<{ id: string | null; title: string; body: string } | null>(null);

	async function load() {
		memos = await citedApi.listMemos(projectId, target);
	}

	// A refreshed list for the same target must not discard an unfinished note.
	const destination = $derived(JSON.stringify([projectId, target]));
	$effect(() => {
		void destination;
		editing = null;
	});

	$effect(() => {
		void refresh;
		const pId = projectId;
		const currentTarget = target;
		void JSON.stringify(currentTarget);
		let stale = false;
		void action.run(async () => {
			const list = await citedApi.listMemos(pId, currentTarget);
			if (!stale) memos = list;
		}, null);
		return () => {
			stale = true;
		};
	});

	/** What the note being written was opened with, to tell whether it changed. */
	let opened = { title: '', body: '' };
	const unsaved = $derived(
		!!editing && (editing.title !== opened.title || editing.body !== opened.body)
	);
	onMount(() => guardDraft({ dirty: () => unsaved, discard: () => (editing = null) }));

	function startNew() {
		opened = { title: '', body: '' };
		editing = { id: null, ...opened };
	}

	function startEdit(memo: Memo) {
		leaveThen(() => {
			opened = { title: memo.title, body: memo.body };
			editing = { id: memo.id, ...opened };
		});
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!editing) return;
		const draft = editing;
		if (!draft.title.trim() && !draft.body.trim()) return;
		await action.run(async () => {
			await citedApi.saveMemo(
				projectId,
				target,
				draft.title.trim() || m.memos.newMemo,
				draft.body.trim(),
				draft.id
			);
			editing = null;
			await load();
			toast(m.memos.saved);
		}, null);
	}

	async function remove(memo: Memo) {
		if (!(await ask(m.memos.deleteConfirm(memo.title)))) return;
		await action.run(async () => {
			await citedApi.deleteMemo(projectId, memo.id);
			if (editing?.id === memo.id) editing = null;
			await load();
			toast(m.memos.deleted);
		}, null);
	}

	async function exportMarkdown() {
		const path = await pickMarkdownSave(m.memos.exportFileName(projectName || 'kalamu'));
		if (!path) return;
		await action.run(async () => {
			if (!(await askForFolders([path]))) return;
			await citedApi.exportMemosMarkdown(projectId, path);
			toast(m.memos.exported);
		}, null);
	}
</script>

<section class={['card block', { compact }]} aria-label={m.memos.title}>
	<div class="head">
		<h2>{m.memos.title}</h2>
		<div class="tools">
			{#if showExport && memos.length > 0}
				<button class="btn ghost sm" disabled={action.busy} onclick={exportMarkdown}>
					<Icon name="download" size={14} />{m.memos.exportAll}
				</button>
			{/if}
			{#if !editing}
				<button class="btn sm" disabled={action.busy} onclick={startNew}>
					<Icon name="plus" size={14} />{m.memos.newMemo}
				</button>
			{/if}
		</div>
	</div>

	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}

	{#if editing}
		<form class="form" onsubmit={save}>
			<label class="field">
				<span>{m.memos.titleLabel}</span>
				<input
					type="text"
					dir="auto"
					bind:value={editing.title}
					placeholder={m.memos.titlePlaceholder}
				/>
			</label>
			<label class="field">
				<span>{m.memos.bodyLabel}</span>
				<textarea
					class="own-direction"
					rows={compact ? 3 : 4}
					bind:value={editing.body}
					placeholder={m.memos.bodyPlaceholder}></textarea>
			</label>
			<div class="row">
				<button type="button" class="btn sm" onclick={() => (editing = null)}>
					{m.memos.cancel}
				</button>
				<button
					type="submit"
					class="btn sm primary"
					disabled={action.busy || (!editing.title.trim() && !editing.body.trim())}
				>
					{m.memos.save}
				</button>
			</div>
		</form>
	{/if}

	{#if memos.length === 0 && !editing}
		<p class="muted small">{m.memos.empty}</p>
	{:else if memos.length > 0}
		<ul class="list">
			{#each memos as memo (memo.id)}
				<li class="memo">
					<div class="memo-head">
						<strong dir="auto">{memo.title}</strong>
						<span class="muted small num">{formatDateTime(memo.updated_at)}</span>
					</div>
					{#if memo.body}
						<p class="body own-direction" dir="auto">{memo.body}</p>
					{/if}
					<div class="memo-actions">
						<button class="btn ghost sm" disabled={action.busy} onclick={() => startEdit(memo)}>
							<Icon name="edit" size={12} />{m.memos.edit}
						</button>
						<button class="btn ghost sm" disabled={action.busy} onclick={() => remove(memo)}>
							<Icon name="close" size={12} />{m.memos.delete}
						</button>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.block {
		display: grid;
		gap: var(--space-3);
	}
	.compact {
		padding: var(--space-3);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2);
	}
	h2 {
		margin: 0;
		font-size: var(--type-md);
	}
	.compact h2 {
		font-size: var(--type-sm);
	}
	.tools,
	.row,
	.memo-actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		align-items: center;
	}
	.form {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-2);
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
	}
	.memo {
		display: grid;
		gap: var(--space-1);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-1);
	}
	.memo-head {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: var(--space-2);
	}
	.body {
		margin: 0;
		white-space: pre-wrap;
		font-size: var(--type-sm);
		color: var(--text-body);
	}
	.memo-actions {
		justify-content: flex-end;
	}
</style>
