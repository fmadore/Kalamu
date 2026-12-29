<script lang="ts">
	// A job's results exported again from its page, in one of its task's formats into a folder
	// chosen, as `kalamu-cli export` writes them: from what is stored, so nothing is sent.
	import type { ExportFormat } from '#lib/bindings/ExportFormat.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { Action } from '#lib/action.svelte.js';
	import { ask, pickFolder } from '#lib/dialogs.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import { rulesFor } from '#lib/newJob.js';
	import { baseName } from '#lib/paths.js';
	import { app } from '#lib/state.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		task,
		title
	}: {
		jobId: string;
		task: Task;
		/** What is exported, over the choice of a format. */
		title: string;
	} = $props();
	const m = messages();
	const t = m.jobs.exportAgain;
	const id = $props.id();

	const formats = $derived(rulesFor(app.rules, task).formats);
	let format = $state<ExportFormat | null>(null);
	const chosen = $derived(format ?? formats[0] ?? null);
	let written = $state<number | null>(null);
	const action = new Action();

	/** Whether the files already in the folder under the copies' names may be replaced, as a save
	 * dialog asks of one; a few of them named. */
	async function mayReplace(there: string[]): Promise<boolean> {
		const named = there.slice(0, 3).map((path) => m.common.quoted(baseName(path) || path));
		return ask(t.replaceConfirm(listNames(named), there.length, named.length), {
			ok: t.replace,
			cancel: m.common.cancel
		});
	}

	async function exportTo() {
		if (!chosen) return;
		const folder = await pickFolder();
		if (!folder) return;
		written = null;
		await action.run(async () => {
			let copies = await api.exportJobTo(jobId, chosen, folder, false);
			if (copies.there.length > 0) {
				if (!(await mayReplace(copies.there))) return;
				copies = await api.exportJobTo(jobId, chosen, folder, true);
			}
			written = copies.files.length;
		});
	}
</script>

{#if formats.length > 0}
	<section class="export" aria-labelledby="{id}-title">
		<h2 id="{id}-title">{title}</h2>
		<div class="row">
			<label class="field">
				<span>{t.format}</span>
				<select value={chosen} onchange={(e) => (format = e.currentTarget.value as ExportFormat)}>
					{#each formats as f (f)}
						<option value={f}>{m.format[f]}</option>
					{/each}
				</select>
			</label>
			<button class="btn" disabled={action.busy} onclick={exportTo}>{t.button}</button>
		</div>
		{#if written !== null}<p class="muted caption" role="status">{t.written(written)}</p>{/if}
		{#if action.error}<p class="error" role="alert">{action.error}</p>{/if}
	</section>
{/if}

<style>
	.export {
		display: grid;
		gap: var(--space-2);
	}
	.row {
		gap: var(--space-3);
		align-items: end;
	}
</style>
