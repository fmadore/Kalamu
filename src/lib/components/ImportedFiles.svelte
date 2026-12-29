<script lang="ts">
	// The files of a job made from subtitle files (#674), as `JobFiles` lists a job's: no model read
	// them, so in place of a progress each says what it held and which recording it is paired with,
	// paired or changed here.
	import { onMount } from 'svelte';
	import JobFiles from './JobFiles.svelte';
	import RecordingChoice from './RecordingChoice.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Paging } from '#lib/paging.svelte.js';
	import { clock } from '#lib/pieces.js';
	import { Recordings } from '#lib/recordings.svelte.js';

	let {
		job,
		paging
	}: {
		job: Job;
		/** How many of the files are drawn. */
		paging: Paging;
	} = $props();
	const m = messages();
	const t = m.transcripts;

	// svelte-ignore state_referenced_locally
	const recordings = new Recordings(job.id);
	onMount(() => void recordings.load());

	/** How many subtitles a file holds, and when the first begins and the last ends. */
	function held({ imported }: SourceFile): string {
		if (!imported) return '';
		const { cues, start_ms, end_ms } = imported.captions;
		return t.holds(cues, clock(start_ms), clock(end_ms));
	}
</script>

{#snippet about(source: SourceFile)}
	<p class="muted small">{held(source)}</p>
	{#if recordings.ready}
		<RecordingChoice
			file={source.file_name}
			recording={recordings.of(source.id)}
			none={t.noneHere}
			busy={recordings.action.busy}
			onpair={(path) => void recordings.pair(source.id, path)}
			onunpair={() => recordings.unpair(source.id)}
		/>
	{/if}
{/snippet}

<JobFiles
	jobId={job.id}
	{job}
	sources={job.sources}
	failedCount={0}
	filtering={false}
	onfilter={() => undefined}
	progress={{ held: 0, failed_sources: [], files: [], unwritten: [] }}
	{paging}
	scores={null}
	{about}
/>
{#if recordings.action.error}
	<p class="error" role="alert">{recordings.action.error}</p>
{/if}
