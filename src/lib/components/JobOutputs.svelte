<script lang="ts">
	// The files a job wrote that are still on disk: each opens in its own program, or shows in
	// its folder. A job writes several for each file it reads, so they are drawn a page at a time
	// (#584). Under them, the formats chosen that some of its models or files have none of, as
	// they do not report where their text sits on the page, with the workflow that does (#607).
	import TermLink from './TermLink.svelte';
	import Icon from './Icon.svelte';
	import MoreRows from './MoreRows.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { Unplaced } from '#lib/bindings/Unplaced.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { go } from '#lib/nav.svelte.js';
	import { Paging } from '#lib/paging.svelte.js';
	import { baseName } from '#lib/paths.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { revealInFolder } from '#lib/tauri.js';
	import { unplacedWords } from '#lib/unplaced.js';

	let {
		job,
		written,
		unplaced,
		onopen
	}: {
		job: Job;
		/** The paths of the files written. */
		written: string[];
		unplaced: Unplaced | null;
		/** Opens one of them; the job page reports a failure. */
		onopen: (path: string) => void;
	} = $props();
	const m = messages();
	const without = $derived(unplaced && unplacedWords(unplaced, job, app.catalog!, m));
	const paging = new Paging();
	const drawn = $derived(paging.of(written));
	let list = $state<HTMLElement | null>(null);

	/** The workflow that keeps positions, on the job's own files when each is a file of its own. */
	function keepPositions() {
		const alone = job.sources.every((s) => !s.derived_from && (s.pages?.length ?? 0) === 0);
		const paths = alone ? job.sources.map((s) => s.path) : undefined;
		go({ name: 'workflows', workflowId: 'new', example: 'ocr_keep_layout', paths });
	}
</script>

<section aria-labelledby="written-head" class="files">
	<h2 id="written-head">{m.jobs.outputs}<TermLink term="provenance" /></h2>
	<ul class="written" bind:this={list}>
		{#each drawn as path, i (path)}
			{const name = $derived(baseName(path))}
			<li data-row={i}>
				<button class="link mono" title={m.jobs.openFile} onclick={() => onopen(path)}>
					<Icon name="file" size={14} />{name}
				</button>
				<button
					class="btn ghost sm icon"
					title={m.jobs.openFolder}
					aria-label="{m.jobs.openFolder}{m.common.colon} {name}"
					onclick={() =>
						revealInFolder(path).catch((e: unknown) =>
							toast(describeError(e, m), { kind: 'error' })
						)}
				>
					<Icon name="folder" size={14} />
				</button>
			</li>
		{/each}
	</ul>
	<MoreRows {paging} total={written.length} table={list} />
	{#if without}
		<div class="without muted">
			<p>
				{without}{#if job.task === 'text_extraction'}&nbsp;{m.jobs.unplacedHint}{/if}
			</p>
			{#if job.task === 'text_extraction'}
				<button class="btn sm" onclick={keepPositions}>
					{m.workflows.examples.ocr_keep_layout.name}
				</button>
			{/if}
		</div>
	{/if}
</section>

<style>
	.files {
		display: grid;
		gap: var(--space-3);
	}
	.written {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-1);
	}
	.written li {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	.without {
		display: grid;
		gap: var(--space-2);
		justify-items: start;
	}
	.without p {
		margin: 0;
	}
	.link {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		border: 0;
		background: none;
		color: var(--text-bright);
		cursor: pointer;
		padding: 0;
	}
	.link:hover {
		text-decoration: underline;
	}
</style>
