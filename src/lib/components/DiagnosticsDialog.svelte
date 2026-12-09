<script lang="ts">
	// Saves the diagnostics file (#289): what it holds, each file listed as Rust will write it
	// once cut down, what it never holds, then where it goes and where it is once written. Rust
	// decides what goes in and cuts every line; this only shows it. Kalamu sends nothing.
	import { onMount } from 'svelte';
	import type { DiagnosticsEntry } from '#lib/bindings/DiagnosticsEntry.js';
	import { Action } from '#lib/action.svelte.js';
	import { pickDiagnosticsSave } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { forSystem } from '#lib/platform.js';
	import { api, revealInFolder } from '#lib/tauri.js';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';

	let { onclose }: { onclose: () => void } = $props();
	const m = messages();
	const t = m.diagnostics;

	let entries = $state<DiagnosticsEntry[] | null>(null);
	let savedPath = $state<string | null>(null);
	const action = new Action();

	const size = $derived((entries ?? []).reduce((sum, e) => sum + e.bytes, 0));

	/** What a file in the zip is, in the interface's words. A day's log is named by its date,
	 *  the end of its name (`logs/kalamu.log.2026-11-28`). */
	function label(entry: DiagnosticsEntry): string {
		return entry.part === 'log' ? t.parts.log(entry.name.slice(-10)) : t.parts[entry.part];
	}

	/** `kalamu-diagnostics-2026-11-28.zip`, today's date as this computer has it. */
	function fileName(): string {
		const now = new Date();
		const pad = (n: number) => String(n).padStart(2, '0');
		return `kalamu-diagnostics-${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}.zip`;
	}

	onMount(() => {
		void action.run(
			() => api.diagnosticsContents(),
			(found) => (entries = found)
		);
	});

	async function save() {
		const path = await pickDiagnosticsSave(fileName(), t.fileType);
		if (!path) return;
		await action.run(
			() => api.saveDiagnostics(path),
			(written) => {
				entries = written;
				savedPath = path;
			}
		);
	}
</script>

<Dialog labelledby="diagnostics-title" size="medium" onescape={action.busy ? undefined : onclose}>
	<h2 id="diagnostics-title">{t.title}</h2>
	<p class="muted">{t.lede}</p>

	{#if action.error}<p class="chip danger" role="alert">{action.error}</p>{/if}

	{#if savedPath}
		<p class="done" role="status">{t.saved(savedPath)}</p>
		<div class="actions">
			<button class="btn ghost" onclick={() => savedPath && void revealInFolder(savedPath)}>
				<Icon name="folder" size={14} />{forSystem(t.show)}
			</button>
			<button class="btn primary" onclick={onclose}>{t.close}</button>
		</div>
	{:else if !entries}
		{#if !action.error}<p class="muted" role="status">{t.reading}</p>{/if}
		<div class="actions">
			<button class="btn ghost" onclick={onclose}>{t.cancel}</button>
		</div>
	{:else}
		<section aria-labelledby="diagnostics-in">
			<h3 id="diagnostics-in">{t.inFile}</h3>
			<ul class="files">
				{#each entries as entry (entry.name)}
					<li>
						<span>{label(entry)}</span>
						<span class="muted small">
							<span class="path">{entry.name}</span>, {t.bytes(entry.bytes)}
						</span>
					</li>
				{/each}
			</ul>
			<p class="muted">{t.never}</p>
		</section>
		<p class="size num">{t.size(t.bytes(size))}</p>
		{#if action.busy}<p class="muted" role="status">{t.saving}</p>{/if}

		<div class="actions">
			<button class="btn ghost" onclick={onclose} disabled={action.busy}>{t.cancel}</button>
			<button class="btn primary" onclick={save} disabled={action.busy}>
				<Icon name="download" size={14} />{t.saveButton}
			</button>
		</div>
	{/if}
</Dialog>

<style>
	h3 {
		font-size: var(--type-sm);
		margin: var(--space-3) 0 var(--space-1);
	}
	.files {
		display: grid;
		gap: var(--space-1);
		margin: 0 0 var(--space-2);
		padding-left: var(--space-4);
	}
	.files li > span {
		display: block;
	}
	.size {
		margin-top: var(--space-3);
	}
	.done {
		overflow-wrap: anywhere;
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--space-2);
		margin-top: var(--space-4);
	}
</style>
