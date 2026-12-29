<script lang="ts">
	// A subtitle file in the import (#674): what was read in it, for the researcher to look at
	// before it is imported, the names that are speakers' and the recording it goes with; or why
	// it cannot be imported, each fault by its subtitle and its line in the file.
	import type { CaptionNote } from '#lib/bindings/CaptionNote.js';
	import type { Cue } from '#lib/bindings/Cue.js';
	import { describeError } from '#lib/errors.js';
	import { listNames, messages } from '#lib/i18n/index.js';
	import type { SubtitleFile } from '#lib/importTranscripts.svelte.js';
	import { clock } from '#lib/pieces.js';
	import Icon from './Icon.svelte';
	import RecordingChoice from './RecordingChoice.svelte';

	let {
		file,
		busy,
		onpair,
		onremove
	}: {
		file: SubtitleFile;
		busy: boolean;
		/** Pairs the recording at this path with it. */
		onpair: (path: string) => void;
		onremove: () => void;
	} = $props();
	const m = messages();
	const t = m.transcripts;
	const id = $props.id();

	const look = $derived(file.look);
	const preview = $derived(file.preview);

	/** Where the first subtitles a note is about are. */
	function places(note: CaptionNote): string {
		const named = note.first.map((at) => t.place(at.number, clock(at.start_ms)));
		return t.places(named, note.count - named.length);
	}
</script>

{#snippet lines(cues: Cue[], label: string)}
	<ol aria-label={label}>
		{#each cues as cue (cue.line)}
			<li>
				<span class="mono at">{clock(cue.start_ms)}</span>
				<span class="words" dir="auto">
					{#if cue.speaker}<strong>{cue.speaker}</strong>{`${m.common.colon} `}{/if}{cue.text}
				</span>
			</li>
		{/each}
	</ol>
{/snippet}

<section aria-labelledby="{id}-name">
	<header>
		<div>
			<h3 id="{id}-name" class="path">{look.file_name}</h3>
			{#if preview}
				<p class="hint">
					{t.formats[preview.format]} · {t.holds(
						preview.cues,
						clock(preview.start_ms),
						clock(preview.end_ms)
					)}
				</p>
			{/if}
		</div>
		<button
			type="button"
			class="btn ghost sm icon"
			data-take-out
			aria-label={t.takeOut(look.file_name)}
			title={t.takeOut(look.file_name)}
			disabled={busy}
			onclick={onremove}
		>
			<Icon name="close" size={14} />
		</button>
	</header>

	{#if preview}
		<div class="cues">
			{@render lines(preview.first, t.first)}
			{#if preview.last.length > 0}
				<span class="gap" aria-hidden="true">⋯</span>
				{@render lines(preview.last, t.last)}
			{/if}
		</div>
		{#if preview.read_as === 'windows1252'}
			<p class="notice slim"><span>{m.warning.not_utf8}</span></p>
		{/if}
		{#if preview.notes.length > 0}
			<ul class="notes">
				{#each preview.notes as note (note.about)}
					<li>
						{t.notes[note.about](note.count)}
						{#if note.first.length > 0}<span class="muted">{places(note)}</span>{/if}
					</li>
				{/each}
			</ul>
		{/if}
		{#if preview.voices.length + preview.names.length > 0}
			<div class="part" role="group" aria-labelledby="{id}-speakers">
				<h4 id="{id}-speakers">{t.speakers}</h4>
				{#if preview.voices.length > 0}
					<p>{t.voices(listNames(preview.voices.map((v) => v.name)))}</p>
				{/if}
				{#if preview.names.length > 0}
					<div class="names">
						{#each preview.names as { name, cues } (name)}
							<label class="inline">
								<input
									type="checkbox"
									checked={file.speakers.has(name)}
									disabled={busy}
									onchange={(e) => file.tick(name, e.currentTarget.checked)}
								/>{t.name(name, cues)}
							</label>
						{/each}
					</div>
					<p class="hint">{t.namesHint}</p>
				{/if}
			</div>
		{/if}
		<div class="part" role="group" aria-labelledby="{id}-recording">
			<h4 id="{id}-recording">{t.recording}</h4>
			<RecordingChoice
				file={look.file_name}
				recording={file.recording}
				beside={look.recording}
				{busy}
				{onpair}
				onunpair={() => (file.recording = null)}
			/>
		</div>
	{:else}
		<p class="chip danger">{t.cannot}</p>
		{#if look.found.kind === 'refused'}
			<ul class="notes">
				{#each look.found.faults as fault, i (i)}
					<li>
						{#if fault.kind === 'no_cues'}
							{t.faults.no_cues}
						{:else}
							{`${t.faultAt(fault.number, fault.line)}${m.common.colon} ${t.faults[fault.kind]}`}
							<code dir="ltr">{fault.found}</code>
						{/if}
					</li>
				{/each}
				{#if look.found.count > look.found.faults.length}
					<li>{t.moreFaults(look.found.count - look.found.faults.length)}</li>
				{/if}
			</ul>
			{#if look.found.faults.some((f) => f.kind !== 'no_cues')}
				<p class="hint">{t.mend}</p>
			{/if}
		{:else if look.found.kind === 'unreadable'}
			<p>{describeError(look.found.reason, m)}</p>
		{/if}
	{/if}
</section>

<style>
	section,
	.part {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-2);
		justify-items: start;
		font-size: var(--type-sm);
	}
	section {
		gap: var(--space-3);
		padding-top: var(--space-4);
		border-top: 1px solid var(--line);
	}
	header {
		display: flex;
		align-items: start;
		justify-content: space-between;
		gap: var(--space-3);
		width: 100%;
	}
	header .btn {
		flex: none;
	}
	h3 {
		font-size: var(--type-md);
	}
	h4 {
		margin: 0;
		font-size: var(--type-xs);
		font-weight: 600;
		color: var(--text-secondary);
	}
	/* What the file says, as it says it: the words of a line kept on their own lines. */
	.cues {
		width: 100%;
		padding: var(--space-2) var(--space-3);
		border-left: 2px solid var(--line-strong);
		background: var(--surface-1);
	}
	ol,
	.notes {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	ol li {
		display: flex;
		align-items: baseline;
		gap: var(--space-3);
	}
	.at,
	.gap {
		flex: none;
		color: var(--text-muted);
	}
	.words {
		flex: 1;
		min-width: 0;
		white-space: pre-line;
		overflow-wrap: anywhere;
	}
	.notes {
		display: grid;
		gap: var(--space-1);
	}
	.names {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1) var(--space-4);
	}
	code {
		overflow-wrap: anywhere;
	}
</style>
