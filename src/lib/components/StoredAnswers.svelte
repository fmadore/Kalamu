<script lang="ts">
	// Settings › Storage: the answers kept in the job database, and Clear unused results, which
	// removes those no job, comparison or correction uses and compacts the database.
	import { Action } from '#lib/action.svelte.js';
	import type { UnusedResults } from '#lib/bindings/UnusedResults.js';
	import { ask } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let { oncleared }: { oncleared?: () => void } = $props();

	const m = messages();

	// The engine holds the database while it compacts it, so clearing waits until no job runs.
	const jobsRunning = $derived(app.jobs.some((j) => j.status === 'running'));
	/** Clearing unused results, busy meanwhile, what went wrong said in an error toast. */
	const clear = new Action({ report: (message) => toast(message, { kind: 'error' }) });
	/** What the last clearing removed, kept beside the button: compacting the database can take
	 * long enough for a toast to come and go unseen. */
	let cleared = $state<string | null>(null);

	/** Counts what would be removed first: nothing is said without asking, anything is named
	 *  with its size in the question. */
	async function clearUnused() {
		const format = (n: number) => new Intl.NumberFormat(m.locale.tag).format(n);
		const counted: { found?: UnusedResults } = {};
		const read = await clear.run(
			() => api.unusedResults(),
			(found) => (counted.found = found)
		);
		const found = counted.found;
		if (!read || !found) return;
		if (found.results === 0) {
			toast(m.settings.clearUnusedNothing);
			return;
		}
		const agreed = await ask(
			m.settings.clearUnusedAsk(found.results, format(found.results), found.bytes),
			{ ok: m.settings.clearUnusedOk, cancel: m.common.cancel }
		);
		if (!agreed) return;
		await clear.run(
			() => api.clearUnusedResults(),
			({ results, bytes }) => {
				cleared = m.settings.clearUnusedDone(results, format(results), m.settings.size(bytes));
				toast(cleared);
				oncleared?.();
			}
		);
	}
</script>

<section class="card block" aria-labelledby="storage-settings">
	<h2 id="storage-settings">{m.settings.storageTitle}</h2>
	<p class="muted small">{m.settings.storageHint}</p>
	<div class="row">
		<button class="btn sm" disabled={jobsRunning || clear.busy} onclick={clearUnused}>
			{m.settings.clearUnused}
		</button>
		{#if jobsRunning}<span class="muted small">{m.settings.clearUnusedBusy}</span>
		{:else if cleared}<span class="muted small" role="status">{cleared}</span>{/if}
	</div>
</section>

<style>
	/* The same rhythm as the other sections of the tab (`SettingsView.svelte`). */
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.small {
		font-size: var(--type-sm);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	/* A long button label wraps in a narrow window. */
	.row .btn {
		white-space: normal;
		text-align: left;
	}
</style>
