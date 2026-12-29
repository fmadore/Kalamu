<script lang="ts">
	// The recording an imported transcript goes with (#674): which it is and how long it lasts,
	// why it may be another transcript's, and what pairs one, another in its place, or takes it
	// away. In the import, on the job's page and in the review.
	import { tick } from 'svelte';
	import type { RecordingLook } from '#lib/bindings/RecordingLook.js';
	import { pickRecording } from '#lib/dialogs.js';
	import { doubtText, duration } from '#lib/fileNotes.js';
	import { messages } from '#lib/i18n/index.js';
	import { giveFocusBack } from '#lib/keys.js';
	import Icon from './Icon.svelte';

	let {
		file,
		recording,
		beside,
		none,
		busy = false,
		onpair,
		onunpair
	}: {
		/** The subtitle file's name: which transcript each button is for. */
		file: string;
		recording: RecordingLook | null;
		/** The recording that lies beside the file, in the import. */
		beside?: RecordingLook;
		/** What is said while there is none, in place of what a recording is for. */
		none?: string;
		busy?: boolean;
		onpair: (path: string) => void;
		onunpair: () => unknown;
	} = $props();
	const m = messages();
	const t = m.transcripts;

	/** The one beside the file while it is not paired: offered, with what makes it doubtful. */
	const offered = $derived(recording ? undefined : beside);
	const doubtful = $derived(recording ?? offered);
	const doubt = $derived(doubtful ? doubtText(doubtful, m) : null);

	let box = $state<HTMLElement | null>(null);

	async function choose() {
		const path = await pickRecording();
		if (path) onpair(path);
	}

	/** The button that takes the recording away goes with it: the keyboard goes on from what pairs
	 * another. */
	async function takeAway() {
		await onunpair();
		await tick();
		giveFocusBack(box?.querySelector('button') ?? null, null);
	}
</script>

<div class="recording" bind:this={box}>
	{#if recording}
		<p class="which">
			<Icon name="audio_transcription" size={14} />
			<span class="path">{recording.file_name}</span>
			{#if recording.duration_ms}
				<span class="muted">{duration(recording.duration_ms, m)}</span>
			{/if}
		</p>
		{#if recording.path === beside?.path}<p class="hint">{t.beside}</p>{/if}
	{:else}
		<p class={['hint', { alone: !none }]}>{none ?? t.noRecording}</p>
	{/if}
	{#if doubtful && doubt}
		<p class={doubtful.doubt?.kind === 'unmeasured' ? 'hint' : 'notice slim'}>
			<span>
				{offered ? `${t.liesBeside(offered.file_name)} ${doubt}` : doubt}
			</span>
		</p>
	{/if}
	<div class="actions">
		{#if offered}
			<button type="button" class="btn sm" disabled={busy} onclick={() => onpair(offered.path)}>
				{t.pairThis}
			</button>
		{/if}
		<button
			type="button"
			class="btn sm"
			aria-label={recording ? t.pairOtherFor(file) : t.pairFor(file)}
			disabled={busy}
			onclick={() => void choose()}
		>
			{recording ? t.pairOther : t.pair}
		</button>
		{#if recording}
			<button
				type="button"
				class="btn ghost sm"
				aria-label={t.unpairFor(recording.file_name, file)}
				disabled={busy}
				onclick={() => void takeAway()}
			>
				{t.unpair}
			</button>
		{/if}
	</div>
</div>

<style>
	/* The recording and its buttons on one line where they fit; a warning on its own. */
	.recording {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-4);
	}
	.recording > .notice,
	.recording > .alone {
		flex-basis: 100%;
	}
	.which {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1) var(--space-2);
		min-width: 0;
		font-size: var(--type-sm);
	}
</style>
