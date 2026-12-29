<script lang="ts">
	// What an imported transcript is checked against, beside its text (#674): the recording it is
	// paired with, played over its lines as a model's transcript is; with none, its lines alone,
	// each of which finds its words in the text. Above them the recording, paired or changed here
	// as on the job's page.
	import { onMount, untrack } from 'svelte';
	import AudioPane from './AudioPane.svelte';
	import RecordingChoice from './RecordingChoice.svelte';
	import TranscriptLines from './TranscriptLines.svelte';
	import type { Segment } from '#lib/bindings/Segment.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import type { Heard } from '#lib/heard.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { lineAt } from '#lib/pieces.js';
	import { Recordings } from '#lib/recordings.svelte.js';

	let {
		jobId,
		setupId,
		source,
		index,
		segments,
		seek = null,
		onheard
	}: {
		jobId: string;
		/** The set-up whose lines are shown; none while they are being read. */
		setupId: string | undefined;
		source: SourceFile;
		index: number;
		segments: Segment[];
		/** Go to this time into the transcript; a new `id` goes there again. */
		seek?: { ms: number; id: number } | null;
		/** Told the line the recording is at, or the one chosen where none plays. */
		onheard: (heard: Heard) => void;
	} = $props();
	const m = messages();

	// svelte-ignore state_referenced_locally
	const recordings = new Recordings(jobId);
	const recording = $derived(recordings.of(source.id));
	/** The line chosen where there is no recording to play, from 0. */
	let at = $state(-1);
	const chosen = $derived(segments[at]);

	function choose(line: number) {
		at = line;
		onheard({ line, playing: false, chosen: line >= 0 });
	}

	// A search, or a quotation the review was opened on, goes to its line.
	$effect(() => {
		const to = seek;
		if (!to || !recordings.ready || recording) return;
		untrack(() => choose(lineAt(segments, to.ms)));
	});

	async function unpair() {
		if (await recordings.unpair(source.id)) choose(-1);
	}

	onMount(() => void recordings.load());
</script>

<div class="imported">
	{#if recordings.ready}
		<RecordingChoice
			file={source.file_name}
			{recording}
			none={m.transcripts.noneHere}
			busy={recordings.action.busy}
			onpair={(path) => void recordings.pair(source.id, path)}
			onunpair={unpair}
		/>
	{/if}
	{#if recordings.action.error}
		<p class="error" role="alert">{recordings.action.error}</p>
	{/if}
	{#if recording}
		<div class="rest">
			{#key recording.path}
				<AudioPane
					{jobId}
					{setupId}
					sourceId={source.id}
					{index}
					offsetMs={0}
					{segments}
					{seek}
					onheard={(line, playing) => onheard({ line, playing })}
				/>
			{/key}
		</div>
	{:else if recordings.ready}
		<div class="rest alone">
			<p class="hint">{m.transcripts.linesHint}</p>
			<TranscriptLines
				{segments}
				offsetMs={0}
				current={(s) => s === chosen}
				follow
				onpick={(s) => choose(segments.indexOf(s))}
			/>
		</div>
	{/if}
</div>

<style>
	/* The recording's name and buttons, then what is played, or the lines, in the rest. */
	.imported {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
		height: 100%;
		min-height: 0;
	}
	.rest {
		flex: 1 1 0;
		min-height: 0;
	}
	.alone {
		display: grid;
		grid-template-rows: auto minmax(0, 1fr);
		gap: var(--space-2);
	}
</style>
