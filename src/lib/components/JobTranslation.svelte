<script lang="ts">
	// How a job's translations stand beside their originals (#679), on its page: how many passages
	// are to be read again and on how many pages, with the way to the first; how many the
	// researcher found right, and the pages that could not be compared; and the report on every
	// page, saved where they choose. The counts are the engine's, read again as pages are
	// translated and files written; nothing is sent.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { TranslationChecks } from '#lib/bindings/TranslationChecks.js';
	import { Action } from '#lib/action.svelte.js';
	import { coalesced } from '#lib/coalesced.js';
	import { askForFolders, pickJsonSave, tableExported } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { translationApi } from '#lib/tauriTranslation.js';

	let {
		job,
		finished,
		written
	}: {
		job: Job;
		/** The pieces translated, and the files written, so far: the counts are read again at each. */
		finished: number;
		written: number;
	} = $props();
	const m = messages();
	const t = m.translation.job;

	let read = $state.raw<TranslationChecks | null>(null);
	let saved = $state<string | null>(null);
	const action = new Action();

	const counting = coalesced(async () => {
		try {
			read = await translationApi.checks(job.id);
		} catch (e) {
			action.fail(e);
		}
	});
	$effect(() => {
		void [job.id, finished, written];
		counting.ask();
	});
	onMount(() => () => counting.end());

	const counts = $derived(read?.counts);
	const compared = $derived(counts ? counts.pages - counts.not_compared : 0);

	function look() {
		const next = read?.next;
		if (!next) return;
		const { source_id: sourceId, setup_id: setupId, index } = next;
		go({ name: 'review', jobId: job.id, sourceId, setupId, index });
	}

	async function save() {
		const path = await pickJsonSave(t.fileName(job.name));
		if (!path) return;
		saved = null;
		await action.run(async () => {
			// In the Mac App Store's build, the folder is asked for: the tables go beside the file.
			if (!(await askForFolders([path]))) return;
			saved = tableExported(t.saved, await translationApi.exportReport(job.id, path));
		});
	}
</script>

{#if counts && counts.pages > 0}
	<section aria-labelledby="translation-head">
		<h2 id="translation-head">{t.title}</h2>
		<ul>
			{#if counts.to_look_at > 0}
				<li class="warn">
					{t.toLookAt(counts.to_look_at, counts.pages_to_look_at)}
					<button class="btn sm" onclick={look}>{t.look}<Icon name="chevron" size={14} /></button>
				</li>
			{:else if compared > 0}
				<li>{t.none(compared)}</li>
			{/if}
			{#if counts.found_right > 0}<li>{t.foundRight(counts.found_right)}</li>{/if}
			{#if counts.not_compared > 0}
				<li class="warn">{t.notCompared(counts.not_compared)}</li>
			{/if}
		</ul>
		<p class="muted caption">{t.hint}</p>
		<button class="btn" disabled={action.busy} onclick={save}>
			<Icon name="download" size={14} />{t.save}
		</button>
		{#if saved}<p class="saved" role="status">{saved}</p>{/if}
		{#if action.error}<p class="chip danger">{action.error}</p>{/if}
	</section>
{/if}

<style>
	section {
		display: grid;
		gap: var(--space-3);
		justify-items: start;
	}
	p {
		margin: 0;
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-4);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--type-sm);
	}
	li {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.warn {
		color: var(--warn-text);
	}
	.saved {
		font-size: var(--type-sm);
	}
</style>
