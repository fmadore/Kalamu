<script lang="ts">
	// An analysis whose fields quote the text, written for qualitative analysis software (#285):
	// a REFI-QDA project (`.qdpx`) that NVivo, MAXQDA and ATLAS.ti import, with each document's
	// text and each quotation as a coded passage. One button per set-up that quotes. Nothing is
	// sent: the file is made from what Kalamu holds.
	import Icon from './Icon.svelte';
	import QdaLeftOut from './QdaLeftOut.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { QdaExported } from '#lib/bindings/QdaExported.js';
	import { Action } from '#lib/action.svelte.js';
	import { askForFolders, pickQdaSave } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { quotingSetups } from '#lib/qda.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let { job }: { job: Job } = $props();
	const m = messages();
	const setups = $derived(quotingSetups(job));
	const action = new Action({ report: (message) => toast(message, { kind: 'error' }) });
	let exported = $state<QdaExported | null>(null);

	async function exportFor(setupId: string, label: string) {
		const path = await pickQdaSave(setups.length > 1 ? `${job.name} (${label})` : job.name);
		if (!path) return;
		exported = null;
		await action.run(async () => {
			// In the Mac App Store's build, the folder is asked for.
			if (!(await askForFolders([path]))) return;
			exported = await api.exportQda(job.id, setupId, path);
			if (exported.written) toast(m.qda.exported);
		}, null);
	}
</script>

{#if setups.length > 0}
	<section aria-labelledby="qda-head" class="qda">
		<h2 id="qda-head">{m.qda.title}</h2>
		<p class="muted small">{m.qda.lede}</p>
		<div class="row">
			{#each setups as setup (setup.id)}
				<button
					class="btn sm"
					disabled={action.busy}
					onclick={() => exportFor(setup.id, setup.label)}
				>
					<Icon name="download" size={14} />{setups.length > 1
						? m.qda.exportOf(setup.label)
						: m.qda.export}
				</button>
			{/each}
		</div>
		<QdaLeftOut {exported} />
	</section>
{/if}

<style>
	.qda {
		display: grid;
		gap: var(--space-2);
	}
	.qda > * {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
</style>
