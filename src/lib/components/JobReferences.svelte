<script lang="ts">
	// The works a job's documents cite (#664), on its page: how many were read, corrected, left
	// out and still to check, and in how many pages none could be; the way to those to check; and
	// all of them written as one file for a reference manager, with the table beside it that says
	// where each was read. What the format could not hold is counted under it. The counts are the
	// engine's, read again as the job's files are written; nothing is sent.
	import { onMount } from 'svelte';
	import Icon from './Icon.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { JobReferences } from '#lib/bindings/JobReferences.js';
	import type { ReferenceLosses } from '#lib/bindings/ReferenceLosses.js';
	import type { ReferencesWritten } from '#lib/bindings/ReferencesWritten.js';
	import { Action } from '#lib/action.svelte.js';
	import { coalesced } from '#lib/coalesced.js';
	import {
		askForFolders,
		pickReferencesSave,
		tableExported,
		type ReferencesFormat
	} from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { openToCheck } from '#lib/referencesReview.svelte.js';
	import { referencesApi } from '#lib/tauriReferences.js';

	let {
		job,
		finished,
		written: files
	}: {
		job: Job;
		/** The pieces read, and the files written, so far: the counts are read again at each. */
		finished: number;
		written: number;
	} = $props();
	const m = messages();
	const b = m.bibliography;
	const FORMATS: ReferencesFormat[] = ['bibtex', 'ris', 'csl_json', 'xlsx'];

	/** The set-up whose references are counted and written, in a comparison. */
	let chosen = $state<string | null>(null);
	const setup = $derived(job.setups.find((s) => s.id === chosen) ?? job.setups[0]);
	let read = $state.raw<JobReferences | null>(null);
	let format = $state<ReferencesFormat>('bibtex');
	let written = $state<{ format: ReferencesFormat; done: ReferencesWritten } | null>(null);
	const action = new Action();

	const counting = coalesced(async () => {
		const setupId = setup.id;
		try {
			const counted = await referencesApi.referenceCounts(job.id, setupId);
			if (setupId === setup.id) read = counted;
		} catch (e) {
			action.fail(e);
		}
	});
	$effect(() => {
		void [setup.id, finished, files];
		counting.ask();
	});
	onMount(() => () => counting.end());

	const total = $derived(read?.total);
	const documents = $derived(read?.documents.filter((d) => d.counts.found > 0).length ?? 0);
	const toCheck = $derived(read?.documents.find((d) => d.counts.to_check > 0));

	/** What a file could not hold, one line for each kind of loss there was. */
	function lossesOf(lost: ReferenceLosses): string[] {
		const words = b.job.losses;
		const each: [number, (n: number) => string][] = [
			[lost.unclassified, words.unclassified],
			[lost.unknown_authors, words.unknownAuthors],
			[lost.untitled, words.untitled],
			[lost.year_letters, words.yearLetters],
			[lost.access_dates, words.accessDates],
			[lost.names_with_comma, words.namesWithComma],
			[lost.own_columns, words.ownColumns]
		];
		return each.filter(([n]) => n > 0).map(([n, say]) => say(n));
	}

	async function check() {
		const next = toCheck;
		if (!next) return;
		await action.run(() =>
			openToCheck({ jobId: job.id, setupId: setup.id, sourceId: next.source_id })
		);
	}

	async function exportAll() {
		const [setupId, as] = [setup.id, format];
		const name = b.job.fileName(job.setups.length > 1 ? `${job.name} (${setup.label})` : job.name);
		const path = await pickReferencesSave(name, as);
		if (!path) return;
		written = null;
		await action.run(async () => {
			// In the Mac App Store's build, the folder is asked for: the table goes beside the file.
			if (!(await askForFolders([path]))) return;
			const done = await referencesApi.exportReferences(job.id, setupId, as, path);
			written = { format: as, done };
		});
	}
</script>

{#if total}
	<section class="references" aria-labelledby="references-head">
		<h2 id="references-head">{b.job.title}</h2>
		{#if job.setups.length > 1}
			<label class="by">
				<span>{b.readBy}</span>
				<select
					value={setup.id}
					onchange={(e) => {
						chosen = e.currentTarget.value;
						written = null;
					}}
				>
					{#each job.setups as s (s.id)}
						<option value={s.id}>{s.label}</option>
					{/each}
				</select>
			</label>
		{/if}

		<ul class="counts">
			<li>{total.found > 0 ? b.job.counted(total.found, documents) : b.job.none}</li>
			{#if total.corrected > 0}<li>{b.job.corrected(total.corrected)}</li>{/if}
			{#if total.left_out > 0}<li>{b.job.leftOut(total.left_out)}</li>{/if}
			{#if total.pages_without > 0}<li>{b.job.pagesWithout(total.pages_without)}</li>{/if}
			{#if total.pages_not_read > 0}
				<li class="warn">{b.job.pagesNotRead(total.pages_not_read)}</li>
			{/if}
			{#if total.to_check > 0}
				<li class="warn">
					{b.job.toCheck(total.to_check)}
					<button class="btn sm" disabled={action.busy} onclick={check}>
						{b.job.check}<Icon name="chevron" size={14} />
					</button>
				</li>
			{/if}
		</ul>

		{#if total.found > 0}
			<div class="export">
				<label class="field">
					<span>{b.job.format}</span>
					<select bind:value={format}>
						{#each FORMATS as f (f)}
							<option value={f}>{b.job.formats[f]}</option>
						{/each}
					</select>
				</label>
				<button class="btn" disabled={action.busy} onclick={exportAll}>
					<Icon name="download" size={14} />{b.job.exportAll}
				</button>
			</div>
			<p class="muted caption">{b.job.exportHint}</p>
			{#if written}
				{const { counts, lost, renamed } = $derived(written.done)}
				{const losses = $derived(lossesOf(lost))}
				<div class="written" role="status">
					<p>{tableExported(b.job.written(counts.included), renamed)}</p>
					{#if losses.length > 0}
						<p>{b.job.lost}</p>
						<ul>
							{#each losses as loss (loss)}<li>{loss}</li>{/each}
						</ul>
					{/if}
				</div>
			{/if}
		{/if}
		{#if action.error}<p class="chip danger">{action.error}</p>{/if}
	</section>
{/if}

<style>
	.references {
		display: grid;
		gap: var(--space-3);
		justify-items: start;
	}
	.references p,
	.written ul {
		margin: 0;
	}
	.by {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-sm);
	}
	/* What became of them, one after the other; what is left to do comes last, in amber. */
	.counts {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-4);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--type-sm);
	}
	.counts li {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.warn {
		color: var(--warn-text);
	}
	.export {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: var(--space-3);
	}
	.written {
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	.written ul {
		padding-inline-start: var(--space-5);
	}
</style>
