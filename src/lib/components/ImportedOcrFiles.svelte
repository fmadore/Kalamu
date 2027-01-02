<script lang="ts">
	// The files of a job imported from PAGE XML or ALTO XML (#699), listed as `JobFiles` lists a
	// job's: each shows page/region/line counts and the scan or PDF paired with it (which can be
	// paired, replaced, or removed directly here).
	import { onMount } from 'svelte';
	import JobFiles from './JobFiles.svelte';
	import ScanChoice from './ScanChoice.svelte';
	import type { Job } from '#lib/bindings/Job.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Paging } from '#lib/paging.svelte.js';
	import { Scans } from '#lib/scans.svelte.js';

	let {
		job,
		paging
	}: {
		job: Job;
		paging: Paging;
	} = $props();
	const m = messages();
	const t = m.ocrXml;

	// svelte-ignore state_referenced_locally
	const scans = new Scans(job.id);
	onMount(() => void scans.load());

	function held({ imported_ocr }: SourceFile): string {
		if (!imported_ocr) return '';
		const pages = imported_ocr.pages.length;
		const regions = imported_ocr.pages.reduce((sum, p) => sum + p.regions, 0);
		const lines = imported_ocr.pages.reduce((sum, p) => sum + p.lines, 0);
		return t.holds(pages, regions, lines);
	}
</script>

{#snippet about(source: SourceFile)}
	<p class="muted small">{held(source)}</p>
	{#if scans.ready}
		<ScanChoice
			file={source.file_name}
			scan={scans.of(source.id)}
			none={t.noneHere}
			busy={scans.action.busy}
			onpair={(paths) => void scans.pair(source.id, paths)}
			onunpair={() => scans.unpair(source.id)}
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
{#if scans.action.error}
	<p class="error" role="alert">{scans.action.error}</p>
{/if}
